//! The connection to Core. A repeated request keeps its identity, so a lost
//! reply can never turn one intent into two.

use crate::client::{Client, Error, types};
use anyhow::{Context, Result};
use rand::Rng;
use std::{fmt, time::Duration};
use tokio::time::Instant;

/// How long one request keeps trying before the caller hears about it.
const PATIENCE: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Link {
    client: Client,
    patience: Duration,
}

/// Why Core did not do what was asked.
#[derive(Clone, Debug)]
pub enum Failure {
    /// Core decided. Asking again changes nothing unless the problem says so.
    Refused(Box<types::Problem>),
    /// No decision arrived. It may or may not exist.
    Unreachable(String),
}

impl Failure {
    pub fn reason(&self) -> Option<types::Reason> {
        match self {
            Failure::Refused(problem) => Some(problem.reason),
            Failure::Unreachable(_) => None,
        }
    }

    /// The claim or session behind the request no longer exists.
    pub fn ends_attempt(&self) -> bool {
        use types::Reason::*;
        matches!(self.reason(), Some(ClaimLost | SessionEnded | Unauthenticated | TeamNotActive))
    }

    /// Nobody decided. A busy or restarting service may answer in this way, and
    /// so may a proxy in front of it.
    pub fn passes(&self) -> bool {
        use types::Reason::*;
        matches!(self.reason(), None | Some(Unavailable | Internal | RateLimited))
    }

    pub fn context(self, what: &str) -> anyhow::Error {
        anyhow::anyhow!("{what}. {self}")
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Refused(p) => {
                write!(f, "{}", p.detail)?;
                p.remedy.as_ref().map_or(Ok(()), |remedy| write!(f, ". {remedy}"))
            }
            Failure::Unreachable(why) => write!(f, "AWF808 cannot be reached: {why}"),
        }
    }
}
impl std::error::Error for Failure {}

impl From<Error<types::Problem>> for Failure {
    fn from(error: Error<types::Problem>) -> Failure {
        match error {
            Error::ErrorResponse(reply) => Failure::Refused(Box::new(reply.into_inner())),
            Error::CommunicationError(e) => Failure::Unreachable(chain(&e.without_url())),
            other => Failure::Unreachable(chain(&other)),
        }
    }
}

/// An error with its causes and without the address, which can name a resource.
fn chain(error: &(dyn std::error::Error + 'static)) -> String {
    let mut text = error.to_string();
    let mut next = error.source();
    while let Some(cause) = next {
        let cause_text = cause.to_string();
        if !text.contains(&cause_text) {
            text = format!("{text}: {cause_text}");
        }
        next = cause.source();
    }
    text
}

/// A credential can travel in cleartext only over loopback or a private
/// network that the operator explicitly trusts.
pub fn check_address(address: &str, private: bool) -> Result<()> {
    let url = reqwest::Url::parse(address).context("Provide an HTTP or HTTPS service address")?;
    anyhow::ensure!(
        url.username().is_empty() && url.password().is_none() && url.query().is_none() && url.fragment().is_none(),
        "Give the service address without credentials, query or fragment"
    );
    let host = url.host_str().context("The service address needs a host")?;
    let local = host == "localhost" || host.trim_matches(['[', ']']).parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
    anyhow::ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && (local || private)),
        "Use HTTPS outside loopback. For a private container network, set AWF_PRIVATE_NETWORK=true"
    );
    Ok(())
}

pub fn http(timeout: Duration, credential: Option<&str>) -> Result<reqwest::Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    if let Some(credential) = credential {
        let mut value = reqwest::header::HeaderValue::from_str(&format!("Bearer {credential}")).context("read the stored credential")?;
        value.set_sensitive(true);
        headers.insert(reqwest::header::AUTHORIZATION, value);
    }
    let builder = reqwest::Client::builder()
        .no_proxy()
        .retry(reqwest::retry::never())
        .default_headers(headers)
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(5));
    // A redirect could carry a credential to another address.
    builder.redirect(reqwest::redirect::Policy::none()).build().context("prepare the HTTP client")
}

impl Link {
    pub fn new(core: &str, credential: Option<&str>) -> Result<Link> {
        Link::with(core, credential, Duration::from_secs(60), PATIENCE)
    }

    /// `timeout` bounds one exchange, and `patience` bounds all of its repeats.
    pub fn with(core: &str, credential: Option<&str>, timeout: Duration, patience: Duration) -> Result<Link> {
        let url = reqwest::Url::parse(core).with_context(|| format!("read the service address `{core}`"))?;
        anyhow::ensure!(["http", "https"].contains(&url.scheme()), "The service address must start with http:// or https://");
        Ok(Link { client: Client::new_with_client(core.trim_end_matches('/'), http(timeout, credential)?), patience })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

/// Decides whether a failed request may be repeated under the same identity.
pub struct Tries {
    until: Instant,
    count: u32,
}

impl Tries {
    pub fn new(link: &Link) -> Tries {
        Tries { until: Instant::now() + link.patience, count: 0 }
    }

    /// Waits before the next try, or returns the failure when none is left.
    pub async fn again(&mut self, failure: Failure) -> Result<(), Failure> {
        let repeatable = match &failure {
            Failure::Refused(problem) => problem.retry == types::Retry::SameRequest,
            Failure::Unreachable(_) => true,
        };
        let wait = pause(self.count);
        if !repeatable || self.count >= 2 || Instant::now() + wait > self.until {
            return Err(failure);
        }
        self.count += 1;
        tokio::time::sleep(wait).await;
        Ok(())
    }
}

/// The delay after a failed try. Three tries outlast a short break of the
/// connection together, and still end well within one lease.
fn pause(count: u32) -> Duration {
    backoff(3 * count, Duration::from_secs(1), Duration::from_secs(8))
}

/// Exponential delay with full jitter in its upper half.
pub fn backoff(count: u32, first: Duration, most: Duration) -> Duration {
    let full = first.saturating_mul(2u32.saturating_pow(count.min(16))).min(most);
    full / 2 + full.mul_f64(rand::rng().random_range(0.0..0.5))
}

/// Sends one request, repeating it under the same identity while that is safe.
macro_rules! ask {
    ($link:expr, |$client:ident, $request:pat_param| $call:expr) => {{
        let link: &$crate::execution::link::Link = $link;
        let request = uuid::Uuid::new_v4().to_string();
        let mut tries = $crate::execution::link::Tries::new(link);
        loop {
            let ($client, $request) = (link.client(), request.as_str());
            match $call.await {
                Ok(reply) => break Ok(reply.into_inner()),
                Err(e) => {
                    if let Err(failure) = tries.again($crate::execution::link::Failure::from(e)).await {
                        break Err(failure);
                    }
                }
            }
        }
    }};
}
pub(crate) use ask;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_plaintext_needs_an_explicit_private_network() {
        for url in ["http://localhost:8808", "http://[::1]", "http://127.0.0.1", "https://example.test"] {
            check_address(url, false).unwrap();
        }
        check_address("http://core:8808", true).unwrap();
        assert!(check_address("http://core:8808", false).is_err());
        assert!(check_address("https://private@example.test", true).is_err());
    }

    #[test]
    fn three_tries_outlast_a_short_break_but_never_a_lease() {
        for _ in 0..50 {
            let both = pause(0) + pause(1);
            assert!(both > Duration::from_secs(4) && both < Duration::from_secs(crate::client::LEASE_SECONDS / 2), "{both:?}");
        }
    }

    #[test]
    fn delays_grow_to_a_limit() {
        let (first, most) = (Duration::from_millis(100), Duration::from_secs(2));
        for (count, full) in [(0, 100), (1, 200), (3, 800), (10, 2000), (60, 2000)] {
            for _ in 0..50 {
                let wait = backoff(count, first, most).as_millis();
                assert!(wait >= full / 2 && wait <= full, "{count}: {wait}");
            }
        }
    }
}

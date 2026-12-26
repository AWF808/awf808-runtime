//! The live claim of a session, and the moment it stops being one.

use super::link::{Failure, Link};
use crate::client::types;
use std::{
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

const LEASE: Duration = Duration::from_secs(crate::client::LEASE_SECONDS);
const RENEW: Duration = Duration::from_secs(crate::client::LEASE_RENEW_SECONDS);

/// How an attempt came to its end, as far as this node knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Core accepted a change that closed the attempt.
    Settled(String),
    /// The claim was lost. Nothing more may be written under it.
    Lost(String),
}

pub struct Hold {
    pub claim: types::Claim,
    revision: AtomicI64,
    /// Changes to one occurrence are sent in order, because each names the revision before it.
    pub order: tokio::sync::Mutex<()>,
    until: Mutex<Instant>,
    over: CancellationToken,
    ending: OnceLock<Ending>,
}

impl Hold {
    /// `asked` is the instant before the claim was requested, so that this
    /// node never believes in a lease for longer than Core does.
    pub fn new(granted: &types::ClaimGranted, asked: Instant) -> Hold {
        Hold {
            claim: granted.claim.clone(),
            revision: AtomicI64::new(granted.revision),
            order: tokio::sync::Mutex::new(()),
            until: Mutex::new(asked + LEASE),
            over: CancellationToken::new(),
            ending: OnceLock::new(),
        }
    }

    pub fn revision(&self) -> i64 {
        self.revision.load(Ordering::SeqCst)
    }

    pub fn saw(&self, revision: i64) {
        self.revision.fetch_max(revision, Ordering::SeqCst);
    }

    /// Records the first ending. Later ones change nothing.
    pub fn end(&self, ending: Ending) {
        let _ = self.ending.set(ending);
        self.over.cancel();
    }

    pub fn ending(&self) -> Option<&Ending> {
        self.ending.get()
    }

    /// Resolves once the attempt is over.
    pub async fn over(&self) {
        self.over.cancelled().await;
    }

    /// Renews the lease until the attempt ends. Gives the claim up when Core
    /// refuses, or when no renewal arrived within one lease.
    pub async fn keep(&self, link: &Link) {
        loop {
            tokio::select! {
                () = tokio::time::sleep(RENEW) => {}
                () = tokio::time::sleep_until(self.until()) => return self.end(Ending::Lost("The local lease deadline passed".into())),
                () = self.over() => return,
            }
            let asked = Instant::now();
            let body = types::RenewLease { claim: self.claim.clone() };
            if asked >= self.until() {
                return self.end(Ending::Lost("The local lease deadline passed".into()));
            }
            let left = self.until().saturating_duration_since(asked);
            let answer = tokio::time::timeout(left, link.client().renew_lease(&body)).await;
            match answer.map(|r| r.map_err(Failure::from)) {
                Ok(Ok(_)) if Instant::now() >= self.until() => return self.end(Ending::Lost("The renewal arrived too late".into())),
                Ok(Ok(_)) => *self.until.lock().unwrap_or_else(|e| e.into_inner()) = asked + LEASE,
                Ok(Err(refused @ Failure::Refused(_))) => return self.end(Ending::Lost(refused.to_string())),
                Ok(Err(Failure::Unreachable(why))) => tracing::warn!(error = %why, "the lease was not renewed"),
                Err(_) => {}
            }
            if Instant::now() >= self.until() {
                return self.end(Ending::Lost("AWF808 could not be reached for a whole lease".into()));
            }
        }
    }

    /// A task may resume before the renewal timer has been polled.
    pub fn live(&self) -> bool {
        self.ending().is_none() && Instant::now() < self.until()
    }

    fn until(&self) -> Instant {
        *self.until.lock().unwrap_or_else(|e| e.into_inner())
    }
}

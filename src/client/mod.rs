//! The part of the AWF808 Cloud interface that a node uses, and nothing else.
//! `generated.rs` comes from the published contract. Do not edit it by hand.

#[allow(clippy::all, dead_code, unused_imports)]
#[rustfmt::skip]
mod generated;
pub use generated::*;

use sha2::{Digest, Sha256};

/// Content identity of every stored file: SHA-256 in lowercase hex.
pub fn digest(content: &[u8]) -> String {
    Sha256::digest(content).iter().map(|b| format!("{b:02x}")).collect()
}

/// Binds outgoing content, its destination and every attached file together.
/// The service computed it for the permit. The node computes it again from the
/// bytes that it is about to send.
pub fn material_digest(content: &str, destination: &str, mut attachments: Vec<String>) -> String {
    attachments.sort();
    digest(serde_json::json!([content, destination, attachments]).to_string().as_bytes())
}

//! The last step before a provider. An adapter knows one kind of service, uses
//! one connection and reports exactly what it learned. A destination without an
//! adapter here stays unavailable.

use crate::client::types::{Permit, ResponseKind, ToolUse};
use anyhow::{Result, bail};
use bytes::Bytes;
use serde_json::Value;

#[derive(Default)]
pub struct Adapters {}

/// A file that goes out with the material.
pub struct Attachment {
    pub name: String,
    pub media_type: String,
    pub content: Bytes,
}

/// What a provider answered. Never proof of an effect.
#[derive(Debug, PartialEq, Eq)]
pub struct Answered {
    pub kind: ResponseKind,
    pub reference: Option<String>,
    pub detail: String,
}

impl Answered {
    pub fn new(kind: ResponseKind, detail: impl Into<String>) -> Answered {
        Answered { kind, reference: None, detail: detail.into() }
    }
}

impl Adapters {
    pub fn names(&self) -> Vec<String> {
        Vec::new()
    }

    /// Reads through a connection. `query` narrows the reading.
    pub async fn read(&self, used: &ToolUse, query: &[(String, String)]) -> Result<Value> {
        let _ = query;
        bail!("This node has no adapter `{}` for reading", used.adapter)
    }

    /// Makes one call that can have an effect. The caller holds the only permit
    /// for it, and this function never repeats it.
    pub async fn send(&self, permit: &Permit, material: &Bytes, attachments: &[Attachment]) -> Answered {
        let _ = (material, attachments);
        Answered::new(ResponseKind::NotSent, format!("This node has no adapter `{}` for sending", permit.adapter))
    }
}

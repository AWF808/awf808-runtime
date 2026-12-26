//! A permission to read names one resource. A permission to send names the
//! exact bytes. Neither is a tool result that the harness can keep or replay.

use super::{
    Tools,
    adapters::{Answered, Attachment},
};
use crate::client::types::*;
use crate::{
    checkpoints,
    execution::{
        hold::{Ending, Hold},
        link::ask,
    },
};
use anyhow::{Context, Result, bail, ensure};
use bytes::Bytes;
use serde_json::{Value, json};
use uuid::Uuid;

impl Tools<'_> {
    pub(super) async fn read(&self, mut args: Value) -> Result<Value> {
        let mut query = Vec::new();
        if let Some(Value::Object(fields)) = args.as_object_mut().and_then(|a| a.remove("query")) {
            for (key, value) in fields {
                query.push((key, value.as_str().context("Query values must be strings")?.to_owned()));
            }
        }
        let body: UseTool = serde_json::from_value(args)?;
        let used = ask!(self.link, |core, request| core.use_tool(request, &body))?.data;
        self.current()?;
        self.host.adapters.read(&used, &query).await
    }

    /// Load the material before crossing the provider boundary. Missing or
    /// altered bytes yield a definite local refusal, never a partial delivery.
    async fn material(&self, permit: &Permit) -> Result<(Bytes, Vec<Attachment>)> {
        let (version, bytes) = checkpoints::artifact(self, permit.material_version_id).await?;
        let mut attachments = Vec::new();
        let mut digests = Vec::new();
        let mut size = 0;
        for id in &permit.attachments {
            let (version, content) = checkpoints::artifact(self, *id).await?;
            size += content.len();
            ensure!(size <= 64 << 20, "The attachments are too large to send");
            digests.push(version.digest);
            attachments.push(Attachment { name: version.name, media_type: version.media_type, content });
        }
        ensure!(
            crate::client::material_digest(&version.digest, &permit.destination, digests) == permit.material_digest,
            "The outgoing material changed"
        );
        Ok((bytes, attachments))
    }

    pub(super) async fn dispatch(&self, hold: &Hold, args: Value) -> Result<Value> {
        let body: DispatchAction = serde_json::from_value(args)?;
        let dispatch = ask!(self.link, |core, request| core.dispatch_action(request, &body))?.data;
        let action = if let Some(permit) = dispatch.permit {
            let answer = match self.material(&permit).await {
                Ok((bytes, files)) => {
                    self.current()?;
                    self.host.adapters.send(&permit, &bytes, &files).await
                }
                Err(_) => {
                    Answered { kind: ResponseKind::NotSent, reference: None, detail: "The Runtime could not verify the authorized material".into() }
                }
            };
            let response =
                RecordResponse { call_id: permit.call_id, kind: answer.kind, provider_reference: answer.reference, detail: Some(answer.detail) };
            self.spool.record(self.link, response).await?
        } else {
            dispatch.action
        };
        if matches!(action.status, ActionStatus::Unresolved | ActionStatus::Conflicting) {
            hold.end(Ending::Settled("Waiting for independent evidence".into()));
        }
        Ok(json!(action))
    }

    /// The observer supplies only an action identity. Every matching field
    /// comes from a separate read of the receiver's own record.
    pub(super) async fn observe(&self, hold: &Hold, id: Uuid) -> Result<Value> {
        let _ = hold;
        bail!("This node cannot read the receiver's own record of action {id}")
    }
}

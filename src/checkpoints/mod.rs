//! A manifest is promoted only after every byte it names has reached Core.
//! A new session reopens the exact versions under its own authority.

use crate::client::{ByteStream, types::*};
use crate::{execution::link::ask, tools::Tools};
use anyhow::{Context, Result, ensure};
use bytes::Bytes;
use futures::TryStreamExt;
use serde_json::{Value, json};
use uuid::Uuid;

const FILE_LIMIT: i64 = 64 << 20;

pub(crate) async fn verified(stream: ByteStream, size: i64, digest: &str) -> Result<Bytes> {
    ensure!((0..=FILE_LIMIT).contains(&size), "The file exceeds the workspace limit");
    let mut stream = stream.into_inner();
    let mut bytes = Vec::new();
    while let Some(part) = stream.try_next().await? {
        ensure!(bytes.len() + part.len() <= size as usize, "The file exceeds its recorded size");
        bytes.extend_from_slice(&part);
    }
    ensure!(bytes.len() == size as usize && crate::client::digest(&bytes) == digest, "The file differs from the recorded version");
    Ok(bytes.into())
}

pub(crate) async fn artifact(tools: &Tools<'_>, id: Uuid) -> Result<(ArtifactVersion, Bytes)> {
    let version = ask!(tools.link, |core, _| core.get_artifact_version(&id))?;
    ensure!(version.id == id && version.team_id == tools.launch.team_id && version.accessible, "This version is unavailable to this assignment");
    let stream = ask!(tools.link, |core, _| core.read_artifact_version(&id))?;
    let bytes = verified(stream, version.size, &version.digest).await?;
    Ok((version, bytes))
}

pub(crate) async fn upload(tools: &Tools<'_>, bytes: Bytes) -> Result<BlobStored> {
    let stored = ask!(tools.link, |core, _| core.upload_blob(bytes.clone()))?;
    ensure!(stored.size == bytes.len() as i64 && stored.digest == crate::client::digest(&bytes), "Core stored a different file");
    Ok(stored)
}

pub(crate) async fn save(tools: &Tools<'_>, mut args: Value) -> Result<Value> {
    let paths: Vec<String> = serde_json::from_value(args["files"].take()).context("Give a list of paths relative to the workspace")?;
    ensure!(paths.len() <= 1000, "A checkpoint holds up to 1000 files");
    let mut files = Vec::new();
    let mut size = 0;
    for path in paths {
        let bytes = tools.folder.read(&path).map_err(anyhow::Error::msg)?;
        size += bytes.len();
        ensure!(size <= 256 << 20, "A checkpoint holds up to 256 MiB");
        let stored = upload(tools, bytes.into()).await?;
        files.push(CheckpointFile { path, digest: stored.digest, size: stored.size });
    }
    args["files"] = json!(files);
    let body: SaveCheckpoint = serde_json::from_value(args)?;
    let saved = ask!(tools.link, |core, request| core.save_checkpoint(request, &body))?;
    Ok(json!(saved.data))
}

pub(crate) async fn restore(tools: &Tools<'_>, task: &Occurrence) -> Result<Restore> {
    let claim = &tools.current()?.claim;
    ensure!(task.current_attempt_id == Some(claim.attempt_id) && task.generation == claim.generation, "The claim changed");
    let current = task.attempts.iter().find(|a| a.id == claim.attempt_id).context("Missing attempt")?;
    ensure!(current.task_revision == task.task.revision, "The task changed after claim");
    let versions = task.task.inputs.iter().chain(&task.shared);
    ensure!(versions.clone().map(|i| i.version_id).eq(current.inputs.iter().map(|i| i.version_id)), "The pinned inputs changed");
    for input in versions {
        let (version, _) = artifact(tools, input.version_id).await?;
        ensure!(input.digest.as_deref() == Some(&version.digest), "The requested version differs from the stored input");
    }
    let restored = ask!(tools.link, |core, _| core.restore_checkpoint(&claim.occurrence_id))?;
    ensure!(restored.gap.is_none(), "Core reported a gap in saved progress: {:?}", restored.gap);
    if let Some(saved) = &restored.checkpoint {
        let source = task.attempts.iter().find(|a| a.id == saved.attempt_id).context("Unknown source attempt")?;
        ensure!(
            saved.agent_id == tools.launch.agent_id
                && saved.occurrence_id == claim.occurrence_id
                && saved.generation < claim.generation
                && source.generation == saved.generation
                && source.agent_id == saved.agent_id
                && source.seat_id == tools.launch.seat_id,
            "The checkpoint belongs to a different attempt"
        );
        ensure!(source.inputs.iter().map(|i| i.version_id).eq(current.inputs.iter().map(|i| i.version_id)), "The checkpoint used different inputs");
        for file in &saved.files {
            let stream = ask!(tools.link, |core, _| core.read_checkpoint_file(&saved.id, &file.digest))?;
            let bytes = verified(stream, file.size, &file.digest).await?;
            tools.folder.write(&file.path, &bytes).map_err(anyhow::Error::msg)?;
        }
        tools
            .trace
            .note("restored", json!({"checkpoint":saved.id, "newer_decisions":restored.newer_decisions, "newer_actions":restored.newer_actions}));
    }
    Ok(restored)
}

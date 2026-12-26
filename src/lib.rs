//! The AWF808 Runtime: temporary worker sessions on a registered node.
//!
//! Core decides who may act and whether a change is still valid. The Runtime
//! starts a session, claims work, keeps the claim alive, runs a harness inside
//! an isolated workspace and stands between that harness and everything else.

pub mod checkpoints;
pub mod client;
pub mod execution;
pub mod harnesses;
pub mod node;
#[cfg(not(windows))]
pub mod sandbox;
#[cfg(windows)]
#[path = "sandbox/windows/mod.rs"]
pub mod sandbox;
pub mod telemetry;
pub mod tools;
#[cfg(all(test, not(windows)))]
#[path = "sandbox/windows/mod.rs"]
pub mod windows_preview;

/// Version reported to Core and recorded on every attempt.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

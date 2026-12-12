//! SynckHub Core: the Synck protocol server (protocols 2 and 3) that
//! SynckHub Community, Personal and the Hub share. It serves whole
//! repositories to tokens that carry a repository role. Partial access,
//! permissions, sign-in and keys are not here.
//!
//! Licensed under AGPL-3.0-only, and under a commercial licence from
//! SynergyOS. It builds on the Apache-2.0 `synck-local` repository API,
//! which anyone may use to write their own server.

mod error;
mod http;
mod jobs;
mod lock;
mod served;
mod state;
mod state_read;
pub mod tokens;
mod uploads;

pub use error::{Error, Result};
pub use http::{Server, init, router, serve};
pub use served::{Acceptance, Accepted, PackEntry, Proposal, ServedRepository, operation_key};

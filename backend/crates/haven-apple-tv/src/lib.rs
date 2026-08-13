//! Native Apple media discovery, credential storage, pairing, and control.
//!
//! Haven owns this protocol boundary. Apple wire formats and credentials do not
//! leak into the application's device or capability model.

#![forbid(unsafe_code)]

mod companion;
mod credentials;
mod discovery;
mod error;
mod model;

pub use companion::{Client, Command, PairingSession};
pub use credentials::CredentialStore;
pub use discovery::discover;
pub use error::{Error, Result};
pub use model::{App, Device, PairingRequirement, Protocol, Service, Snapshot};

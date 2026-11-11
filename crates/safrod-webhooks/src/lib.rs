// crates/safrod-webhooks/src/lib.rs
//
// Crate entry point.

pub mod deliver;
pub mod url_guard;

pub use deliver::{DeliveryConfig, Worker};
pub use url_guard::{GuardError, validate_url};

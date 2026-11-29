// crates/safrod-bitcoin/src/lib.rs
//
// Crate entry point.

pub mod rpc;
pub mod watcher;

pub use rpc::{BitcoinRpc, RpcError};
pub use watcher::Watcher;

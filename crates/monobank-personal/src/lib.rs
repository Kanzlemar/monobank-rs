//! monobank public endpoints (rates, bank key, jars), personal Open API and its webhooks.

pub mod jar;
pub mod public;

pub use jar::JarClient;
pub use public::PublicClient;

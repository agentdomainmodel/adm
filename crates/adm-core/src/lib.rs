//! adm core engine: declarations, instances, index and commands.
//!
//! The core never reads environment variables, standard streams or exit codes.
//! It takes a model root and returns reports or typed errors (`spec/04` 1.5).

/// Version of this engine, shared by the CLI and embedding hosts.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

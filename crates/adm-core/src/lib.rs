//! adm core engine: declarations, instances, index and commands.
//!
//! The core never reads standard streams or exit codes and takes the model root as an
//! argument (`spec/04` 1.5). The CLI (`adm`) and `adm serve` are thin surfaces over it.

pub mod awareness;
pub mod command;
pub mod diag;
pub mod guide;
pub mod index;
pub mod instance;
pub mod layout;
pub mod limits;
pub mod media;
pub mod model;
pub mod query;
pub mod render;
pub mod run;
pub mod schema;
pub mod syntax;
pub mod value;

/// Version of this engine, shared by the CLI and embedding hosts.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

//! Input safety limits (`spec/04` 0.3, `D114`): no single input may stop or kill the process.
//! They are separate from modelling depth, which has no limit (`spec/01` 5.1).

/// Nesting of declaration blocks and of instance values.
pub const MAX_DEPTH: usize = 128;

/// Nodes YAML aliases may unfold into, per file.
pub const MAX_ALIAS_NODES: usize = 100_000;

/// One `adm serve` message body.
pub const MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

/// The message for nesting past [`MAX_DEPTH`].
pub fn too_deep() -> String {
    format!("nested deeper than {MAX_DEPTH} levels (input safety limit)")
}

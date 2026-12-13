//! import and make nixos command abstractions available to rust
mod rebuild;

// expose the commands
pub(crate) use rebuild::nixos_rebuild;

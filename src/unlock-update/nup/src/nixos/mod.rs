//! import and make nixos command abstractions available to rust
mod rebuild;
mod system;

// expose the commands
pub(crate) use rebuild::nixos_rebuild;
pub(crate) use system::make_system;

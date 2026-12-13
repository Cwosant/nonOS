//! centralize all commands
mod install;
mod notify;
mod update;

// expose to the crate
pub(crate) use {
    install::Install,
    notify::Notify,
    update::Update,
};

//! helper macro for envvars

/// use the name generated in build.rs
/// and concat it with the name of the
/// envvar
#[macro_export]
macro_rules! prefixed_env {
    ($name:literal) => {
        concat!(env!("PROGRAM_NAME"), "_", $name)
    };
}

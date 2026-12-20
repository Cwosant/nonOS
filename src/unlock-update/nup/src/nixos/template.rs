//! hide templatization behind a common interface

use eyre::{Result, eyre};
use serde::Serialize;

// Ensure exactly one engine is selected.
#[cfg(all(feature = "template-tera", feature = "template-minijinja"))]
compile_error!("Enable only one template engine");

// disable if no template engine is enabled
#[cfg(not(any(feature = "template-tera", feature = "template-minijinja")))]
pub(super) fn render_system_nix<T:Serialize>(
    context:&T,
    template:&str,
    target:&str,
) -> Result<String> {
    Err(eyre!(
        "no implementation enabled at build time, cannot use template"
    ))
}

// --------------------------------------------------
// Tera implementation
// --------------------------------------------------

#[cfg(feature = "template-tera")]
pub(super) fn render_system_nix<T:Serialize>(
    context:&T,
    template:&str,
    target:&str,
) -> Result<String> {
    use tera::{Context, Tera};
    let mut tera = Tera::default();
    tera.add_raw_templates(vec![(target, template)])?;
    let context = Context::from_serialize(context)?;
    let rendered = tera.render(target, &context)?;

    Ok(rendered)
}

// --------------------------------------------------
// MiniJinja implementation
// --------------------------------------------------

#[cfg(feature = "template-minijinja")]
pub(super) fn render_system_nix<T:Serialize>(
    context:&T,
    template:&str,
    target:&str,
) -> Result<String> {
    use minijinja::Environment;
    use minijinja::value::Serde;
    let mut env = Environment::new();
    env.add_template(target, template)?;

    let template = env.get_template(target)?;
    let rendered = template.render(Serde(context))?;
    Ok(rendered)
}

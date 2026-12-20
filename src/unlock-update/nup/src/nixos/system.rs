/// support for the system.nix entrypoint

// default to embedded source
const SYSTEM_TEMPLATE: &str = include_str!("./system.nix");

pub fn make_system(/*configuration : &str, nonos : &path, nixpkgs : &path  */) -> String {
    SYSTEM_TEMPLATE.to_string()
}

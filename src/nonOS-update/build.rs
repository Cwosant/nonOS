//! buildtime execution

fn main() {
    // build the prefix for the envvars
    let name = std::env::var("CARGO_PKG_NAME")
        .unwrap()
        .to_uppercase();
    println!("cargo:rustc-env=PROGRAM_NAME={name}");
}

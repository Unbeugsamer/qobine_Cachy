use std::{env, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=resources");
    let target =
        PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo must provide an output directory")?)
            .join("frosted.gresource");
    let result = Command::new("glib-compile-resources")
        .args([
            "--sourcedir=resources",
            "resources/frosted.gresource.xml",
            "--target",
        ])
        .arg(target)
        .status()
        .map_err(|error| {
            format!("GLib development tools are required for GTK resources: {error}")
        })?;
    if result.success() {
        Ok(())
    } else {
        Err("Could not compile the Frosted icon resource".into())
    }
}

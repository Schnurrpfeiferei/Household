//! Writes the design system's values from `design/tokens.json` into the build
//! directory, for `theme.rs` to include.

use std::path::Path;
use std::{env, fs};

use anyhow::Context as _;

fn main() -> anyhow::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tokens = design_gen::Tokens::load(&root)?;
    println!(
        "cargo::rerun-if-changed={}",
        root.join("design/tokens.json").display()
    );
    for source in tokens.sources() {
        println!("cargo::rerun-if-changed={}", source.display());
    }
    let out = env::var_os("OUT_DIR").context("cargo sets OUT_DIR")?;
    fs::write(Path::new(&out).join("kiesel.rs"), tokens.rust())?;
    Ok(())
}

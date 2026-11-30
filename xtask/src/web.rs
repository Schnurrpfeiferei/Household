use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::tools::{cargo, command, executable, npm, root, run, target_dir};

const TARGET: &str = "wasm32-unknown-unknown";

/// The version of `wasm-bindgen` in `Cargo.lock`. The CLI must match it.
fn locked_wasm_bindgen() -> Result<String> {
    let lock = fs::read_to_string(root().join("Cargo.lock")).context("reading Cargo.lock")?;
    let mut lines = lock.lines();
    lines
        .by_ref()
        .find(|line| *line == "name = \"wasm-bindgen\"")
        .context("wasm-bindgen is not in Cargo.lock")?;
    lines
        .next()
        .and_then(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .map(str::to_owned)
        .context("Cargo.lock has no wasm-bindgen version")
}

/// Installs the matching CLI under `target/`, leaving the user's tools alone.
fn wasm_bindgen_cli() -> Result<PathBuf> {
    let version = locked_wasm_bindgen()?;
    let prefix = target_dir().join("tools").join(&version);
    let binary = executable(prefix.join("bin").join("wasm-bindgen"));
    if !binary.exists() {
        run(cargo()
            .args(["install", "wasm-bindgen-cli", "--locked", "--version"])
            .arg(&version)
            .arg("--root")
            .arg(&prefix))?;
    }
    Ok(binary)
}

pub fn wasm(release: bool) -> Result<()> {
    design_gen::Tokens::load(&root())?.write_web(&root())?;
    let cli = wasm_bindgen_cli()?;
    let mut build = cargo();
    build.args(["build", "-p", "ffi-web", "--target", TARGET]);
    if release {
        build.arg("--release");
    }
    run(&mut build)?;

    let profile = if release { "release" } else { "debug" };
    let module = target_dir().join(TARGET).join(profile).join("ffi_web.wasm");
    run(command(cli)
        .args(["--target", "web", "--out-dir", "apps/web/src/pkg"])
        .arg(module))
}

pub fn bundle() -> Result<()> {
    wasm(true)?;
    let web = root().join("apps/web");
    let install = if web.join("package-lock.json").exists() {
        "ci"
    } else {
        "install"
    };
    run(npm().current_dir(&web).arg(install))?;
    run(npm().current_dir(&web).args(["run", "build"]))
}

//! Wraps every multi-step build. Run `cargo xtask` for the list of tasks.

mod i18n;
mod mobile;
mod rules;
mod tools;
mod web;

use std::env;
use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::tools::{cargo, run};

const HELP: &str = "\
Usage: cargo xtask <task> [--release]

  design     generate web, Android and iOS code from design/tokens.json
  ci         dependency rules, translations, format check, clippy and tests
  rules      check the dependency rules only
  i18n       check the translations and look for hard-coded text
  wasm       build ffi-web and generate its JavaScript bindings
  web        wasm in release mode, then type-check and bundle the web app
  bindings   generate Swift and Kotlin bindings from a host build (any OS)
  android    build .so files and Kotlin bindings, then the APK
  ios        build the XCFramework and Swift bindings, then the app (macOS)
";

fn main() -> ExitCode {
    match task() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn task() -> Result<()> {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_default();
    let mut release = false;
    for flag in args {
        match flag.as_str() {
            "--release" => release = true,
            _ => bail!("unknown option {flag}\n{HELP}"),
        }
    }
    match task.as_str() {
        "ci" => ci(),
        "rules" => rules::check(),
        "i18n" => i18n::check(),
        "design" => design(),
        "wasm" => web::wasm(release),
        "web" => web::bundle(),
        "bindings" => mobile::bindings(),
        "android" => mobile::android(release),
        "ios" => mobile::ios(release),
        "" | "help" | "--help" => {
            print!("{HELP}");
            Ok(())
        }
        other => bail!("unknown task {other}\n{HELP}"),
    }
}

/// Writes every generated design file. The desktop app generates its own in
/// its build script.
fn design() -> Result<()> {
    let root = tools::root();
    let tokens = design_gen::Tokens::load(&root)?;
    tokens.write_web(&root)?;
    tokens.write_android(&root)?;
    tokens.write_ios(&root)
}

fn ci() -> Result<()> {
    rules::check()?;
    i18n::check()?;
    run(cargo().args(["fmt", "--all", "--check"]))?;
    run(cargo().args([
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--",
        "-D",
        "warnings",
    ]))?;
    run(cargo().args(["test", "--workspace", "--locked"]))
}

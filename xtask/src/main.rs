//! Wraps every multi-step build. Run `cargo xtask` for the list of tasks.

mod rules;
mod tools;

use std::env;
use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::tools::{cargo, npm, run};

const HELP: &str = "Usage: cargo xtask <task>

  ci      dependency rules, format check, clippy and tests of the Rust backend
  rules   check the dependency rules only
  mobile  type-check, check translations and test the React Native app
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
    if let Some(flag) = args.next() {
        bail!(
            "unknown option {flag}
{HELP}"
        );
    }
    match task.as_str() {
        "ci" => ci(),
        "rules" => rules::check(),
        "mobile" => mobile(),
        "" | "help" | "--help" => {
            print!("{HELP}");
            Ok(())
        }
        other => bail!("unknown task {other}\n{HELP}"),
    }
}

/// The checks of the React Native app. Run `npm --prefix apps/mobile install`
/// once first.
fn mobile() -> Result<()> {
    run(npm().args(["--prefix", "apps/mobile", "run", "check"]))
}

fn ci() -> Result<()> {
    rules::check()?;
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

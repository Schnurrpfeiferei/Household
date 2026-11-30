//! The dependency rules from `docs/ARCHITECTURE.md`, checked mechanically.

use anyhow::{Context, Result, ensure};

use crate::tools::cargo;

/// Crates that the shared layers must not reach, even indirectly: UI and
/// binding toolkits, and async runtimes.
const FORBIDDEN: [&str; 5] = ["gpui", "uniffi", "tokio", "async-std", "smol"];
const PORTABLE: [&str; 4] = ["protocol", "platform", "i18n", "app-core"];
/// Everything `protocol` may depend on directly.
const PROTOCOL_DEPENDENCIES: [&str; 2] = ["serde", "uuid"];

/// Names of a package's normal dependencies on every target.
fn dependencies(package: &str, depth: Option<&str>) -> Result<Vec<String>> {
    let mut command = cargo();
    command.args(["tree", "--locked", "-p", package]);
    command.args(["-e", "normal", "--target", "all", "--prefix", "none"]);
    if let Some(depth) = depth {
        command.args(["--depth", depth]);
    }
    let output = command.output().context("running cargo tree")?;
    ensure!(output.status.success(), "cargo tree failed for {package}");
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| *name != package)
        .map(str::to_owned)
        .collect())
}

pub fn check() -> Result<()> {
    for package in PORTABLE {
        for name in dependencies(package, None)? {
            ensure!(
                !FORBIDDEN.contains(&name.as_str()),
                "{package} must not depend on {name}"
            );
        }
    }
    for name in dependencies("protocol", Some("1"))? {
        ensure!(
            PROTOCOL_DEPENDENCIES.contains(&name.as_str()),
            "protocol may use only serde and small utilities, not {name}"
        );
    }
    eprintln!("dependency rules hold");
    Ok(())
}

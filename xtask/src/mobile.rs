//! Android and iOS builds of `ffi-mobile`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};

use crate::tools::{cargo, command, root, run, target_dir};

const ANDROID_ABIS: [&str; 2] = ["arm64-v8a", "x86_64"];
const IOS_TARGETS: [&str; 2] = ["aarch64-apple-ios", "aarch64-apple-ios-sim"];

fn profile(release: bool) -> &'static str {
    if release { "release" } else { "debug" }
}

/// Builds the library for this machine. Its embedded metadata describes the
/// same interface on every target.
fn host_library() -> Result<PathBuf> {
    run(cargo().args(["build", "-p", "ffi-mobile"]))?;
    let name = format!(
        "{}ffi_mobile{}",
        env::consts::DLL_PREFIX,
        env::consts::DLL_SUFFIX
    );
    Ok(target_dir().join("debug").join(name))
}

/// Runs `uniffi-bindgen` in library mode.
fn generate(library: &Path, language: &str, out: &Path) -> Result<()> {
    run(cargo()
        .args(["run", "-p", "ffi-mobile", "--features", "bindgen"])
        .args(["--bin", "uniffi-bindgen", "--", "generate"])
        .arg("--library")
        .arg(library)
        .args(["--language", language, "--no-format", "--out-dir"])
        .arg(out))
}

pub fn bindings() -> Result<()> {
    let library = host_library()?;
    let out = target_dir().join("bindings");
    generate(&library, "kotlin", &out.join("kotlin"))?;
    generate(&library, "swift", &out.join("swift"))?;
    println!("bindings written to {}", out.display());
    Ok(())
}

pub fn android(release: bool) -> Result<()> {
    ensure!(
        env::var_os("ANDROID_NDK_HOME").is_some() || env::var_os("ANDROID_HOME").is_some(),
        "set ANDROID_HOME (and install the NDK) or ANDROID_NDK_HOME"
    );
    ensure!(
        cargo()
            .args(["ndk", "--version"])
            .output()
            .is_ok_and(|o| o.status.success()),
        "cargo-ndk is missing: cargo install cargo-ndk"
    );
    let app = root().join("apps/android");

    let mut build = cargo();
    build.arg("ndk");
    for abi in ANDROID_ABIS {
        build.args(["-t", abi]);
    }
    // The minimum API level matches `minSdk` in the Gradle build.
    build
        .args(["--platform", "26", "-o"])
        .arg(app.join("app/src/main/jniLibs"))
        .args(["build", "-p", "ffi-mobile"]);
    if release {
        build.arg("--release");
    }
    run(&mut build)?;

    generate(&host_library()?, "kotlin", &app.join("app/src/main/java"))?;
    design_gen::Tokens::load(&root())?.write_android(&root())?;

    let wrapper = app.join(if cfg!(windows) {
        "gradlew.bat"
    } else {
        "gradlew"
    });
    let gradle = if wrapper.exists() {
        wrapper
    } else {
        PathBuf::from(if cfg!(windows) {
            "gradle.bat"
        } else {
            "gradle"
        })
    };
    let task = if release {
        "assembleRelease"
    } else {
        "assembleDebug"
    };
    run(command(gradle).current_dir(&app).arg(task))
        .context("Gradle failed. Without a wrapper, a Gradle installation is needed")
}

pub fn ios(release: bool) -> Result<()> {
    if !cfg!(target_os = "macos") {
        bail!("iOS builds need macOS and Xcode. `cargo xtask bindings` works anywhere");
    }
    let app = root().join("apps/ios");
    let generated = app.join("Generated");
    for target in IOS_TARGETS {
        run(command("rustup").args(["target", "add", target]))?;
        let mut build = cargo();
        build.args(["build", "-p", "ffi-mobile", "--target", target]);
        if release {
            build.arg("--release");
        }
        run(&mut build)?;
    }
    let library = |target: &str| {
        target_dir()
            .join(target)
            .join(profile(release))
            .join("libffi_mobile.a")
    };

    if generated.exists() {
        fs::remove_dir_all(&generated)?;
    }
    let swift = generated.join("swift");
    let headers = generated.join("headers");
    generate(&library(IOS_TARGETS[0]), "swift", &swift)?;
    fs::create_dir_all(&headers)?;
    // Xcode looks for a file with exactly this name.
    for (from, to) in [
        ("HouseholdCoreFFI.h", "HouseholdCoreFFI.h"),
        ("HouseholdCoreFFI.modulemap", "module.modulemap"),
    ] {
        fs::rename(swift.join(from), headers.join(to))
            .with_context(|| format!("uniffi-bindgen did not produce {from}"))?;
    }

    design_gen::Tokens::load(&root())?.write_ios(&root())?;
    crate::i18n::write_ios_strings(&root())?;

    let framework = generated.join("HouseholdCoreFFI.xcframework");
    let mut package = command("xcodebuild");
    package.arg("-create-xcframework");
    for target in IOS_TARGETS {
        package
            .arg("-library")
            .arg(library(target))
            .arg("-headers")
            .arg(&headers);
    }
    run(package.arg("-output").arg(&framework))?;

    run(command("xcodegen").current_dir(&app).arg("generate"))
        .context("XcodeGen is required: brew install xcodegen")?;
    // An unsigned simulator build. Device builds need a signing team in Xcode.
    run(command("xcodebuild").current_dir(&app).args([
        "-project",
        "Household.xcodeproj",
        "-scheme",
        "Household",
        "-destination",
        "generic/platform=iOS Simulator",
        "-configuration",
        if release { "Release" } else { "Debug" },
        "ARCHS=arm64",
        "CODE_SIGNING_ALLOWED=NO",
        "build",
    ]))
}

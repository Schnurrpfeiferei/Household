//! The application as tests run it: the one we ship, on a database of its own
//! per test.

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Where the tests of this run keep uploaded documents.
pub fn documents_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("household-test-documents-{}", std::process::id()))
}

/// Where the tests of this run keep the stand-ins for `yt-dlp` and `ffmpeg`,
/// and the folder the video jobs work in.
pub fn video_tools_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("household-test-video-{}", std::process::id()))
}

/// The folder in which video jobs keep their temporary files in tests.
pub fn video_work_dir() -> std::path::PathBuf {
    video_tools_dir().join("work")
}

/// Writes two small programs that act like `yt-dlp` and `ffmpeg` for the links
/// the tests use, so that no test downloads anything:
/// `/private` is a private video, `/long` is skipped by the duration filter,
/// `/silent` has no sound, and any other link is a 40 second video with a caption.
#[cfg(unix)]
fn video_tools() {
    use std::os::unix::fs::PermissionsExt;
    let dir = video_tools_dir();
    let _ = std::fs::create_dir_all(dir.join("work"));
    let yt_dlp = r#"#!/bin/sh
for last; do :; done
case "$last" in
  */private*) echo "ERROR: [Instagram] abc: This video is private. Log in" >&2; exit 1;;
  */long*) echo "[download] video does not pass filter (duration<=300), skipping .." ; exit 0;;
  */silent*) printf silent > video.mp4;;
  *) printf video > video.mp4;;
esac
printf '{"title": "Pizza", "description": "Pizza dough: 500 g flour. #food", "duration": 40}' > video.info.json
"#;
    let ffmpeg = r#"#!/bin/sh
for last; do :; done
case "$last" in
  audio.mp3) if grep -q silent video.mp4; then echo "no audio stream" >&2; exit 1; fi; printf 'ID3audio' > audio.mp3;;
  frame-*.jpg) printf 'ÿØÿàframe' > "$last";;
esac
"#;
    for (name, body) in [("yt-dlp", yt_dlp), ("ffmpeg", ffmpeg)] {
        let path = dir.join(name);
        let _ = std::fs::write(&path, body);
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    }
}

/// The key the tests encrypt secret settings with. It protects nothing.
pub const TEST_SECRETS_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

/// `TEST_DATABASE_URL` names the Postgres server to test on. Each test gets a
/// copy of its database, so the role needs to be allowed to create databases.
pub fn configure() -> ApplicationBuilder {
    let mut app = crate::configure().for_testing(env!("CARGO_MANIFEST_DIR"));
    if let Ok(url) = std::env::var("TEST_DATABASE_URL") {
        app = app.with_env("DATABASE_URL", url);
    }
    app = app.with_env("SECRETS_KEY", TEST_SECRETS_KEY);
    // Tests serve the pages they import from this machine.
    app = app.with_env("IMPORT_ALLOW_LOOPBACK", "true");
    #[cfg(unix)]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        // Written once: rewriting a program that another test runs fails with "text file busy".
        ONCE.call_once(video_tools);
        app = app
            .with_env(
                "IMPORT_YT_DLP",
                video_tools_dir().join("yt-dlp").display().to_string(),
            )
            .with_env(
                "IMPORT_FFMPEG",
                video_tools_dir().join("ffmpeg").display().to_string(),
            )
            .with_env("IMPORT_WORK_DIR", video_work_dir().display().to_string());
    }
    app = app.with_env("DOCUMENTS_DIR", documents_dir().display().to_string());
    app.refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

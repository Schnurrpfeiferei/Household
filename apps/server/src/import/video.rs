//! Short videos (#28): download the caption and the video with `yt-dlp`, read
//! the sound and a few frames with `ffmpeg`, and hand all of it to the AI.
//!
//! Only links of the platforms in `VIDEO_HOSTS` are given to `yt-dlp`, after
//! the link was parsed, and after `--`, so that nothing in a link is read as an
//! option. Every job works in a folder of its own that is deleted when the job
//! ends, also when it fails, times out or the server stops it: the folder is
//! removed by a guard that is dropped with the job, and the programs are
//! killed when their future is dropped.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use uuid::Uuid;

use super::fetch::parse_url;
use crate::config::VideoTools;
use crate::protocol::import::{ImportFailure, MAX_VIDEO_MB, MAX_VIDEO_SECONDS, video_host};

/// How long each program may run.
const DOWNLOAD_TIME: Duration = Duration::from_secs(90);
const FFMPEG_TIME: Duration = Duration::from_secs(30);
/// Frames read from a video, and the longest side of one.
const FRAMES: u32 = 4;
/// The most characters of caption sent.
const MAX_CAPTION_CHARS: usize = 4000;

/// Which programs to run and where to work.
#[derive(Debug, Clone)]
pub struct VideoPrograms {
    pub yt_dlp: String,
    pub ffmpeg: String,
    pub work_dir: Option<PathBuf>,
}

impl Default for VideoPrograms {
    fn default() -> Self {
        Self {
            yt_dlp: "yt-dlp".into(),
            ffmpeg: "ffmpeg".into(),
            work_dir: None,
        }
    }
}

impl From<&VideoTools> for VideoPrograms {
    fn from(tools: &VideoTools) -> Self {
        let dir = tools.work_dir.trim();
        Self {
            yt_dlp: tools.yt_dlp.clone(),
            ffmpeg: tools.ffmpeg.clone(),
            work_dir: (!dir.is_empty()).then(|| PathBuf::from(dir)),
        }
    }
}

/// What a video gave.
#[derive(Debug, Default)]
pub struct Loaded {
    /// The caption, or the title when there is no caption.
    pub caption: String,
    /// The sound as a small MP3, when the video has one.
    pub audio: Option<Vec<u8>>,
    /// A few frames as JPEG, spread over the video.
    pub frames: Vec<Vec<u8>>,
}

/// Checks a link without loading anything: a web address of a supported
/// platform. The normal form of the link is returned.
pub fn check_link(text: &str) -> Result<String, ImportFailure> {
    let url = parse_url(text).map_err(|_| ImportFailure::InvalidUrl)?;
    match url.host_str() {
        Some(host) if video_host(host) => Ok(url.to_string()),
        _ => Err(ImportFailure::UnsupportedVideo),
    }
}

/// The folder of one job, deleted when this is dropped.
struct Scratch(PathBuf);

impl Scratch {
    async fn create(base: Option<&Path>) -> Result<Self, ImportFailure> {
        let base = base.map_or_else(std::env::temp_dir, Path::to_path_buf);
        let dir = base.join(format!("household-video-{}", Uuid::new_v4().simple()));
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|_| ImportFailure::VideoFailed)?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Output {
    ok: bool,
    text: String,
}

/// Runs a program to its end, or kills it after `time`. Its error output is
/// returned in lower case, for telling failures apart.
async fn run(
    program: &str,
    args: &[&str],
    dir: &Path,
    time: Duration,
) -> Result<Output, ImportFailure> {
    let child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| ImportFailure::VideoToolsMissing)?;
    let output = tokio::time::timeout(time, child.wait_with_output())
        .await
        .map_err(|_| ImportFailure::TimedOut)?
        .map_err(|_| ImportFailure::VideoFailed)?;
    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    Ok(Output {
        ok: output.status.success(),
        text: text.to_lowercase(),
    })
}

/// What `yt-dlp` said, as the failure to show.
fn download_failure(said: &str) -> ImportFailure {
    let has = |words: &[&str]| words.iter().any(|w| said.contains(w));
    if has(&["unsupported url"]) {
        ImportFailure::UnsupportedVideo
    } else if has(&["does not pass filter", "max-filesize", "larger than"]) {
        ImportFailure::VideoTooLong
    } else if has(&[
        "private",
        "login",
        "log in",
        "sign in",
        "authentication",
        "not available",
        "unavailable",
        "been removed",
        "does not exist",
        "http error 404",
        "http error 403",
        "no video could be found",
        "empty media response",
        "age-restricted",
    ]) {
        ImportFailure::VideoUnavailable
    } else {
        ImportFailure::VideoFailed
    }
}

fn clip(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect()
}

/// Downloads the video at `url` and reads what can be read without an AI.
/// The temporary files are gone when this returns, or is dropped.
pub async fn load(tools: &VideoPrograms, url: &str) -> Result<Loaded, ImportFailure> {
    let scratch = Scratch::create(tools.work_dir.as_deref()).await?;
    let dir = &scratch.0;
    let duration = MAX_VIDEO_SECONDS.to_string();
    let filter = format!("duration<={duration}");
    let size = format!("{MAX_VIDEO_MB}M");
    let said = run(
        &tools.yt_dlp,
        &[
            "--ignore-config",
            "--no-playlist",
            "--no-warnings",
            "--no-progress",
            "--no-cache-dir",
            "--socket-timeout",
            "20",
            "--max-filesize",
            &size,
            "--match-filter",
            &filter,
            "--write-info-json",
            "-f",
            "b/w",
            "-o",
            "video.%(ext)s",
            "--",
            url,
        ],
        dir,
        DOWNLOAD_TIME,
    )
    .await?;
    let video = find(dir, |name| {
        name.starts_with("video.") && !name.ends_with(".info.json") && !name.ends_with(".part")
    })
    .await;
    let Some(video) = video.filter(|_| said.ok) else {
        // Skipped by the duration filter: no error, and no file.
        return Err(if said.ok {
            ImportFailure::VideoTooLong
        } else {
            download_failure(&said.text)
        });
    };

    let info: serde_json::Value = match tokio::fs::read(dir.join("video.info.json")).await {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => serde_json::Value::Null,
    };
    let text_of = |key: &str| info[key].as_str().map(str::trim).filter(|t| !t.is_empty());
    let caption = clip(
        text_of("description")
            .or_else(|| text_of("title"))
            .unwrap_or(""),
        MAX_CAPTION_CHARS,
    );
    let seconds = info["duration"]
        .as_f64()
        .filter(|d| *d > 0.0)
        .unwrap_or(30.0);
    if seconds > f64::from(MAX_VIDEO_SECONDS) {
        return Err(ImportFailure::VideoTooLong);
    }

    let video = video.to_string_lossy().into_owned();
    // The sound, small enough to send: mono, 16 kHz, 32 kbit/s.
    let audio_made = run(
        &tools.ffmpeg,
        &[
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-i",
            &video,
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-b:a",
            "32k",
            "audio.mp3",
        ],
        dir,
        FFMPEG_TIME,
    )
    .await?;
    let audio = if audio_made.ok {
        tokio::fs::read(dir.join("audio.mp3"))
            .await
            .ok()
            .filter(|bytes| !bytes.is_empty())
    } else {
        None
    };

    let mut frames = Vec::new();
    for n in 1..=FRAMES {
        let at = format!("{:.2}", seconds * f64::from(n) / f64::from(FRAMES + 1));
        let name = format!("frame-{n}.jpg");
        let made = run(
            &tools.ffmpeg,
            &[
                "-nostdin",
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-ss",
                &at,
                "-i",
                &video,
                "-frames:v",
                "1",
                "-vf",
                "scale=640:-2",
                "-q:v",
                "5",
                &name,
            ],
            dir,
            FFMPEG_TIME,
        )
        .await?;
        if made.ok
            && let Ok(bytes) = tokio::fs::read(dir.join(&name)).await
            && !bytes.is_empty()
        {
            frames.push(bytes);
        }
    }
    Ok(Loaded {
        caption,
        audio,
        frames,
    })
}

async fn find(dir: &Path, wanted: impl Fn(&str) -> bool) -> Option<PathBuf> {
    let mut entries = tokio::fs::read_dir(dir).await.ok()?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        if wanted(&entry.file_name().to_string_lossy()) {
            return Some(entry.path());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_links_of_the_platforms_are_taken() {
        for good in [
            "https://www.youtube.com/shorts/abc",
            "https://youtu.be/abc",
            "https://www.instagram.com/reel/abc/",
            "https://vm.tiktok.com/abc/",
            "https://www.tiktok.com/@u/video/1",
        ] {
            assert!(check_link(good).is_ok(), "{good}");
        }
        for bad in [
            "https://example.com/video.mp4",
            "https://evilyoutube.com/x",
            "https://youtube.com.evil.example/x",
            "https://vimeo.com/1",
        ] {
            assert_eq!(
                check_link(bad),
                Err(ImportFailure::UnsupportedVideo),
                "{bad}"
            );
        }
        assert_eq!(check_link("nonsense"), Err(ImportFailure::InvalidUrl));
    }

    #[test]
    fn what_the_downloader_says_becomes_a_failure() {
        assert_eq!(
            download_failure("error: this video is private"),
            ImportFailure::VideoUnavailable
        );
        assert_eq!(
            download_failure("error: login required"),
            ImportFailure::VideoUnavailable
        );
        assert_eq!(
            download_failure("error: unsupported url: https://x"),
            ImportFailure::UnsupportedVideo
        );
        assert_eq!(
            download_failure("file is larger than max-filesize"),
            ImportFailure::VideoTooLong
        );
        assert_eq!(download_failure("boom"), ImportFailure::VideoFailed);
    }
}

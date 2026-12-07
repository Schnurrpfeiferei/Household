use laravel::config::Section;

/// Importing a recipe from a web page.
#[derive(Clone, Section)]
pub struct Imports {
    /// Lets an import load a page from this machine itself (`127.0.0.1`). Off
    /// by default, so that a link cannot reach the server's own services; only
    /// tests and development, which serve a page of their own, turn it on.
    /// Other private networks stay refused either way.
    #[env("IMPORT_ALLOW_LOOPBACK", default = false)]
    pub allow_loopback: bool,
}

/// The programs that download and read short videos (#28).
#[derive(Clone, Section)]
pub struct VideoTools {
    /// The `yt-dlp` program. The server image has one at a pinned version.
    #[env("IMPORT_YT_DLP", default = "yt-dlp")]
    pub yt_dlp: String,
    /// The `ffmpeg` program.
    #[env("IMPORT_FFMPEG", default = "ffmpeg")]
    pub ffmpeg: String,
    /// Where a job keeps its temporary files, which it deletes when it ends.
    /// Empty means the system's temporary folder.
    #[env("IMPORT_WORK_DIR", default = "")]
    pub work_dir: String,
}

use laravel::config::Section;

/// Where uploaded documents are kept and what the server accepts.
#[derive(Clone, Section)]
pub struct Documents {
    /// The folder the files are written to. Mount a volume here.
    #[env("DOCUMENTS_DIR", default = "storage/documents")]
    pub dir: String,
    /// Largest file, in megabytes.
    #[env("DOCUMENTS_MAX_MB", default = 25)]
    pub max_mb: u32,
    /// Allowed types, separated by commas; `image/*` allows every image type.
    /// Empty means the built-in list.
    #[env("DOCUMENTS_TYPES", default = "")]
    pub types: String,
}

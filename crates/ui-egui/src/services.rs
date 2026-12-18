//! Optional services supplied by an embedding host.

use std::path::PathBuf;
use std::sync::mpsc;

/// What a host-provided non-blocking file dialog should pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileDialogKind {
    Open,
    OpenMany,
    Save,
    Folder,
}

/// One file-type filter for a host-provided file dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Non-blocking file-dialog request handed to [`Services::file_dialog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileDialogRequest {
    pub kind: FileDialogKind,
    pub title: Option<String>,
    pub filters: Vec<FileDialogFilter>,
    pub directory: Option<PathBuf>,
    pub file_name: Option<String>,
}

/// Asynchronous result of [`Services::file_dialog`]: `Ok(paths)` (empty = cancelled) or `Err(message)`.
pub type FileDialogAnswer = Result<Vec<PathBuf>, String>;

/// Non-blocking file-dialog handler supplied by an embedding host (e.g. OpenHarmony `FilesPlugin`).
pub type FileDialogFn = Box<dyn Fn(FileDialogRequest) -> mpsc::Receiver<FileDialogAnswer>>;

/// External URL opener supplied by an embedding host (e.g. OpenHarmony `UrlClient`).
pub type OpenUrlFn = Box<dyn Fn(&str) -> Result<(), String>>;

#[derive(Default)]
pub struct Services {
    /// Identity of this distribution; `None` keeps MaterialCraft's identity.
    pub branding: Option<crate::Branding>,
    /// Non-blocking file picker service polled on later frames without blocking the UI thread.
    pub file_dialog: Option<FileDialogFn>,
    /// External URL opener; when `None`, falls back to `egui::Context::open_url`.
    pub open_url: Option<OpenUrlFn>,
}

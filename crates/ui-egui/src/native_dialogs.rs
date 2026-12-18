//! The desktop's file dialogs: queued on [`craft_dialogs::Dialogs`], shown at the end of a frame and answered on a later one

#[cfg(not(target_env = "ohos"))]
use craft_dialogs::Answer;
#[cfg(not(target_env = "ohos"))]
pub(crate) use craft_dialogs::FileDialog;
use materialcraft_engine::image::Image;
use serde_json::{Value, json};

use crate::MaterialCraftApp;
use crate::i18n::tr;

#[cfg(not(target_env = "ohos"))]
pub(crate) type Dialogs = craft_dialogs::Dialogs<Then>;

#[cfg(target_env = "ohos")]
#[derive(Clone, Debug)]
pub(crate) struct FileDialog {
    request: crate::FileDialogRequest,
}

#[cfg(target_env = "ohos")]
impl FileDialog {
    pub(crate) fn open() -> Self {
        Self::with_kind(crate::FileDialogKind::Open)
    }

    pub(crate) fn save() -> Self {
        Self::with_kind(crate::FileDialogKind::Save)
    }

    pub(crate) fn folder() -> Self {
        Self::with_kind(crate::FileDialogKind::Folder)
    }

    fn with_kind(kind: crate::FileDialogKind) -> Self {
        Self { request: crate::FileDialogRequest { kind, title: None, filters: Vec::new(), directory: None, file_name: None } }
    }

    pub(crate) fn file_name(mut self, name: impl Into<String>) -> Self {
        self.request.file_name = Some(name.into());
        self
    }

    pub(crate) fn filter(mut self, name: impl Into<String>, extensions: &[&str]) -> Self {
        self.request.filters.push(crate::FileDialogFilter {
            name: name.into(),
            extensions: extensions.iter().map(|ext| ext.trim_start_matches('.').to_ascii_lowercase()).collect(),
        });
        self
    }

    fn into_request(self) -> crate::FileDialogRequest {
        self.request
    }
}

#[cfg(target_env = "ohos")]
#[derive(Default)]
pub(crate) struct Dialogs {
    pending: Vec<(std::sync::mpsc::Receiver<crate::FileDialogAnswer>, Then)>,
}

#[cfg(target_env = "ohos")]
impl Dialogs {
    pub(crate) fn is_open(&self) -> bool {
        !self.pending.is_empty()
    }

    pub(crate) fn queued(&self) -> usize {
        self.pending.len()
    }

    pub(crate) fn raise(&mut self) {}
}

/// What the app does with an answered dialog
pub(crate) enum Then {
    OpenPackage,
    /// `document` is the package the request was for; `before_action` finishes a Save in the unsaved-changes prompt
    SavePackage {
        document: u64,
        copy: bool,
        before_action: bool,
    },
    ImportBitmap(GraphRef),
    ImportResource {
        document: u64,
        vector: bool,
        folder: String,
    },
    /// The Export window's destination for this tab
    ExportDestination(crate::export::ExportTab),
    LoadMesh {
        document: u64,
    },
    SaveImage(Box<Image>),
    /// The 3D view's frame to write as a PNG, OpenEXR or TGA file: width, height and RGBA pixels
    SaveRender(Box<(u32, u32, std::sync::Arc<Vec<u8>>)>),
    /// The mesh the 3D view shows, to write as an OBJ file
    ExportGeometry(std::sync::Arc<materialcraft_engine::geom::Mesh>),
    SaveViewState,
    /// Apply a saved 3D view state, also switching to its mesh when `with_mesh` is set
    LoadViewState {
        with_mesh: bool,
    },
    /// The image file the 2D view draws behind transparent pixels
    BackgroundImage,
    /// Help ▸ Export log: diagnostic events without message details
    ExportLog(String),
    /// The parameters `graph.input.bind` runs with, before the path
    BindInput(Value, GraphRef),
}

/// The active graph when a dialog was requested. Its index can pass to another graph when one is deleted, so its folder-qualified path is part of the identity
#[derive(Clone, PartialEq)]
pub(crate) struct GraphRef {
    document: u64,
    graph: usize,
    path: String,
}

impl GraphRef {
    pub(crate) fn active(app: &MaterialCraftApp) -> GraphRef {
        GraphRef { document: app.session.document_id, graph: app.session.graph, path: app.session.graph().map(|g| g.sbs_path()).unwrap_or_default() }
    }
}

/// A queue for an app that has no window to wake yet (offscreen snapshots and tests)
pub(crate) fn unattached() -> Dialogs {
    #[cfg(not(target_env = "ohos"))]
    {
        craft_dialogs::Dialogs::new(craft_dialogs::Wake::none())
    }
    #[cfg(target_env = "ohos")]
    {
        Dialogs::default()
    }
}

/// A queue whose answers wake the window
pub(crate) fn attached(ctx: &egui::Context) -> Dialogs {
    #[cfg(not(target_env = "ohos"))]
    {
        let ctx = ctx.clone();
        craft_dialogs::Dialogs::new(craft_dialogs::Wake::new(move || ctx.request_repaint()))
    }
    #[cfg(target_env = "ohos")]
    {
        let _ = ctx;
        Dialogs::default()
    }
}

/// Queue a dialog unless one is already open or waiting, in which case the open one comes forward
pub(crate) fn ask(app: &mut MaterialCraftApp, dialog: FileDialog, then: Then) {
    if app.dialogs.is_open() || app.dialogs.queued() > 0 {
        app.dialogs.raise();
    } else {
        dispatch(app, dialog, then);
    }
}

fn dispatch(app: &mut MaterialCraftApp, dialog: FileDialog, then: Then) {
    #[cfg(not(target_env = "ohos"))]
    {
        app.dialogs.ask(dialog, then);
    }
    #[cfg(target_env = "ohos")]
    {
        let Some(handler) = app.services.file_dialog.as_ref() else {
            cancelled(app, then);
            crate::windows::host_files(app);
            return;
        };
        let rx = handler(dialog.into_request());
        app.dialogs.pending.push((rx, then));
    }
}

fn save_dialog(app: &MaterialCraftApp) -> FileDialog {
    let archive = app.session.path.as_deref().is_some_and(materialcraft_engine::file_cmds::is_mcraft);
    let extension = if archive { "mcraft" } else { "sbs" };
    let name = format!("{}.{extension}", materialcraft_engine::formats::safe_file_name(&app.session.pkg.name));

    crate::windows::package_dialog(false, archive).file_name(name)
}

/// File ▸ Save as and Save a copy as: choose where to write the active package
pub(crate) fn save_package(app: &mut MaterialCraftApp, copy: bool) {
    let then = Then::SavePackage { document: app.session.document_id, copy, before_action: false };
    let dialog = save_dialog(app);
    ask(app, dialog, then);
}

/// Help ▸ Export log: ask where to write a diagnostic event log
pub(crate) fn export_log(app: &mut MaterialCraftApp) {
    let text = log_for_export(&app.session);
    let dialog = FileDialog::save().file_name("materialcraft-log.txt").filter(tr("Text"), &["txt"]);
    ask(app, dialog, Then::ExportLog(text));
}

fn log_for_export(session: &materialcraft_engine::Session) -> String {
    use std::fmt::Write as _;

    let mut text = format!("MaterialCraft {}\nMessage details omitted to protect document names and paths.\n", materialcraft_engine::VERSION);

    // Raw Console messages can contain names and paths in platform-specific error formats
    for message in &session.log {
        let event = match message.as_str() {
            message if message.starts_with(materialcraft_engine::WARNING_PREFIX) => "Package warning",
            message if message.starts_with("Opened ") => "Opened package",
            message if message.starts_with("Saved ") => "Saved file",
            message if message.starts_with("Save all: ") => "Saved multiple packages",
            message if message.starts_with("Exported ") => "Exported file",
            _ => "Session message",
        };
        let _ = writeln!(text, "{event}");
    }

    let (failures, unsupported) = session.cook_failures();
    let _ = writeln!(text, "Node errors in the active graph: {}\nUnsupported nodes: {unsupported}", failures.len());
    text
}

/// Save in the unsaved-changes prompt, for a package without a path: waits behind any open dialog
pub(crate) fn save_before_action(app: &mut MaterialCraftApp) {
    let then = Then::SavePackage { document: app.session.document_id, copy: false, before_action: true };
    let dialog = save_dialog(app);
    dispatch(app, dialog, then);
}

/// Apply the answers that arrived since the last frame. Call once per frame
pub(crate) fn poll(app: &mut MaterialCraftApp) {
    // A file dialog's answer is the person's pick, even when an agent's click opened the dialog
    let agent_input = std::mem::take(&mut app.agent_input);
    poll_answers(app);
    app.agent_input = agent_input;
}

#[cfg(not(target_env = "ohos"))]
fn poll_answers(app: &mut MaterialCraftApp) {
    for (then, answer) in app.dialogs.take_answers() {
        match answer {
            Answer::Paths(paths) => match paths.into_iter().next() {
                Some(path) => chosen(app, then, &path),
                None => cancelled(app, then),
            },
            Answer::Saved { path, .. } => chosen(app, then, &path),
            Answer::Cancelled | Answer::Message(_) => cancelled(app, then),
            Answer::Unavailable(why) => {
                app.toast(format!("{}: {why}", tr("The file dialog could not be shown")), true);
                cancelled(app, then);
            }
        }
    }
}

#[cfg(target_env = "ohos")]
fn poll_answers(app: &mut MaterialCraftApp) {
    if app.dialogs.pending.is_empty() {
        return;
    }
    let pending = std::mem::take(&mut app.dialogs.pending);
    let mut ready = Vec::new();
    for (rx, then) in pending {
        match rx.try_recv() {
            Ok(answer) => ready.push((then, answer)),
            Err(std::sync::mpsc::TryRecvError::Empty) => app.dialogs.pending.push((rx, then)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => ready.push((then, Ok(Vec::new()))),
        }
    }
    for (then, answer) in ready {
        match answer {
            Ok(paths) => match paths.into_iter().next() {
                Some(path) => chosen(app, then, &path),
                None => cancelled(app, then),
            },
            Err(why) => {
                app.toast(format!("{}: {why}", tr("The file dialog could not be shown")), true);
                cancelled(app, then);
            }
        }
    }
}

fn cancelled(app: &mut MaterialCraftApp, then: Then) {
    if matches!(then, Then::SavePackage { before_action: true, .. }) {
        crate::unsaved::finish_save_dialog(app, false);
    }
}

fn chosen(app: &mut MaterialCraftApp, then: Then, path: &std::path::Path) {
    let picked = path.display().to_string();
    match then {
        Then::OpenPackage => crate::windows::open_path(app, &picked),
        Then::SavePackage { document, copy, before_action } => {
            let saved = save_to(app, document, copy, &picked);
            if before_action {
                crate::unsaved::finish_save_dialog(app, saved);
            }
        }
        Then::ImportBitmap(target) => {
            if GraphRef::active(app) == target {
                crate::graph::import_bitmap_file(app, &picked);
            } else {
                not_applied(app);
            }
        }
        Then::ImportResource { document, vector, folder } => {
            // A resource picker belongs to the package that opened it, even after another package becomes active
            if app.run("package.activate", json!({"document": document})).is_none() {
                return;
            }

            let command = if vector { "file.importVector" } else { "file.importBitmap" };
            app.run(command, json!({"path": picked, "folder": folder}));
        }
        Then::ExportDestination(tab) => {
            let settings = app.ui.export_draft.get_or_insert_with(|| app.ui.export.clone());
            match tab {
                crate::export::ExportTab::MaterialX => settings.material.folder = picked,
                crate::export::ExportTab::Mcmat => settings.material.archive = picked,
                crate::export::ExportTab::FromGraph | crate::export::ExportTab::Batch => settings.destination = picked,
            }
        }
        Then::LoadMesh { document } => {
            if app.session.document_id == document {
                app.run("view.3d.loadMesh", json!({"path": picked}));
            } else {
                not_applied(app);
            }
        }
        Then::SaveImage(image) => save_image(app, &image, path),
        Then::SaveRender(frame) => {
            let (width, height, pixels) = *frame;
            let snapshot = materialcraft_engine::DisplaySnapshot::render_to(width, height, pixels, path.to_path_buf());
            if app.run_with_display_snapshot("view.3d.saveRender", json!({}), snapshot).0.is_some() {
                app.toast(format!("{} {picked}", tr("Saved")), false);
            }
        }
        Then::ExportGeometry(mesh) => {
            let snapshot = materialcraft_engine::DisplaySnapshot::geometry_to(mesh, path.to_path_buf());
            if app.run_with_display_snapshot("view.3d.exportGeometry", json!({}), snapshot).0.is_some() {
                app.toast(format!("{} {picked}", tr("Saved")), false);
            }
        }
        Then::ExportLog(text) => match materialcraft_engine::formats::write_atomic(path, text.as_bytes()) {
            Ok(()) => app.toast_only(format!("{} {picked}", tr("Saved")), false),
            Err(error) => app.toast_only(format!("{}: {error}", tr("The log could not be saved")), true),
        },
        Then::SaveViewState => {
            if app.run("view.3d.saveState", json!({"path": picked})).is_some() {
                app.toast(format!("{} {picked}", tr("Saved")), false);
            }
        }
        Then::LoadViewState { with_mesh } => {
            app.run("view.3d.loadState", json!({"path": picked, "mesh": with_mesh}));
        }
        Then::BackgroundImage => {
            app.run("view.2d", json!({"background": picked}));
        }
        Then::BindInput(mut parameters, target) => {
            if GraphRef::active(app) != target {
                not_applied(app);
                return;
            }

            parameters["path"] = json!(picked);
            app.run("graph.input.bind", parameters);
        }
    }
}

/// The commands behind these dialogs act on the active graph, so an answer for a graph that is no longer active, or was renamed or moved, is reported instead of applied
fn not_applied(app: &mut MaterialCraftApp) {
    app.toast(tr("Not applied: the active graph or package changed while the file dialog was open"), true);
}

/// Save `document` to the chosen path, activating it first when another package became active meanwhile
fn save_to(app: &mut MaterialCraftApp, document: u64, copy: bool, picked: &str) -> bool {
    if app.session.document_id != document && app.run("package.activate", json!({"document": document})).is_none() {
        return false;
    }

    let path = materialcraft_engine::file_cmds::package_path(picked);
    if app.run(if copy { "file.saveCopyAs" } else { "file.save" }, json!({"path": path})).is_none() {
        return false;
    }

    if !copy {
        app.ui.add_recent(&path);
    }
    app.toast(format!("{} {path}", tr("Saved")), false);
    true
}

fn save_image(app: &mut MaterialCraftApp, image: &Image, path: &std::path::Path) {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
    let depth = if ext == "exr" { materialcraft_engine::formats::Depth::F32 } else { materialcraft_engine::formats::Depth::U16 };
    let result =
        materialcraft_engine::formats::encode(image, &ext, depth, !image.is_gray()).and_then(|b| materialcraft_engine::formats::write_atomic(path, &b));
    match result {
        Ok(()) => app.toast(format!("{} {}", tr("Saved"), path.display()), false),
        Err(e) => app.toast(e.to_string(), true),
    }
}

#[cfg(all(test, not(target_env = "ohos")))]
#[path = "native_dialogs.test.rs"]
mod tests;

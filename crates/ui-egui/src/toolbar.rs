//! The main toolbar under the menu bar and the status bar at the bottom of the window.

use egui::{RichText, Ui};
use egui_phosphor::regular as icon;

use crate::MaterialCraftApp;
use crate::i18n::tr;
use crate::theme::Tokens;

pub fn main_toolbar(app: &mut MaterialCraftApp, ui: &mut Ui) {
    let tk = Tokens::get(ui.ctx());
    let ctx = ui.ctx().clone();
    egui::Panel::top("main_toolbar").exact_size(30.0).frame(egui::Frame::NONE.fill(tk.chrome).inner_margin(egui::Margin::symmetric(6, 2))).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let (u, r) = (crate::menus::enabled(app, "edit.undo"), crate::menus::enabled(app, "edit.redo"));
            let modality = crate::shell::modality::Modality::capture(app, &ctx);
            // The branding needs its own room after the commands. When it no longer fits it drops
            // first; when even the commands do not fit, the command strip scrolls, so every
            // command stays reachable at any width.
            const COMMAND_BUTTON: f32 = 24.0;
            const COMMAND_COUNT: usize = 6;
            const COMMAND_SPACER: f32 = 6.0;
            let name = app.display_name();
            let font = egui::TextStyle::Body.resolve(ui.style());
            let name_width = ui.painter().layout_no_wrap(name.to_owned(), font, tk.accent).size().x;
            let branding_width = name_width + 20.0 + ui.spacing().item_spacing.x;
            // Six buttons, the two spacers between the command groups, and a gap between each pair
            // of the eight items. Exact because `icon_button` allocates its fixed square.
            let commands_width =
                COMMAND_COUNT as f32 * COMMAND_BUTTON + 2.0 * COMMAND_SPACER + (COMMAND_COUNT + 1) as f32 * ui.spacing().item_spacing.x;
            let available = ui.available_width();
            let show_branding = available - commands_width >= branding_width;
            let strip_width = if show_branding { available - branding_width } else { available };
            ui.allocate_ui_with_layout(egui::vec2(strip_width, ui.available_height()), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let scroll = egui::ScrollArea::horizontal()
                    .id_salt("main_toolbar_commands")
                    .min_scrolled_width(0.0)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
                scroll.show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        let mut b = |ui: &mut Ui, ic: &str, tip: &str, id: &str, on: bool| {
                            let r = ui.add_enabled_ui(on && modality.allows(id), |ui| crate::widgets::icon_button(ui, ic, tip, false, 24.0)).inner;
                            if r.clicked() {
                                crate::menus::invoke(app, &ctx, id);
                            }
                        };
                        b(ui, icon::FILE_PLUS, tr("New graph... (Ctrl+N)"), "ui.newGraph", true);
                        b(ui, icon::FOLDER_OPEN, tr("Open package... (Ctrl+O)"), "file.open", true);
                        b(ui, icon::FLOPPY_DISK, tr("Save (Ctrl+S)"), "file.save", true);
                        ui.add_space(6.0);
                        b(ui, icon::ARROW_U_UP_LEFT, tr("Undo (Ctrl+Z)"), "edit.undo", u);
                        b(ui, icon::ARROW_U_UP_RIGHT, tr("Redo (Ctrl+Y)"), "edit.redo", r);
                        ui.add_space(6.0);
                        b(ui, icon::EXPORT, tr("Export outputs... (Ctrl+Shift+E)"), "ui.export", true);
                    });
                });
            });
            if show_branding {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(name).strong().color(tk.accent));
                    crate::branding::icon(ui, app.services.branding, 20.0);
                });
            }
        });
    });
}

pub fn status_bar(app: &mut MaterialCraftApp, ui: &mut Ui) {
    let tk = Tokens::get(ui.ctx());
    egui::Panel::bottom("status_bar").exact_size(22.0).frame(egui::Frame::NONE.fill(tk.chrome).inner_margin(egui::Margin::symmetric(8, 0))).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            let busy = app.cooker.busy();
            if app.cooker.suspended {
                ui.label(
                    RichText::new(tr("Engine suspended: choose Suspend engine in the Tools menu again (Shift+Escape) to resume")).size(11.0).color(tk.warning),
                );
            } else if busy {
                ui.add(egui::Spinner::new().size(12.0));
                ui.label(RichText::new(tr("Computing...")).size(11.0).color(tk.text_dim));
            } else if !app.status.is_empty() {
                ui.label(RichText::new(&app.status).size(11.0).color(tk.text_dim));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let cache = app.session.cache.lock().map(|c| c.bytes()).unwrap_or(0);
                let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
                let preview = app.session.preview_size.map_or_else(|| tr("full size").to_string(), |p| format!("{p} px"));
                let text = format!(
                    "{}: CPU ({threads} {})  |  {}: {:.0} ms  |  {}: {preview}  |  {}: {} MB  |  {} {}",
                    tr("Engine"),
                    tr("threads"),
                    tr("Last compute"),
                    app.session.cooked.ms,
                    tr("Preview"),
                    tr("Cache"),
                    cache >> 20,
                    tr("Version"),
                    materialcraft_engine::VERSION,
                );
                ui.label(RichText::new(text).size(11.0).color(tk.text_dim));
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::{By, NodeT, Queryable};

    use crate::{MaterialCraftApp, state::UiState};

    fn harness(block: impl FnOnce(&mut MaterialCraftApp)) -> egui_kittest::Harness<'static, MaterialCraftApp> {
        harness_at(800.0, block)
    }

    fn harness_at(width: f32, block: impl FnOnce(&mut MaterialCraftApp)) -> egui_kittest::Harness<'static, MaterialCraftApp> {
        let mut app = MaterialCraftApp::headless(materialcraft_engine::sample_session(), UiState::default());
        block(&mut app);
        let mut fonts_installed = false;
        let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(width, 100.0)).build_ui_state(
            move |ui, app: &mut MaterialCraftApp| {
                if std::mem::replace(&mut fonts_installed, true) {
                    super::main_toolbar(app, ui);
                } else {
                    crate::theme::install(ui.ctx());
                }
            },
            app,
        );
        harness.run_steps(3);
        harness
    }

    // Each button's position in the toolbar. The labels change with the UI language.
    const NEW_GRAPH: usize = 0;
    const OPEN: usize = 1;
    const SAVE: usize = 2;
    const EXPORT: usize = 5;

    fn off(harness: &egui_kittest::Harness<'static, MaterialCraftApp>, button: usize) -> bool {
        harness.get_all(By::new().role(egui::accesskit::Role::Button)).nth(button).expect("the toolbar has this button").accesskit_node().is_disabled()
    }

    #[test]
    fn toolbar_overflow_hides_branding_first() {
        // With room for all of it, the branding shows.
        let roomy = harness(|_| {});
        assert!(roomy.query_by_label("MaterialCraft").is_some(), "the branding shows when there is room");

        // Wider than the command buttons, narrower than the buttons plus the branding: the branding
        // goes and every command button stays.
        let narrow = harness_at(220.0, |_| {});
        assert!(narrow.query_by_label("MaterialCraft").is_none(), "a narrow toolbar hides the branding before a command");
        assert_eq!(narrow.get_all(By::new().role(egui::accesskit::Role::Button)).count(), 6, "every command button stays");
    }

    #[test]
    fn toolbar_scrolls_the_commands_when_they_do_not_fit() {
        // Narrower than the command strip itself: the branding is gone and the command content is
        // wider than the viewport, so it must scroll instead of clipping. The last command reaches
        // past the viewport edge, which is exactly what scrolling brings back into view.
        const VIEWPORT: f32 = 120.0;
        let very_narrow = harness_at(VIEWPORT, |_| {});
        assert!(very_narrow.query_by_label("MaterialCraft").is_none(), "no room for the branding");

        let rects: Vec<egui::Rect> =
            very_narrow.get_all(By::new().role(egui::accesskit::Role::Button)).map(|button| button.rect()).collect();
        assert_eq!(rects.len(), 6, "the command strip keeps every command");
        let content_left = rects.iter().map(|rect| rect.min.x).fold(f32::INFINITY, f32::min);
        let content_right = rects.iter().map(|rect| rect.max.x).fold(f32::NEG_INFINITY, f32::max);
        assert!(
            content_right - content_left > VIEWPORT,
            "the command content overflows the {VIEWPORT}-point viewport, so it scrolls: {content_left}..{content_right}"
        );
        assert!(content_right > VIEWPORT, "the last command reaches past the viewport edge, reachable only by scrolling");
    }

    #[test]
    fn toolbar_buttons_match_the_commands_a_blocker_allows() {
        let free = harness(|_| {});
        assert!(!off(&free, NEW_GRAPH) && !off(&free, OPEN) && !off(&free, SAVE) && !off(&free, EXPORT));

        let dialog = harness(|app| app.ui.windows.about = true);
        assert!(off(&dialog, NEW_GRAPH) && off(&dialog, OPEN) && off(&dialog, SAVE) && off(&dialog, EXPORT));

        let file_dialog = harness(|app| app.dialogs.ask(craft_dialogs::FileDialog::open(), crate::native_dialogs::Then::OpenPackage));
        assert!(!off(&file_dialog, OPEN), "a file dialog leaves Open enabled, which brings it forward");
        assert!(off(&file_dialog, SAVE));
    }
}

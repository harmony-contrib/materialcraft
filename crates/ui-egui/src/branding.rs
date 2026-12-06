//! Host identity for separately distributed clean-room MaterialCraft adaptations.

/// A host-owned display name, PNG icon and About attribution.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

#[cfg(feature = "upstream-branding")]
pub(crate) const ICON_PNG: Option<&[u8]> = Some(include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.materialcraft.png"));
#[cfg(not(feature = "upstream-branding"))]
pub(crate) const ICON_PNG: Option<&[u8]> = None;

fn texture(ctx: &egui::Context, bytes: &'static [u8]) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique(("materialcraft-brand", bytes.as_ptr(), bytes.len()));
    if let Some(texture) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return texture;
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    let texture = reader.decode().ok().map(|img| {
        let img = img.to_rgba8();
        let color = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        ctx.load_texture("materialcraft-brand", color, egui::TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

pub(crate) fn icon(ui: &mut egui::Ui, branding: Option<Branding>, size: f32) {
    if let Some(texture) = texture(ui.ctx(), branding.map_or(ICON_PNG.unwrap_or_default(), |b| b.icon_png)) {
        ui.image((texture.id(), egui::vec2(size, size)));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn host_identity_controls_titles_without_changing_package_names() {
        let mut app = crate::MaterialCraftApp::headless(materialcraft_engine::new_session(), crate::UiState::default());
        assert_eq!(app.display_name(), "MaterialCraft");
        let package_name = app.session.pkg.name.clone();
        app.services.branding = Some(Branding { name: "shadrune", icon_png: b"", attribution: "Based on MaterialCraft" });
        assert_eq!(app.display_name(), "shadrune");
        app.refresh_framework_identity();
        assert_eq!(app.framework_host.app().name, "shadrune");
        assert_eq!(app.framework_host.icon_png(), Some(b"".as_slice()));
        assert!(app.window_title().starts_with("shadrune - "));
        app.session.modified = true;
        assert!(app.window_title().ends_with(" *"));
        assert_eq!(app.session.pkg.name, package_name);
        let about = crate::menus::list(&app, &egui::Context::default()).as_array().unwrap().iter().find(|i| i["id"] == "ui.about").unwrap().clone();
        assert_eq!(about["label"], "About shadrune...");
    }

    #[test]
    fn invalid_host_icon_is_omitted_without_reusing_the_upstream_icon() {
        let ctx = egui::Context::default();
        let _ = texture(&ctx, ICON_PNG.unwrap_or_default());
        assert!(texture(&ctx, b"invalid PNG").is_none());
        assert!(texture(&ctx, b"").is_none());
    }
}

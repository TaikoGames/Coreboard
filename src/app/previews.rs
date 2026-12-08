//! Board previews: each board keeps a small picture of itself (`preview.png` in its folder),
//! made in the background when you leave the board or open the Boards window, so the Boards
//! window can show what's on every board at a glance.

use std::path::{Path, PathBuf};

use super::*;

/// The preview file in a board's folder.
pub(super) const PREVIEW: &str = "preview.png";
/// Previews are made this many pixels across (shown smaller, sharp on big screens).
const SIDE: u32 = 360;
/// How big previews show in the Boards window.
pub(super) const CARD: Vec2 = vec2(150.0, 96.0);

/// Makes `dir`'s preview from `items` right away (when Core Board closes, so a background
/// thread wouldn't get to finish).
pub(super) fn refresh_now(dir: &Path, items: &[Item]) {
    let file = dir.join(PREVIEW);
    if items.is_empty() {
        let _ = std::fs::remove_file(file);
        return;
    }
    if let Ok(img) = export::thumbnail(&dir.join("images"), items, SIDE) {
        let tmp = file.with_extension("png.tmp");
        if img.save_with_format(&tmp, image::ImageFormat::Png).is_ok() {
            let _ = std::fs::rename(&tmp, &file);
        }
    }
}

/// Makes `dir`'s preview from `items` in the background (removes it for an empty board).
pub(super) fn refresh(dir: &Path, items: Vec<Item>) {
    let file = dir.join(PREVIEW);
    if items.is_empty() {
        let _ = std::fs::remove_file(file);
        return;
    }
    let images = dir.join("images");
    std::thread::spawn(move || {
        if let Ok(img) = export::thumbnail(&images, &items, SIDE) {
            // Written aside first, so the Boards window never reads half a picture.
            let tmp = file.with_extension("png.tmp");
            if img.save_with_format(&tmp, image::ImageFormat::Png).is_ok() {
                let _ = std::fs::rename(&tmp, &file);
            }
        }
    });
}

impl CoreBoardApp {
    /// Brings this board's preview up to date (in the background).
    pub(super) fn refresh_preview(&self) {
        if self.store.unreadable.is_none() {
            refresh(&self.store.dir, self.board.items.clone());
        }
    }

    /// A board's preview, loaded once per opening of the Boards window.
    pub(super) fn preview_of(
        &mut self,
        ctx: &egui::Context,
        dir: &PathBuf,
    ) -> Option<egui::TextureId> {
        if !self.previews.contains_key(dir) {
            let texture = image::open(dir.join(PREVIEW)).ok().map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                ctx.load_texture(
                    format!("preview:{}", dir.display()),
                    ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()),
                    TextureOptions::LINEAR,
                )
            });
            self.previews.insert(dir.clone(), texture);
        }
        self.previews.get(dir)?.as_ref().map(|t| t.id())
    }

    /// The other boards as preview cards; returns the one clicked.
    pub(super) fn board_cards(&mut self, ui: &mut egui::Ui, dirs: &[PathBuf]) -> Option<PathBuf> {
        let mut open = None;
        let ctx = ui.ctx().clone();
        let per_row = 3;
        for row in dirs.chunks(per_row) {
            ui.horizontal(|ui| {
                for dir in row {
                    ui.vertical(|ui| {
                        ui.set_width(CARD.x);
                        let preview = self.preview_of(&ctx, dir);
                        let button = match preview {
                            Some(tex) => {
                                let size = self
                                    .previews
                                    .get(dir)
                                    .and_then(|t| t.as_ref())
                                    .map(|t| t.size_vec2())
                                    .unwrap_or(CARD);
                                // Fitted into the card, keeping its shape.
                                let scale = (CARD.x / size.x).min(CARD.y / size.y);
                                ui.add_sized(CARD, egui::Button::image((tex, size * scale)))
                            }
                            None => ui.add_sized(
                                CARD,
                                egui::Button::new(
                                    egui::RichText::new(tr("No preview yet")).weak().small(),
                                ),
                            ),
                        };
                        let name = boards::display_name(dir);
                        ui.add(egui::Label::new(egui::RichText::new(&name).small()).truncate());
                        if button.on_hover_text(dir.display().to_string()).clicked() {
                            open = Some(dir.clone());
                        }
                    });
                }
            });
            ui.add_space(4.0);
        }
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_and_removes_previews() {
        let dir = std::env::temp_dir().join(format!("coreboard-preview-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("images")).unwrap();
        image::RgbaImage::from_pixel(40, 20, image::Rgba([200, 30, 30, 255]))
            .save(dir.join("images/a.png"))
            .unwrap();
        let items = vec![
            Item {
                id: 1,
                file: "a.png".into(),
                pos: [0.0, 0.0],
                size: [400.0, 200.0],
                ..Item::default()
            },
            Item {
                id: 2,
                pos: [0.0, 260.0],
                size: [200.0, 100.0],
                kind: Kind::Note {
                    text: "hi".into(),
                    color: 0,
                },
                ..Item::default()
            },
        ];
        let img = export::thumbnail(&dir.join("images"), &items, SIDE).unwrap();
        assert!(img.width() <= SIDE && img.height() <= SIDE);
        // The picture's red is in the preview.
        assert!(img.pixels().any(|p| p.0[0] > 180 && p.0[1] < 60));
        refresh(&dir, items);
        for _ in 0..50 {
            if dir.join(PREVIEW).exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(dir.join(PREVIEW).exists());
        refresh(&dir, Vec::new());
        assert!(!dir.join(PREVIEW).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

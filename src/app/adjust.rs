//! Adjust: brightness, contrast and saturation for the selected pictures, for dark scans or
//! washed-out photos. The picture files are never changed; the look is saved with the board and
//! shows everywhere the picture does (board, focus view, exports, copies, contact sheets).

use super::*;
use crate::board::Adjust;

pub(super) struct Adjusting {
    ids: Vec<u64>,
    values: Adjust,
    /// One undo step for the whole time the window is open.
    checkpointed: bool,
}

impl CoreBoardApp {
    /// A (or right-click → Adjust…): opens the window for the selected pictures.
    pub(super) fn open_adjust(&mut self) {
        let ids: Vec<u64> = self
            .board
            .items
            .iter()
            .filter(|i| self.selection.contains(&i.id) && i.is_image())
            .map(|i| i.id)
            .collect();
        let Some(first) = ids
            .first()
            .and_then(|id| self.board.items.iter().find(|i| i.id == *id))
        else {
            self.toast(tr("Select a picture to adjust").into());
            return;
        };
        self.adjusting = Some(Adjusting {
            values: first.adjust,
            ids,
            checkpointed: false,
        });
    }

    pub(super) fn adjusting(&self) -> bool {
        self.adjusting.is_some()
    }

    /// Sets the pictures' look, and drops cached looks they no longer use.
    fn apply_adjust(&mut self, values: Adjust) {
        let Some(adjusting) = &mut self.adjusting else {
            return;
        };
        let first_change = !std::mem::replace(&mut adjusting.checkpointed, true);
        let ids = adjusting.ids.clone();
        if first_change {
            self.checkpoint();
        }
        let mut files = Vec::new();
        for item in &mut self.board.items {
            if ids.contains(&item.id) {
                item.adjust = values;
                files.push(item.file.clone());
            }
        }
        // Each look of a big picture is a big texture: keep only the ones on screen.
        let showing: HashSet<String> = self.shown_keys.values().cloned().collect();
        self.textures.retain(|key, _| {
            !(key.contains("#adj") && files.iter().any(|f| key.starts_with(f.as_str())))
                || showing.contains(key)
        });
        self.touch();
    }

    pub(super) fn adjust_window(&mut self, ctx: &egui::Context) {
        let Some(adjusting) = &self.adjusting else {
            return;
        };
        let mut values = adjusting.values;
        let count = adjusting.ids.len();
        let mut apply = false;
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter));
        egui::Window::new(tr("Adjust"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::RIGHT_TOP, vec2(-16.0, 56.0))
            .show(ctx, |ui| {
                if count > 1 {
                    ui.label(
                        egui::RichText::new(trf("{} pictures", &[&count]))
                            .small()
                            .weak(),
                    );
                }
                egui::Grid::new("adjust-sliders")
                    .num_columns(2)
                    .spacing([12.0, 10.0])
                    .show(ui, |ui| {
                        for (label, value) in [
                            (tr("Brightness"), &mut values.brightness),
                            (tr("Contrast"), &mut values.contrast),
                            (tr("Saturation"), &mut values.saturation),
                        ] {
                            ui.label(label);
                            let mut v = *value as i32;
                            let response = ui.add(egui::Slider::new(&mut v, -100..=100));
                            *value = v as i8;
                            // Applied when let go (or for clicks and keys), so dragging stays
                            // smooth on big pictures.
                            if response.drag_stopped()
                                || (response.changed() && !response.dragged())
                            {
                                apply = true;
                            }
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(tr("Reset")).clicked() {
                        values = Adjust::default();
                        apply = true;
                    }
                    close |= ui.button(tr("Done")).clicked();
                });
                ui.label(
                    egui::RichText::new(tr("The picture file isn't changed. Ctrl+Z undoes."))
                        .small()
                        .weak(),
                );
            });
        if let Some(adjusting) = &mut self.adjusting {
            adjusting.values = values;
        }
        if apply {
            self.apply_adjust(values);
        }
        if close {
            // Whatever the sliders show when closing is what stays.
            let changed = self
                .adjusting
                .as_ref()
                .and_then(|a| a.ids.first())
                .and_then(|id| self.board.items.iter().find(|i| i.id == *id))
                .is_some_and(|i| i.adjust != values);
            if changed {
                self.apply_adjust(values);
            }
            self.adjusting = None;
        }
    }
}

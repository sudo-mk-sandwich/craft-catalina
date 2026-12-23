//! The log of a build, with its context menu.

use crate::i18n::{t, Lang, K};
use eframe::egui::{self, Align, Layout, RichText};
use std::collections::VecDeque;

/// What the context menu of the log remembers between frames.
///
/// egui treats a press of any mouse button on a label as the start of a new selection, so a right
/// click would drop the selected text before the menu can offer to copy it. The right button is
/// therefore taken out of the input over the log, before egui sees it (`filter_input`).
#[derive(Default)]
pub struct LogMenu {
    /// Where the log was in the last frame (None when it was not shown).
    area: Option<egui::Rect>,
    /// A right click on the log has happened: open the menu.
    open: bool,
    /// Was text selected when the menu opened?
    had_selection: bool,
    /// Where the "Copy" entry was in the last frame, while the menu is open.
    copy_entry: Option<egui::Rect>,
}

impl LogMenu {
    /// To be called with the input of each frame, before egui processes it.
    pub fn filter_input(&mut self, input: &mut egui::RawInput) {
        self.open = false;
        // Taken: `show` sets it again in every frame in which the log is visible.
        let Some(area) = self.area.take() else { return };
        let open = &mut self.open;
        input.events.retain(|e| match e {
            egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, .. }
                if area.contains(*pos) =>
            {
                *open |= !*pressed;
                false
            }
            _ => true,
        });
    }
}

/// Shows the log. A right click offers to copy the selected text (when there is some) or the whole
/// log. Returns true when something was copied.
pub fn show(ui: &mut egui::Ui, l: Lang, log: &VecDeque<String>, menu: &mut LogMenu) -> bool {
    let mut copied = false;
    // egui collects the selected text while it lays out the lines, and only when a copy has been
    // asked for by then; the press on the menu then drops the selection. So a press on "Copy" is
    // turned into that request here, before the lines.
    if let Some(entry) = menu.copy_entry.take() {
        let pressed_on_it = ui.input(|i| {
            i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p| entry.contains(p))
        });
        if pressed_on_it {
            ui.input_mut(|i| i.events.push(egui::Event::Copy));
            copied = true;
        }
    }
    let row_h = ui.text_style_height(&egui::TextStyle::Monospace);
    let area = egui::ScrollArea::vertical()
        .max_height((ui.available_height() - 10.0).clamp(120.0, 300.0))
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show_rows(ui, row_h, log.len(), |ui, range| {
            // Each line is as wide as the log: a right click beside the text then still counts as
            // one on a line, and egui keeps the selection.
            ui.with_layout(Layout::top_down(Align::Min).with_cross_justify(true), |ui| {
                for i in range {
                    if let Some(line) = log.get(i) {
                        ui.label(RichText::new(line).monospace().small());
                    }
                }
            });
        });
    let response = ui.interact(area.inner_rect, ui.auto_id_with("log-area"), egui::Sense::hover());
    menu.area = Some(area.inner_rect);
    let open = std::mem::take(&mut menu.open);
    if open {
        menu.had_selection = ui
            .ctx()
            .plugin::<egui::text_selection::LabelSelectionState>()
            .lock()
            .has_selection();
    }
    let command = if open {
        Some(egui::SetOpenCommand::Bool(true))
    } else if response.container_clicked() {
        Some(egui::SetOpenCommand::Bool(false))
    } else {
        None
    };
    egui::Popup::menu(&response).open_memory(command).at_pointer_fixed().show(|ui| {
        if menu.had_selection {
            let button = ui.button(t(l, K::CopySelection));
            menu.copy_entry = Some(button.rect);
            if button.clicked() {
                ui.close();
            }
        }
        if ui.button(t(l, K::CopyAllLog)).clicked() {
            let text: Vec<&str> = log.iter().map(|s| s.as_str()).collect();
            ui.ctx().copy_text(text.join("\n"));
            copied = true;
            ui.close();
        }
    });
    copied
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, OutputCommand, PointerButton, Pos2, Rect, Vec2};

    struct App {
        ctx: egui::Context,
        log: VecDeque<String>,
        menu: LogMenu,
        time: f64,
    }

    impl App {
        /// One frame; returns what was put on the clipboard and the positions of the texts.
        fn frame(&mut self, events: Vec<Event>) -> (Vec<String>, Vec<(String, Rect)>) {
            self.time += 0.5;
            let mut input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 500.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            self.menu.filter_input(&mut input);
            let (log, menu) = (&self.log, &mut self.menu);
            let mut out = self.ctx.run_ui(input, |ui| {
                show(ui, Lang::En, log, menu);
            });
            out.textures_delta.clear();
            let copied = out
                .platform_output
                .commands
                .iter()
                .filter_map(|c| match c {
                    OutputCommand::CopyText(s) => Some(s.clone()),
                    _ => None,
                })
                .collect();
            let texts = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some((
                        t.galley.text().to_string(),
                        t.galley.rect.translate(t.pos.to_vec2()),
                    )),
                    _ => None,
                })
                .collect();
            (copied, texts)
        }

        fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) -> Vec<String> {
            let e = Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE };
            self.frame(vec![Event::PointerMoved(pos), e]).0
        }
    }

    fn select_and_right_click(beside_text: bool) {
        let mut app = App {
            ctx: egui::Context::default(),
            log: ["first line of the log", "second line of the log", "third"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            menu: LogMenu::default(),
            time: 0.0,
        };
        app.frame(vec![]);
        let texts = app.frame(vec![]).1;
        let rect = |needle: &str| texts.iter().find(|(t, _)| t.starts_with(needle)).unwrap().1;
        let (a, b) = (rect("first"), rect("second"));
        // drag from the start of line one to the end of line two
        let from = a.left_center() + Vec2::new(0.5, 0.0);
        let to = b.right_center() - Vec2::new(0.5, 0.0);
        app.frame(vec![Event::PointerMoved(from)]);
        app.button(from, PointerButton::Primary, true);
        app.frame(vec![Event::PointerMoved(to)]);
        app.button(to, PointerButton::Primary, false);

        let click = if beside_text { Pos2::new(450.0, rect("third").center().y) } else { b.center() };
        let mut copied = app.button(click, PointerButton::Secondary, true);
        copied.extend(app.button(click, PointerButton::Secondary, false));
        assert!(copied.is_empty(), "a right click must not touch the clipboard: {copied:?}");
        app.frame(vec![]);
        let texts = app.frame(vec![]).1;
        let item = texts.iter().find(|(t, _)| t == "Copy").expect("menu entry Copy").1.center();
        app.frame(vec![Event::PointerMoved(item)]);
        let mut copied = app.button(item, PointerButton::Primary, true);
        copied.extend(app.button(item, PointerButton::Primary, false));
        assert_eq!(copied, vec!["first line of the log\nsecond line of the log".to_string()]);
    }

    #[test]
    fn copies_the_selection_from_the_menu() {
        select_and_right_click(false);
    }

    #[test]
    fn keeps_the_selection_on_a_right_click_beside_the_text() {
        select_and_right_click(true);
    }
}

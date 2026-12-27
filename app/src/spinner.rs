//! A spinner as known from the terminal: - \\ | /, four pictures a second. egui's own spinner asks for
//! a new frame all the time, and every frame draws the whole window again, which cost about 10 % CPU
//! and GPU during a build on an old MacBook.

use eframe::egui;
use std::time::Duration;

const FRAMES: [&str; 4] = ["-", "\\", "|", "/"];
const STEP: f64 = 0.25;

/// Shows the spinner in a square of `size` points. With `moving` off it stands still.
pub fn show(ui: &mut egui::Ui, size: f32, moving: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let time = ui.input(|i| i.time);
    let index = if moving { (time / STEP) as usize % FRAMES.len() } else { 0 };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        FRAMES[index],
        egui::FontId::monospace(size),
        ui.visuals().strong_text_color(),
    );
    if moving && ui.is_rect_visible(rect) {
        // Wake up when the next picture is due. egui takes one frame time off the delay, so add it.
        let frame = f64::from(ui.input(|i| i.predicted_dt));
        ui.ctx().request_repaint_after(Duration::from_secs_f64(STEP - time % STEP + frame + 0.005));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The point of this spinner: no continuous repainting.
    #[test]
    fn asks_for_only_a_few_frames_a_second() {
        let ctx = egui::Context::default();
        let mut delay = Duration::ZERO;
        // The first frames of a new window are repainted anyway (layout, fonts).
        for frame in 0..10 {
            let input = egui::RawInput { time: Some(f64::from(frame) * 0.3), ..Default::default() };
            let mut output = ctx.run_ui(input, |ui| show(ui, 18.0, true));
            output.textures_delta.clear();
            delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }
        assert!(delay >= Duration::from_millis(30), "repaints continuously: {delay:?}");
        assert!(delay <= Duration::from_millis(300), "stands still: {delay:?}");
    }
}

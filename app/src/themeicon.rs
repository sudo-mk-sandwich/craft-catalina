//! The sun and moon buttons of the light/dark switch. They are drawn here: the built-in fonts of
//! this build have no such symbols.

use eframe::egui::{self, Color32, Mesh, Pos2, Stroke, Vec2};

#[derive(Clone, Copy)]
pub enum Symbol {
    Sun,
    Moon,
}

/// A selectable button with the symbol on it.
pub fn button(ui: &mut egui::Ui, selected: bool, symbol: Symbol) -> egui::Response {
    let size = Vec2::new(28.0, ui.spacing().interact_size.y);
    let response = ui.add(egui::Button::selectable(selected, "").min_size(size));
    let color = ui.style().interact_selectable(&response, selected).text_color();
    let c = response.rect.center();
    match symbol {
        Symbol::Sun => sun(ui.painter(), c, color),
        Symbol::Moon => ui.painter().add(moon(c, 6.5, color)),
    };
    response
}

fn sun(painter: &egui::Painter, c: Pos2, color: Color32) -> egui::layers::ShapeIdx {
    for i in 0..8 {
        let ray = Vec2::angled(i as f32 * std::f32::consts::TAU / 8.0);
        painter.line_segment([c + ray * 5.0, c + ray * 7.5], Stroke::new(1.4, color));
    }
    painter.add(egui::Shape::circle_filled(c, 3.2, color))
}

/// A crescent: the band between a three quarter circle and the arc that joins its two ends.
fn moon(c: Pos2, r: f32, color: Color32) -> Mesh {
    const STEPS: u32 = 24;
    let mut mesh = Mesh::default();
    // The circle of the inner arc: through both ends, and deep into the outer circle.
    let inner_center = c + Vec2::new(0.367, -0.367) * r;
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        mesh.colored_vertex(c + Vec2::angled((270.0 * t).to_radians()) * r, color);
        mesh.colored_vertex(inner_center + Vec2::angled((30.0 + 210.0 * t).to_radians()) * (0.732 * r), color);
    }
    for i in 0..STEPS {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    mesh
}

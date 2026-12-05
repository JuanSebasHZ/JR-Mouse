use super::theme::Palette;
use crate::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

// Visual locations follow the numbered manufacturer's diagram, translated
// through KEYMAP to the physical indices used by the Rust protocol.
const BUTTONS: [u8; 7] = [1, 2, 3, 4, 5, 6, 8];
const LANDMARKS: [(f32, f32); 7] = [
    (0.34, 0.21),
    (0.50, 0.23),
    (0.67, 0.21),
    (0.23, 0.45),
    (0.22, 0.34),
    (0.50, 0.48),
    (0.50, 0.37),
];
const OUTLINE: [(f32, f32); 15] = [
    (0.50, 0.075),
    (0.67, 0.055),
    (0.77, 0.13),
    (0.75, 0.30),
    (0.78, 0.46),
    (0.84, 0.61),
    (0.80, 0.77),
    (0.70, 0.89),
    (0.52, 0.96),
    (0.35, 0.90),
    (0.23, 0.80),
    (0.18, 0.66),
    (0.24, 0.49),
    (0.25, 0.32),
    (0.23, 0.13),
];

fn contour() -> &'static [(f32, f32)] {
    static POINTS: std::sync::OnceLock<Vec<(f32, f32)>> = std::sync::OnceLock::new();
    POINTS.get_or_init(|| {
        let mut points = OUTLINE.to_vec();
        // Corner cutting produces a smooth closed quadratic spline.
        for _ in 0..2 {
            points = points
                .iter()
                .zip(points.iter().cycle().skip(1))
                .flat_map(|(&(x, y), &(a, b))| {
                    [
                        (0.75 * x + 0.25 * a, 0.75 * y + 0.25 * b),
                        (0.25 * x + 0.75 * a, 0.25 * y + 0.75 * b),
                    ]
                })
                .collect();
        }
        points
    })
}

pub fn show(ui: &mut Ui, selected: u8, accent: Color32) -> Option<u8> {
    draw(ui, Some(selected), accent)
}

pub fn preview(ui: &mut Ui, light: Color32) {
    draw(ui, None, light);
}

fn draw(ui: &mut Ui, selected: Option<u8>, light: Color32) -> Option<u8> {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 252.0), Sense::hover());
    let palette = Palette::current(ui.ctx());
    let painter = ui.painter_at(rect);
    let scale = rect.height().min(rect.width() / 0.83);
    let device = Rect::from_center_size(rect.center(), egui::vec2(scale * 0.70, scale));
    let map = |x, y| device.min + egui::vec2(x * device.width(), y * device.height());
    let shell: Vec<_> = contour().iter().map(|&(x, y)| map(x, y)).collect();
    let edge = Color32::from_rgb(81, 87, 100);
    let dark = Color32::from_rgb(23, 25, 30);
    let upper = Color32::from_rgb(56, 60, 71);

    for radius in [80.0, 108.0] {
        painter.circle_stroke(
            rect.center(),
            radius,
            Stroke::new(1.0_f32, palette.border.gamma_multiply(0.55)),
        );
    }
    painter.add(Shape::ellipse_filled(
        map(0.51, 0.91),
        egui::vec2(scale * 0.22, scale * 0.063),
        Color32::from_black_alpha(65),
    ));
    painter.line_segment([map(0.5, 0.01), map(0.5, 0.15)], Stroke::new(4.0_f32, dark));
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(map(0.48, 0.59), Color32::from_rgb(65, 70, 83));
    for &point in &shell {
        mesh.colored_vertex(
            point,
            if point.y < map(0.0, 0.39).y {
                upper
            } else {
                dark
            },
        );
    }
    for index in 0..shell.len() as u32 {
        mesh.add_triangle(0, index + 1, (index + 1) % shell.len() as u32 + 1);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(shell, Stroke::new(1.25_f32, edge)));

    let curve = |points: [(f32, f32); 4], stroke| {
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            points.map(|(x, y)| map(x, y)),
            false,
            Color32::TRANSPARENT,
            stroke,
        ));
    };
    curve(
        [(0.50, 0.085), (0.48, 0.19), (0.51, 0.37), (0.50, 0.54)],
        Stroke::new(2.0_f32, dark),
    );
    for side in [0.0, 1.0] {
        let x = |v: f32| if side == 0.0 { v } else { 1.0 - v };
        curve(
            [
                (x(0.28), 0.16),
                (x(0.32), 0.30),
                (x(0.32), 0.40),
                (x(0.37), 0.54),
            ],
            Stroke::new(2.0_f32, edge),
        );
        curve(
            [
                (x(0.27), 0.17),
                (x(0.29), 0.22),
                (x(0.30), 0.32),
                (x(0.32), 0.41),
            ],
            Stroke::new(2.5_f32, light),
        );
        curve(
            [
                (x(0.26), 0.61),
                (x(0.26), 0.71),
                (x(0.31), 0.79),
                (x(0.36), 0.82),
            ],
            Stroke::new(2.0_f32, light.gamma_multiply(0.75)),
        );
    }
    let wheel = Rect::from_min_max(map(0.448, 0.15), map(0.552, 0.31));
    painter.rect(wheel, 7.0, dark, Stroke::new(1.0_f32, edge));
    for row in 0..7 {
        let y = 0.17 + row as f32 * 0.019;
        painter.line_segment([map(0.465, y), map(0.535, y)], Stroke::new(1.0_f32, edge));
    }
    for &(x, y) in &LANDMARKS[3..] {
        painter.rect(
            Rect::from_center_size(map(x, y), egui::vec2(scale * 0.060, scale * 0.087)),
            4.0,
            dark,
            Stroke::new(1.0_f32, edge),
        );
    }
    painter.text(
        map(0.50, 0.74),
        Align2::CENTER_CENTER,
        "JR",
        FontId::proportional(19.0),
        edge,
    );

    let mut activated = None;
    if let Some(selected) = selected {
        for (&button, &(x, y)) in BUTTONS.iter().zip(&LANDMARKS) {
            let center: Pos2 = map(x, y);
            let response = ui.interact(
                Rect::from_center_size(center, Vec2::splat(24.0)),
                ui.make_persistent_id(("mouse-button", button)),
                Sense::click(),
            );
            let label = format!("K{button}");
            let active = button == selected;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, &label)
            });
            let response = response.on_hover_text(&label);
            let highlighted = active || response.hovered() || response.has_focus();
            painter.circle(
                center,
                9.0,
                dark,
                Stroke::new(
                    if highlighted { 2.0 } else { 1.0_f32 },
                    if highlighted { palette.accent } else { edge },
                ),
            );
            painter.text(
                center,
                Align2::CENTER_CENTER,
                button.to_string(),
                FontId::monospace(10.0),
                Color32::WHITE,
            );
            if response.clicked() {
                activated = Some(button);
            }
        }
    }
    activated
}

#[cfg(test)]
mod tests {
    use super::{contour, BUTTONS, LANDMARKS};

    #[test]
    fn device_art_maps_the_seven_physical_button_indices() {
        assert_eq!(BUTTONS, [1, 2, 3, 4, 5, 6, 8]);
        assert_eq!(LANDMARKS.len(), BUTTONS.len());
    }

    #[test]
    fn normalized_device_art_stays_inside_unit_bounds() {
        assert!(contour()
            .iter()
            .chain(&LANDMARKS)
            .all(|&(x, y)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)));
    }
}

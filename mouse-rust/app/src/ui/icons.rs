use crate::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

pub const VIEWBOX_SIZE: f32 = 24.0;

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Dashboard,
    Dpi,
    Buttons,
    Lighting,
    Performance,
    Settings,
    Profiles,
    Mouse,
    Check,
    Warning,
}

impl Icon {
    #[allow(dead_code)]
    pub const ALL: [Self; 10] = [
        Self::Dashboard,
        Self::Dpi,
        Self::Buttons,
        Self::Lighting,
        Self::Performance,
        Self::Settings,
        Self::Profiles,
        Self::Mouse,
        Self::Check,
        Self::Warning,
    ];
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let scale = rect.width().min(rect.height()) / VIEWBOX_SIZE;
    let origin = rect.center() - Vec2::splat(VIEWBOX_SIZE * scale * 0.5);
    let p = |x: f32, y: f32| origin + Vec2::new(x * scale, y * scale);
    let line = Stroke::new((1.7 * scale).max(1.0), color);
    let thin = Stroke::new((1.4 * scale).max(0.8), color);

    let path = |points: &[(f32, f32)], closed: bool, stroke: Stroke| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| p(x, y)).collect();
        painter.add(Shape::line(points.clone(), stroke));
        if closed {
            painter.line_segment([*points.last().unwrap(), points[0]], stroke);
        }
    };

    match icon {
        Icon::Dashboard => {
            path(&[(4., 5.), (20., 5.), (20., 19.), (4., 19.)], true, line);
            path(&[(4., 10.), (20., 10.)], false, thin);
            path(&[(12., 10.), (12., 19.)], false, thin);
        }
        Icon::Dpi => {
            path(
                &[
                    (4., 18.),
                    (4., 12.),
                    (8., 12.),
                    (8., 7.),
                    (12., 7.),
                    (12., 3.),
                ],
                false,
                line,
            );
            path(
                &[(14., 19.), (20., 19.), (20., 13.), (14., 13.)],
                true,
                thin,
            );
        }
        Icon::Buttons => {
            painter.circle_stroke(p(8., 8.), 3.0 * scale, line);
            painter.circle_stroke(p(16., 8.), 3.0 * scale, line);
            path(&[(12., 14.), (12., 20.)], false, line);
            path(&[(9., 17.), (15., 17.)], false, thin);
        }
        Icon::Lighting => {
            path(
                &[
                    (13., 2.),
                    (6., 13.),
                    (11., 13.),
                    (9., 22.),
                    (18., 10.),
                    (13., 10.),
                ],
                true,
                line,
            );
        }
        Icon::Performance => {
            path(
                &[(3., 19.), (7., 13.), (11., 16.), (17., 7.), (21., 4.)],
                false,
                line,
            );
            painter.circle_filled(p(7., 13.), 1.4 * scale, color);
            painter.circle_filled(p(17., 7.), 1.4 * scale, color);
        }
        Icon::Settings => {
            painter.circle_stroke(p(12., 12.), 7.0 * scale, line);
            painter.circle_stroke(p(12., 12.), 2.6 * scale, line);
            for angle in [0.0_f32, 90.0, 180.0, 270.0] {
                let radians = angle.to_radians();
                let start = p(12. + radians.cos() * 8., 12. + radians.sin() * 8.);
                let end = p(12. + radians.cos() * 10., 12. + radians.sin() * 10.);
                painter.line_segment([start, end], line);
            }
        }
        Icon::Profiles => {
            painter.rect_stroke(Rect::from_min_max(p(4., 6.), p(19., 19.)), 2. * scale, line);
            path(&[(7., 3.), (21., 3.), (21., 15.)], false, thin);
            path(&[(8., 11.), (15., 11.)], false, thin);
            path(&[(8., 15.), (12., 15.)], false, thin);
        }
        Icon::Mouse => {
            painter.add(Shape::rect_stroke(
                Rect::from_min_max(p(6., 3.), p(18., 21.)),
                6.0 * scale,
                line,
            ));
            path(&[(12., 3.), (12., 11.)], false, thin);
            painter.circle_filled(p(12., 7.), 0.9 * scale, color);
        }
        Icon::Check => path(&[(4., 12.), (10., 18.), (20., 6.)], false, line),
        Icon::Warning => {
            path(&[(12., 3.), (22., 20.), (2., 20.)], true, line);
            path(&[(12., 9.), (12., 14.)], false, line);
            painter.circle_filled(p(12., 17.), 0.8 * scale, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Icon, VIEWBOX_SIZE};

    #[test]
    fn icons_share_a_stable_square_viewbox() {
        assert_eq!(VIEWBOX_SIZE, 24.0);
        assert!(Icon::ALL.len() >= 6);
    }
}

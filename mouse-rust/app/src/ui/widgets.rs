use crate::egui;
use crate::egui::{
    Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2, Widget,
};

use super::theme::{self, Palette};

pub fn card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let content_width =
        (ui.available_width() - Palette::current(ui.ctx()).card_padding * 2.0).max(0.0);
    theme::card_frame(ui.ctx()).show(ui, |inner| {
        inner.set_min_width(content_width);
        add_contents(inner)
    })
}

pub struct PrimaryButton<'a> {
    label: &'a str,
    min_width: f32,
}

impl<'a> PrimaryButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            min_width: 112.0,
        }
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }
}

impl Widget for PrimaryButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let palette = Palette::current(ui.ctx());
        let font = TextStyle::Button.resolve(ui.style());
        let text = ui.fonts(|fonts| {
            fonts.layout_no_wrap(self.label.to_owned(), font.clone(), Color32::WHITE)
        });
        let desired_size = Vec2::new(
            self.min_width.max(text.size().x + 32.0),
            ui.spacing().interact_size.y,
        );
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());

        if ui.is_rect_visible(rect) {
            let fill = if response.is_pointer_button_down_on() {
                Color32::from_rgb(150, 25, 43)
            } else if response.hovered() {
                Color32::from_rgb(190, 40, 57)
            } else {
                Color32::from_rgb(173, 31, 49)
            };
            ui.painter().rect(
                rect,
                egui::Rounding::same(palette.radius),
                fill,
                focus_stroke(&response, palette, palette.accent),
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                self.label,
                font,
                Color32::WHITE,
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), self.label)
        });
        response
    }
}

pub struct SecondaryButton<'a> {
    label: &'a str,
}

impl<'a> SecondaryButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label }
    }
}

impl Widget for SecondaryButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let palette = Palette::current(ui.ctx());
        let font = TextStyle::Button.resolve(ui.style());
        let text = ui.fonts(|fonts| {
            fonts.layout_no_wrap(self.label.to_owned(), font.clone(), palette.text_primary)
        });
        let desired_size = Vec2::new((text.size().x + 32.0).max(92.0), 36.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click());

        if ui.is_rect_visible(rect) {
            let fill = if response.is_pointer_button_down_on() {
                palette.border
            } else if response.hovered() {
                palette.elevated
            } else {
                palette.surface
            };
            ui.painter().rect(
                rect,
                egui::Rounding::same(palette.radius),
                fill,
                focus_stroke(&response, palette, palette.border),
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                self.label,
                font,
                palette.text_primary,
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), self.label)
        });
        response
    }
}

fn focus_stroke(response: &Response, palette: Palette, border: Color32) -> Stroke {
    if response.has_focus() {
        Stroke::new(2.0_f32, palette.text_primary)
    } else {
        Stroke::new(1.0_f32, border)
    }
}

pub struct Toggle<'a> {
    value: &'a mut bool,
    label: &'a str,
}

impl<'a> Toggle<'a> {
    pub fn new(value: &'a mut bool, label: &'a str) -> Self {
        Self { value, label }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let palette = Palette::current(ui.ctx());
        let (rect, mut response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().clamp(110.0, 180.0), 36.0),
            Sense::click(),
        );
        if response.clicked() {
            *self.value = !*self.value;
            response.mark_changed();
        }

        if ui.is_rect_visible(rect) {
            let rail_size = Vec2::new(38.0, 22.0);
            let rail = Rect::from_center_size(
                Pos2::new(rect.right() - rail_size.x * 0.5, rect.center().y),
                rail_size,
            );
            let rail_fill = if *self.value {
                palette.accent
            } else {
                palette.elevated
            };
            ui.painter().rect_filled(rail, rail_size.y * 0.5, rail_fill);
            if !*self.value {
                ui.painter().rect_stroke(
                    rail,
                    rail_size.y * 0.5,
                    Stroke::new(1.0_f32, palette.border),
                );
            }
            let knob_x = if *self.value {
                rail.right() - rail_size.y * 0.5
            } else {
                rail.left() + rail_size.y * 0.5
            };
            ui.painter()
                .circle_filled(Pos2::new(knob_x, rail.center().y), 8.0, Color32::WHITE);
            ui.painter().text(
                Pos2::new(rect.left(), rect.center().y),
                Align2::LEFT_CENTER,
                self.label,
                TextStyle::Body.resolve(ui.style()),
                palette.text_primary,
            );
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(2.0),
                palette.radius,
                focus_stroke(&response, palette, palette.border),
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                ui.is_enabled(),
                *self.value,
                self.label,
            )
        });
        response
    }
}

pub struct ProgressSlider<'a> {
    value: &'a mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &'a str,
    suffix: &'a str,
}

impl<'a> ProgressSlider<'a> {
    pub fn new(value: &'a mut f32, range: std::ops::RangeInclusive<f32>, label: &'a str) -> Self {
        Self {
            value,
            range,
            label,
            suffix: "",
        }
    }

    pub fn suffix(mut self, suffix: &'a str) -> Self {
        self.suffix = suffix;
        self
    }
}

impl Widget for ProgressSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let palette = Palette::current(ui.ctx());
        let range_start = *self.range.start();
        let range_end = *self.range.end();
        let (rect, mut response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(0.0), 48.0),
            Sense::click_and_drag(),
        );

        if range_end > range_start && (response.dragged() || response.clicked()) {
            if let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) {
                let t = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                let new_value = range_start + (range_end - range_start) * t;
                if (*self.value - new_value).abs() > f32::EPSILON {
                    *self.value = new_value;
                    response.mark_changed();
                }
            }
        }
        *self.value = self.value.clamp(range_start, range_end);

        if response.clicked() {
            response.request_focus();
        }

        if response.has_focus() && ui.is_enabled() {
            ui.ctx().memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let (decrement, increment, home, end) = ui.input(|input| {
                (
                    input.num_presses(egui::Key::ArrowLeft),
                    input.num_presses(egui::Key::ArrowRight),
                    input.key_pressed(egui::Key::Home),
                    input.key_pressed(egui::Key::End),
                )
            });
            let keyboard_value = if home {
                range_start
            } else if end {
                range_end
            } else {
                *self.value + (increment as f32 - decrement as f32)
            }
            .clamp(range_start, range_end);
            if (keyboard_value - *self.value).abs() > f32::EPSILON {
                *self.value = keyboard_value;
                response.mark_changed();
            }
        }

        if ui.is_rect_visible(rect) {
            let rail = Rect::from_min_max(
                Pos2::new(rect.left() + 7.0, rect.bottom() - 11.0),
                Pos2::new(rect.right() - 7.0, rect.bottom() - 7.0),
            );
            let t = if range_end > range_start {
                (*self.value - range_start) / (range_end - range_start)
            } else {
                0.0
            };
            let fill_right = rail.left() + rail.width() * t.clamp(0.0, 1.0);
            ui.painter().rect_filled(rail, 2.0, palette.elevated);
            ui.painter().rect_filled(
                Rect::from_min_max(rail.min, Pos2::new(fill_right, rail.bottom())),
                2.0,
                palette.accent,
            );
            ui.painter()
                .circle_filled(Pos2::new(fill_right, rail.center().y), 7.0, Color32::WHITE);
            ui.painter().circle_stroke(
                Pos2::new(fill_right, rail.center().y),
                7.0,
                Stroke::new(2.0_f32, palette.accent),
            );
            ui.painter().text(
                rect.left_top(),
                Align2::LEFT_TOP,
                self.label,
                TextStyle::Body.resolve(ui.style()),
                palette.text_primary,
            );
            ui.painter().text(
                rect.right_top(),
                Align2::RIGHT_TOP,
                format!("{:.0}{}", *self.value, self.suffix),
                FontId::new(12.0, egui::FontFamily::Proportional),
                palette.text_secondary,
            );
        }
        if response.has_focus() && ui.is_enabled() {
            ui.painter().rect_stroke(
                rect.expand(2.0),
                palette.radius,
                focus_stroke(&response, palette, palette.border),
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::slider(ui.is_enabled(), *self.value as f64, self.label)
        });
        response
    }
}

#[cfg(test)]
mod tests {
    use super::{card, ProgressSlider, Toggle};
    use crate::egui::{
        CentralPanel, Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2,
    };

    #[test]
    fn tab_and_shift_tab_reach_the_slider_and_neighboring_control() {
        let context = Context::default();
        let mut value = 50.0;
        let mut enabled = false;
        let mut render = |events| {
            let mut focus = (false, false);
            let _ = context.run(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let slider =
                            ui.add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"));
                        let toggle = Toggle::new(&mut enabled, "Enabled").show(ui);
                        focus = (slider.has_focus(), toggle.has_focus());
                    });
                },
            );
            focus
        };
        let tab = |shift| {
            vec![Event::Key {
                key: Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers {
                    shift,
                    ..Modifiers::NONE
                },
            }]
        };
        render(Vec::new());
        assert_eq!(render(tab(false)), (true, false));
        assert_eq!(render(tab(false)), (false, true));
        // egui 0.29 resolves backward traversal at the start of the next frame.
        render(tab(true));
        assert_eq!(render(Vec::new()), (true, false));
    }

    #[test]
    fn focused_progress_slider_increments_with_right_arrow() {
        let context = Context::default();
        let mut value = 50.0;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 200.0));
        let mut slider_rect = Rect::NOTHING;
        let _ = context.run(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    slider_rect = ui
                        .add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"))
                        .rect;
                });
            },
        );

        let pointer = slider_rect.center();
        let click = |events| RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        let _ = context.run(
            click(vec![
                Event::PointerMoved(pointer),
                Event::PointerButton {
                    pos: pointer,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ]),
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"));
                });
            },
        );
        let mut has_focus = false;
        let _ = context.run(
            click(vec![Event::PointerButton {
                pos: pointer,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }]),
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    has_focus = ui
                        .add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"))
                        .has_focus();
                });
            },
        );
        assert!(
            has_focus,
            "clicking the slider should give it keyboard focus"
        );

        let mut changed = false;
        let _ = context.run(
            RawInput {
                screen_rect: Some(screen),
                events: vec![Event::Key {
                    key: crate::egui::Key::ArrowRight,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    changed = ui
                        .add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"))
                        .changed();
                });
            },
        );

        assert!(changed, "the arrow key should report a slider value change");
        assert!(value > 50.0, "right arrow should increase the slider value");
    }

    #[test]
    fn card_expands_to_the_available_panel_width() {
        let context = Context::default();
        let mut card_width = 0.0;
        let _ = context.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    card_width = card(ui, |ui| ui.label("Card")).response.rect.width();
                });
            },
        );
        assert!(
            card_width >= 700.0,
            "expected a full-width card, got {card_width}"
        );
    }

    #[test]
    fn progress_slider_never_exceeds_the_width_left_in_a_row() {
        let context = Context::default();
        let mut slider_right = 0.0;
        let mut row_right = 0.0;
        let mut value = 50.0;
        let _ = context.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 240.0))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|row| {
                        row_right = row.max_rect().right();
                        row.add_sized(
                            Vec2::new(180.0, 36.0),
                            crate::egui::Label::new("Brightness"),
                        );
                        slider_right = row
                            .add(ProgressSlider::new(&mut value, 0.0..=100.0, "Brightness"))
                            .rect
                            .right();
                    });
                });
            },
        );
        assert!(
            slider_right <= row_right,
            "slider right edge {slider_right} exceeds row right edge {row_right}"
        );
    }

    #[test]
    fn toggle_click_changes_the_bound_value_and_response() {
        let context = Context::default();
        let mut value = false;
        let mut toggle_rect = Rect::NOTHING;

        let _ = context.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                let response = Toggle::new(&mut value, "RGB").show(ui);
                toggle_rect = response.rect;
            });
        });

        let pointer = toggle_rect.center();
        let click_frame = |events| RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 200.0))),
            events,
            ..Default::default()
        };

        let _ = context.run(
            click_frame(vec![
                Event::PointerMoved(pointer),
                Event::PointerButton {
                    pos: pointer,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ]),
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    Toggle::new(&mut value, "RGB").show(ui);
                });
            },
        );

        let mut changed = false;
        let _ = context.run(
            click_frame(vec![Event::PointerButton {
                pos: pointer,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }]),
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    changed = Toggle::new(&mut value, "RGB").show(ui).changed();
                });
            },
        );

        assert!(changed, "clicking the toggle should report a value change");
        assert!(value, "clicking the toggle should update its bound value");
    }
}

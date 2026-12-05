#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutMode {
    Wide,
    Compact,
}

pub fn classify(available_width: f32) -> LayoutMode {
    if available_width >= 900.0 {
        LayoutMode::Wide
    } else {
        LayoutMode::Compact
    }
}

pub fn split(
    ui: &mut crate::egui::Ui,
    left: impl FnOnce(&mut crate::egui::Ui),
    right: impl FnOnce(&mut crate::egui::Ui),
) {
    let width = ui.available_width();
    if width >= 540.0 {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let left_width = (width - 16.0) * 0.47;
            ui.vertical(|ui| {
                ui.set_width(left_width);
                left(ui);
            });
            ui.vertical(|ui| {
                ui.set_width(width - 16.0 - left_width);
                right(ui);
            });
        });
    } else {
        left(ui);
        ui.add_space(8.0);
        right(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::{classify, LayoutMode};

    #[test]
    fn widths_at_1200_use_wide_layout() {
        assert_eq!(classify(1200.0), LayoutMode::Wide);
    }

    #[test]
    fn widths_at_760_use_compact_layout() {
        assert_eq!(classify(760.0), LayoutMode::Compact);
    }

    #[test]
    fn default_window_has_room_for_named_navigation() {
        assert_eq!(classify(960.0), LayoutMode::Wide);
    }
}

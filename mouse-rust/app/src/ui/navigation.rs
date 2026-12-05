#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Page {
    #[default]
    Home,
    Buttons,
    Dpi,
    Lighting,
    Performance,
    Macros,
    Profiles,
    Settings,
}

use crate::egui::{self, Color32, Sense, Stroke, Ui, Vec2, WidgetInfo, WidgetType};

impl Page {
    pub const ALL: [Self; 8] = [
        Self::Home,
        Self::Dpi,
        Self::Lighting,
        Self::Buttons,
        Self::Performance,
        Self::Profiles,
        Self::Macros,
        Self::Settings,
    ];

    pub fn icon(self) -> super::icons::Icon {
        use super::icons::Icon;
        match self {
            Self::Home => Icon::Dashboard,
            Self::Buttons => Icon::Buttons,
            Self::Dpi => Icon::Dpi,
            Self::Lighting => Icon::Lighting,
            Self::Performance => Icon::Performance,
            Self::Macros => Icon::Buttons,
            Self::Profiles => Icon::Profiles,
            Self::Settings => Icon::Settings,
        }
    }
}

pub fn show_sidebar(ui: &mut Ui, selected: Page, language: crate::i18n::Strings) -> Option<Page> {
    let palette = super::theme::Palette::current(ui.ctx());
    let compact = super::layout::classify(ui.ctx().screen_rect().width())
        == super::layout::LayoutMode::Compact;
    let mut target = None;
    ui.add_space(12.0);
    for page in Page::ALL {
        if matches!(page, Page::Profiles | Page::Settings) {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
        }
        let size = Vec2::new(ui.available_width(), 40.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let label = language.page_label(page);
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, page == selected, label)
        });
        let progress = ui
            .ctx()
            .animate_bool_with_time(response.id, page == selected, 0.16);
        let fill = if response.hovered() {
            palette.elevated
        } else if progress > 0.0 {
            palette.accent.gamma_multiply(0.14 + progress * 0.08)
        } else {
            Color32::TRANSPARENT
        };
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, palette.radius, fill);
        }
        if progress > 0.0 {
            let indicator = egui::Rect::from_min_size(
                egui::pos2(rect.left(), rect.top() + 8.0),
                Vec2::new(3.0, rect.height() - 16.0),
            );
            ui.painter().rect_filled(indicator, 2.0, palette.accent);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.shrink(1.0),
                palette.radius,
                Stroke::new(2.0_f32, palette.accent),
            );
        }
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(
                if compact {
                    rect.center().x - 10.0
                } else {
                    rect.left() + 12.0
                },
                rect.center().y - 10.0,
            ),
            Vec2::splat(20.0),
        );
        super::icons::paint(
            ui.painter(),
            icon_rect,
            page.icon(),
            if page == selected {
                palette.accent
            } else {
                palette.text_secondary
            },
        );
        if !compact {
            ui.painter().text(
                egui::pos2(icon_rect.right() + 12.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::TextStyle::Body.resolve(ui.style()),
                palette.text_primary,
            );
        } else {
            response.clone().on_hover_text(language.page_label(page));
        }
        if page == Page::Macros {
            response.clone().on_hover_text(language.macros_unavailable);
        }
        if response.clicked() {
            target = Some(page);
        }
    }
    target
}

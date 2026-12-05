use crate::egui;
use crate::egui::{
    Color32, Context, FontFamily, FontId, Margin, Rounding, Stroke, TextStyle, Visuals,
};
use jrmouse_core::settings::Theme;

pub fn secondary(ui: &egui::Ui, text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).color(Palette::current(ui.ctx()).text_secondary)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub elevated: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub radius: f32,
    pub gap: f32,
    pub card_padding: f32,
}

impl Palette {
    pub const fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Light => Self {
                background: Color32::from_rgb(0xf0, 0xf1, 0xf4),
                surface: Color32::from_rgb(0xff, 0xff, 0xff),
                elevated: Color32::from_rgb(0xf6, 0xf7, 0xf9),
                border: Color32::from_rgb(0xd9, 0xdc, 0xe3),
                accent: Color32::from_rgb(0xe5, 0x39, 0x45),
                text_primary: Color32::from_rgb(0x1c, 0x1f, 0x26),
                text_secondary: Color32::from_rgb(0x68, 0x6e, 0x79),
                success: Color32::from_rgb(0x1d, 0x9b, 0x66),
                danger: Color32::from_rgb(0xc8, 0x32, 0x3d),
                radius: 10.0,
                gap: 8.0,
                card_padding: 16.0,
            },
            Theme::Dark | Theme::System => Self {
                background: Color32::from_rgb(0x10, 0x11, 0x14),
                surface: Color32::from_rgb(0x19, 0x1b, 0x20),
                elevated: Color32::from_rgb(0x22, 0x25, 0x2c),
                border: Color32::from_rgb(0x30, 0x34, 0x3d),
                accent: Color32::from_rgb(0xe5, 0x39, 0x45),
                text_primary: Color32::from_rgb(0xf2, 0xf3, 0xf5),
                text_secondary: Color32::from_rgb(0xa0, 0xa5, 0xb0),
                success: Color32::from_rgb(0x40, 0xc9, 0x8b),
                danger: Color32::from_rgb(0xf0, 0x6b, 0x72),
                radius: 10.0,
                gap: 8.0,
                card_padding: 16.0,
            },
        }
    }

    pub fn current(ctx: &Context) -> Self {
        let theme = if ctx.style().visuals.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        };
        Self::for_theme(theme)
    }

    pub fn is_dark(self) -> bool {
        let luminance = u32::from(self.background.r()) * 299
            + u32::from(self.background.g()) * 587
            + u32::from(self.background.b()) * 114;
        luminance < 128_000
    }
}

pub fn install(ctx: &Context, theme: Theme) {
    let preference = match theme {
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::System => egui::ThemePreference::System,
    };
    install_variant(ctx, egui::Theme::Dark, Palette::for_theme(Theme::Dark));
    install_variant(ctx, egui::Theme::Light, Palette::for_theme(Theme::Light));
    ctx.set_theme(preference);
}

fn install_variant(ctx: &Context, variant: egui::Theme, palette: Palette) {
    let mut style = (*ctx.style_of(variant)).clone();
    let mut visuals = if palette.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = palette.is_dark();
    visuals.override_text_color = Some(palette.text_primary);
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.surface;
    visuals.faint_bg_color = palette.elevated;
    visuals.extreme_bg_color = palette.background;
    visuals.code_bg_color = palette.elevated;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.window_rounding = Rounding::same(palette.radius);

    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.text_secondary);
    visuals.widgets.noninteractive.rounding = Rounding::same(palette.radius);

    visuals.widgets.inactive.bg_fill = palette.elevated;
    visuals.widgets.inactive.weak_bg_fill = palette.elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, palette.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(palette.radius);

    visuals.widgets.hovered.bg_fill = palette.accent.gamma_multiply(0.16);
    visuals.widgets.hovered.weak_bg_fill = palette.accent.gamma_multiply(0.11);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(palette.radius);

    visuals.widgets.active.bg_fill = palette.elevated;
    visuals.widgets.active.weak_bg_fill = palette.accent.gamma_multiply(0.22);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, palette.text_primary);
    visuals.widgets.active.rounding = Rounding::same(palette.radius);

    visuals.widgets.open = visuals.widgets.hovered;
    visuals.hyperlink_color = if palette.is_dark() {
        Color32::from_rgb(255, 136, 147)
    } else {
        Color32::from_rgb(158, 29, 48)
    };
    visuals.warn_fg_color = palette.accent;
    visuals.error_fg_color = palette.danger;
    visuals.window_shadow = egui::epaint::Shadow {
        offset: egui::vec2(0.0, 6.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(70),
    };
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(palette.gap, palette.gap);
    style.spacing.button_padding = egui::vec2(16.0, 10.0);
    style.spacing.slider_width = 180.0;
    style.spacing.interact_size.y = 36.0;
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(24.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.visuals.menu_rounding = Rounding::same(palette.radius);
    style.visuals.indent_has_left_vline = false;
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.0, FontFamily::Proportional),
    );
    ctx.set_style_of(variant, style);
}

pub fn card_frame(ctx: &Context) -> egui::Frame {
    let palette = Palette::current(ctx);
    egui::Frame::none()
        .fill(palette.surface)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .rounding(Rounding::same(palette.radius))
        .inner_margin(Margin::same(palette.card_padding))
        .shadow(egui::epaint::Shadow {
            offset: egui::vec2(0.0, 3.0),
            blur: 10.0,
            spread: 0.0,
            color: Color32::from_black_alpha(if palette.is_dark() { 38 } else { 16 }),
        })
}

#[cfg(test)]
mod tests {
    use super::Palette;
    use jrmouse_core::settings::Theme;

    #[test]
    fn dark_palette_uses_jr_gaming_tokens() {
        let palette = Palette::for_theme(Theme::Dark);

        assert_eq!(
            palette.background,
            crate::egui::Color32::from_rgb(0x10, 0x11, 0x14)
        );
        assert_eq!(
            palette.surface,
            crate::egui::Color32::from_rgb(0x19, 0x1b, 0x20)
        );
        assert_eq!(
            palette.elevated,
            crate::egui::Color32::from_rgb(0x22, 0x25, 0x2c)
        );
        assert_eq!(
            palette.border,
            crate::egui::Color32::from_rgb(0x30, 0x34, 0x3d)
        );
        assert_eq!(
            palette.accent,
            crate::egui::Color32::from_rgb(0xe5, 0x39, 0x45)
        );
        assert_eq!(
            palette.text_primary,
            crate::egui::Color32::from_rgb(0xf2, 0xf3, 0xf5)
        );
        assert_eq!(
            palette.text_secondary,
            crate::egui::Color32::from_rgb(0xa0, 0xa5, 0xb0)
        );
        assert_eq!(
            palette.success,
            crate::egui::Color32::from_rgb(0x40, 0xc9, 0x8b)
        );
        assert_eq!(palette.radius, 10.0);
        assert_eq!(palette.gap, 8.0);
        assert_eq!(palette.card_padding, 16.0);
    }

    #[test]
    fn light_palette_keeps_text_and_surfaces_distinct() {
        let palette = Palette::for_theme(Theme::Light);

        assert_ne!(palette.background, palette.surface);
        assert_ne!(palette.surface, palette.elevated);
        assert_ne!(palette.text_primary, palette.text_secondary);
        assert_ne!(
            palette.background,
            crate::egui::Color32::from_rgb(0x10, 0x11, 0x14)
        );
        assert_eq!(
            palette.accent,
            crate::egui::Color32::from_rgb(0xe5, 0x39, 0x45)
        );
    }

    #[test]
    fn secondary_text_meets_aa_on_the_canvas_and_cards() {
        fn luminance(color: crate::egui::Color32) -> f32 {
            let linear = |value| {
                let srgb = f32::from(value) / 255.0;
                if srgb <= 0.04045 {
                    srgb / 12.92
                } else {
                    ((srgb + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
        }
        for theme in [Theme::Light, Theme::Dark] {
            let palette = Palette::for_theme(theme);
            let text = luminance(palette.text_secondary);
            for background in [palette.background, palette.surface, palette.elevated] {
                let base = luminance(background);
                let contrast = (text.max(base) + 0.05) / (text.min(base) + 0.05);
                assert!(contrast >= 4.5, "{theme:?}: {contrast:.2}:1");
            }
        }
    }
}

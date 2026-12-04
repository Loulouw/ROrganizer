//! The update check's two surfaces: the one-time question over the main
//! view, and the banner announcing a newer release.

use std::sync::Arc;

use eframe::egui;
use egui::{
    Color32, CornerRadius, Frame, Galley, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
    pos2, vec2,
};
use rust_i18n::t;

use crate::app::App;
use crate::theme::{self, Theme};

const CARD_WIDTH: f32 = 300.0;
const PAD_X: f32 = 18.0;
const PAD_Y: f32 = 16.0;
const TITLE_GAP: f32 = 8.0;
const BODY_GAP: f32 = 16.0;
const BUTTON_HEIGHT: f32 = 30.0;
const BUTTON_GAP: f32 = 8.0;

const BANNER_BUTTON_HEIGHT: f32 = 24.0;
const BANNER_GAP_BELOW: f32 = 10.0;
/// Reserved by `App::apply_dynamic_height`: the frame's 16 inner margin
/// and 2 stroke, the button row, the item spacing after the frame, the gap
/// below.
pub fn banner_height(ctx: &egui::Context) -> f32 {
    18.0 + BANNER_BUTTON_HEIGHT + ctx.global_style().spacing.item_spacing.y + BANNER_GAP_BELOW
}

/// Title and body, wrapped to the card. Laid out rather than left to egui
/// so that the card, and the window under it, take exactly their height
/// in every language.
fn prompt_text(ctx: &egui::Context, theme: Theme) -> (Arc<Galley>, Arc<Galley>) {
    let wrap = CARD_WIDTH - 2.0 * PAD_X;
    ctx.fonts_mut(|f| {
        (
            f.layout(
                t!("update.prompt_title").to_string(),
                egui::FontId::proportional(14.0),
                theme::text_primary(theme),
                wrap,
            ),
            f.layout(
                t!("update.prompt_body").to_string(),
                egui::FontId::proportional(11.5),
                theme::text_secondary(theme),
                wrap,
            ),
        )
    })
}

fn card_height(title: &Galley, body: &Galley) -> f32 {
    PAD_Y + title.size().y + TITLE_GAP + body.size().y + BODY_GAP + BUTTON_HEIGHT + PAD_Y
}

/// Height of the question's card, for `App::apply_dynamic_height`.
pub fn prompt_card_height(ctx: &egui::Context) -> f32 {
    let (title, body) = prompt_text(ctx, Theme::Dark);
    card_height(&title, &body)
}

/// The question, while the config holds no answer. "No" is the default:
/// it is the highlighted button, and Escape answers it.
pub fn draw_prompt(ctx: &egui::Context, app: &mut App) {
    if !app.update_prompt_open() {
        return;
    }
    let theme = app.theme();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.answer_update_prompt(ctx, false);
        return;
    }

    let (title, body) = prompt_text(ctx, theme);
    let screen_rect = ctx.content_rect();
    let card = Rect::from_center_size(
        screen_rect.center(),
        vec2(CARD_WIDTH, card_height(&title, &body)),
    );
    let (backdrop, card_bg, card_border) = match theme {
        Theme::Dark => (
            Color32::from_rgba_unmultiplied(0x10, 0x10, 0x0E, 0xCC),
            theme::BG_ROW_DARK,
            theme::BORDER_STRONG_DARK,
        ),
        Theme::Light => (
            Color32::from_rgba_unmultiplied(0xD8, 0xD5, 0xCD, 0xCC),
            theme::BG_ROW_LIGHT,
            theme::BORDER_STRONG_LIGHT,
        ),
    };

    let mut answer = None;
    egui::Area::new(egui::Id::unique("update_prompt"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen_rect.left_top())
        .show(ctx, |ui| {
            // Swallows every click around the card: only a button answers.
            ui.interact(screen_rect, egui::Id::unique("update_prompt_backdrop"), Sense::click());
            let painter = ui.painter();
            painter.rect_filled(screen_rect, CornerRadius::ZERO, backdrop);
            painter.rect(
                card,
                CornerRadius::same(10),
                card_bg,
                Stroke::new(1.0, card_border),
                StrokeKind::Inside,
            );
            let x = card.left() + PAD_X;
            let mut y = card.top() + PAD_Y;
            let (title_h, body_h) = (title.size().y, body.size().y);
            painter.galley(pos2(x, y), title, theme::text_primary(theme));
            y += title_h + TITLE_GAP;
            painter.galley(pos2(x, y), body, theme::text_secondary(theme));
            y += body_h + BODY_GAP;

            let width = (CARD_WIDTH - 2.0 * PAD_X - BUTTON_GAP) / 2.0;
            let no = Rect::from_min_size(pos2(x, y), vec2(width, BUTTON_HEIGHT));
            let yes = no.translate(vec2(width + BUTTON_GAP, 0.0));
            if prompt_button(ui, theme, no, "update_no", &t!("update.prompt_no"), true).clicked() {
                answer = Some(false);
            }
            if prompt_button(ui, theme, yes, "update_yes", &t!("update.prompt_yes"), false)
                .clicked()
            {
                answer = Some(true);
            }
        });

    if let Some(check) = answer {
        app.answer_update_prompt(ctx, check);
    }
}

fn prompt_button(
    ui: &mut egui::Ui,
    theme: Theme,
    rect: Rect,
    id: &str,
    label: &str,
    primary: bool,
) -> egui::Response {
    let response = ui.interact(rect, egui::Id::unique(id), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let (bg, txt, border) = if primary {
        let (bg, txt) = theme::button_primary(theme);
        let bg = if hovered {
            match theme {
                Theme::Dark => Color32::from_rgb(0xF0, 0xEE, 0xE7),
                Theme::Light => Color32::from_rgb(0x3A, 0x3A, 0x37),
            }
        } else {
            bg
        };
        (bg, txt, Color32::TRANSPARENT)
    } else {
        secondary_palette(theme, hovered)
    };
    let painter = ui.painter();
    painter.rect(rect, 6.0, bg, Stroke::new(1.0, border), StrokeKind::Inside);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.0),
        txt,
    );
    response
}

/// `(bg, text, border)` of a button that doesn't stand out.
fn secondary_palette(theme: Theme, hovered: bool) -> (Color32, Color32, Color32) {
    match theme {
        Theme::Dark => (
            if hovered {
                Color32::from_rgb(0x36, 0x36, 0x32)
            } else {
                Color32::from_rgb(0x2C, 0x2C, 0x2A)
            },
            theme::TEXT_PRIMARY_DARK,
            theme::BORDER_STRONG_DARK,
        ),
        Theme::Light => (
            if hovered {
                Color32::from_rgb(0xE0, 0xDD, 0xD5)
            } else {
                Color32::from_rgb(0xEA, 0xE8, 0xE1)
            },
            theme::TEXT_PRIMARY_LIGHT,
            theme::BORDER_STRONG_LIGHT,
        ),
    }
}

/// One row while a newer release is known: its version, a button opening
/// its page in the browser, and a cross hiding the row until next launch.
pub fn draw_banner(ui: &mut egui::Ui, app: &mut App) {
    let Some(version) = app.update_available() else {
        return;
    };
    let theme = app.theme();
    let accent = match theme {
        Theme::Dark => theme::ACTIVE_DARK,
        Theme::Light => theme::ACTIVE_LIGHT,
    };
    let bg = match theme {
        Theme::Dark => theme::BG_ROW_DARK,
        Theme::Light => theme::BG_ROW_LIGHT,
    };
    let mut open = false;
    let mut dismiss = false;
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(1.0, accent))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            // The frame already took its margins out of the width: the row
            // fills what is left, as wide as the account rows.
            let row = vec2(ui.available_width(), BANNER_BUTTON_HEIGHT);
            ui.allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(t!("update.available", version = version.to_string()))
                        .size(11.5)
                        .color(theme::text_primary(theme)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    dismiss = dismiss_button(ui, theme)
                        .on_hover_text(t!("update.dismiss"))
                        .clicked();
                    open = download_button(ui, theme).clicked();
                });
            });
        });
    ui.add_space(BANNER_GAP_BELOW);
    if open {
        let _ = webbrowser::open(&version.release_page());
    }
    if dismiss {
        app.dismiss_update();
    }
}

fn download_button(ui: &mut egui::Ui, theme: Theme) -> egui::Response {
    let (bg, txt) = theme::button_primary(theme);
    let label = ui.painter().layout_no_wrap(
        t!("update.download").to_string(),
        egui::FontId::proportional(11.5),
        txt,
    );
    let size = Vec2::new(label.size().x + 20.0, BANNER_BUTTON_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let bg = if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        match theme {
            Theme::Dark => Color32::from_rgb(0xF0, 0xEE, 0xE7),
            Theme::Light => Color32::from_rgb(0x3A, 0x3A, 0x37),
        }
    } else {
        bg
    };
    ui.painter().rect_filled(rect, 6.0, bg);
    ui.painter()
        .galley(rect.center() - label.size() / 2.0, label, txt);
    response
}

fn dismiss_button(ui: &mut egui::Ui, theme: Theme) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(18.0, BANNER_BUTTON_HEIGHT), Sense::click());
    let color = if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        theme::text_primary(theme)
    } else {
        theme::text_tertiary(theme)
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "\u{00D7}",
        egui::FontId::proportional(15.0),
        color,
    );
    response
}

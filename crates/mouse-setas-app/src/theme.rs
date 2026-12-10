use eframe::egui::{self, Color32, Margin, Rounding, Sense, Stroke, Vec2};

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub id: &'static str,
    pub name: &'static str,
    pub is_light: bool,
    pub bg_window: Color32,
    pub bg_card: Color32,
    pub bg_recessed: Color32,
    pub bg_control: Color32,
    pub bg_control_hover: Color32,
    pub border_subtle: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_tint: Color32,
    pub accent_muted: Color32,
    pub on_accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
}

pub const ALL_THEMES: &[ThemePalette] = &[
    // 1. Emerald Dark (Default)
    ThemePalette {
        id: "emerald_dark",
        name: "Emerald Dark",
        is_light: false,
        bg_window: Color32::from_rgb(13, 17, 23),
        bg_card: Color32::from_rgb(22, 27, 34),
        bg_recessed: Color32::from_rgb(11, 14, 20),
        bg_control: Color32::from_rgb(33, 38, 45),
        bg_control_hover: Color32::from_rgb(48, 54, 61),
        border_subtle: Color32::from_rgb(40, 46, 56),
        accent: Color32::from_rgb(0, 230, 118),
        accent_hover: Color32::from_rgb(38, 245, 143),
        accent_tint: Color32::from_rgb(16, 46, 34),
        accent_muted: Color32::from_rgb(107, 115, 128),
        on_accent: Color32::from_rgb(9, 14, 12),
        text_primary: Color32::from_rgb(240, 246, 252),
        text_secondary: Color32::from_rgb(139, 148, 158),
        text_muted: Color32::from_rgb(110, 118, 129),
    },
    // 2. Cyberpunk
    ThemePalette {
        id: "cyberpunk",
        name: "Cyberpunk",
        is_light: false,
        bg_window: Color32::from_rgb(11, 10, 26),
        bg_card: Color32::from_rgb(20, 17, 42),
        bg_recessed: Color32::from_rgb(8, 7, 19),
        bg_control: Color32::from_rgb(34, 29, 64),
        bg_control_hover: Color32::from_rgb(49, 41, 88),
        border_subtle: Color32::from_rgb(56, 44, 96),
        accent: Color32::from_rgb(255, 46, 151),
        accent_hover: Color32::from_rgb(255, 92, 174),
        accent_tint: Color32::from_rgb(66, 17, 48),
        accent_muted: Color32::from_rgb(122, 108, 160),
        on_accent: Color32::from_rgb(255, 255, 255),
        text_primary: Color32::from_rgb(246, 242, 255),
        text_secondary: Color32::from_rgb(174, 162, 209),
        text_muted: Color32::from_rgb(124, 112, 160),
    },
    // 3. Dracula
    ThemePalette {
        id: "dracula",
        name: "Dracula",
        is_light: false,
        bg_window: Color32::from_rgb(30, 31, 41),
        bg_card: Color32::from_rgb(40, 42, 54),
        bg_recessed: Color32::from_rgb(24, 25, 34),
        bg_control: Color32::from_rgb(56, 59, 76),
        bg_control_hover: Color32::from_rgb(68, 71, 90),
        border_subtle: Color32::from_rgb(68, 71, 90),
        accent: Color32::from_rgb(189, 147, 249),
        accent_hover: Color32::from_rgb(207, 176, 252),
        accent_tint: Color32::from_rgb(55, 44, 79),
        accent_muted: Color32::from_rgb(98, 114, 164),
        on_accent: Color32::from_rgb(24, 22, 34),
        text_primary: Color32::from_rgb(248, 248, 242),
        text_secondary: Color32::from_rgb(185, 192, 218),
        text_muted: Color32::from_rgb(124, 134, 174),
    },
    // 4. Nord
    ThemePalette {
        id: "nord",
        name: "Nord Frost",
        is_light: false,
        bg_window: Color32::from_rgb(36, 41, 51),
        bg_card: Color32::from_rgb(46, 52, 64),
        bg_recessed: Color32::from_rgb(30, 35, 44),
        bg_control: Color32::from_rgb(59, 66, 82),
        bg_control_hover: Color32::from_rgb(67, 76, 94),
        border_subtle: Color32::from_rgb(76, 86, 106),
        accent: Color32::from_rgb(136, 192, 208),
        accent_hover: Color32::from_rgb(159, 211, 224),
        accent_tint: Color32::from_rgb(42, 63, 74),
        accent_muted: Color32::from_rgb(120, 134, 156),
        on_accent: Color32::from_rgb(24, 30, 38),
        text_primary: Color32::from_rgb(236, 239, 244),
        text_secondary: Color32::from_rgb(198, 206, 220),
        text_muted: Color32::from_rgb(138, 150, 170),
    },
    // 5. Catppuccin Mocha
    ThemePalette {
        id: "catppuccin",
        name: "Catppuccin Mocha",
        is_light: false,
        bg_window: Color32::from_rgb(24, 24, 37),
        bg_card: Color32::from_rgb(30, 30, 46),
        bg_recessed: Color32::from_rgb(17, 17, 27),
        bg_control: Color32::from_rgb(49, 50, 68),
        bg_control_hover: Color32::from_rgb(69, 71, 90),
        border_subtle: Color32::from_rgb(69, 71, 90),
        accent: Color32::from_rgb(203, 166, 247),
        accent_hover: Color32::from_rgb(220, 194, 252),
        accent_tint: Color32::from_rgb(58, 45, 79),
        accent_muted: Color32::from_rgb(127, 132, 156),
        on_accent: Color32::from_rgb(20, 18, 30),
        text_primary: Color32::from_rgb(205, 214, 244),
        text_secondary: Color32::from_rgb(166, 173, 200),
        text_muted: Color32::from_rgb(127, 132, 156),
    },
    // 6. Tokyo Night
    ThemePalette {
        id: "tokyo_night",
        name: "Tokyo Night",
        is_light: false,
        bg_window: Color32::from_rgb(22, 22, 30),
        bg_card: Color32::from_rgb(26, 27, 38),
        bg_recessed: Color32::from_rgb(15, 15, 22),
        bg_control: Color32::from_rgb(41, 46, 66),
        bg_control_hover: Color32::from_rgb(54, 61, 88),
        border_subtle: Color32::from_rgb(54, 61, 88),
        accent: Color32::from_rgb(122, 162, 247),
        accent_hover: Color32::from_rgb(154, 185, 252),
        accent_tint: Color32::from_rgb(33, 47, 79),
        accent_muted: Color32::from_rgb(86, 95, 137),
        on_accent: Color32::from_rgb(16, 20, 32),
        text_primary: Color32::from_rgb(192, 202, 245),
        text_secondary: Color32::from_rgb(154, 165, 206),
        text_muted: Color32::from_rgb(104, 114, 158),
    },
    // 7. Gruvbox Dark
    ThemePalette {
        id: "gruvbox",
        name: "Gruvbox Amber",
        is_light: false,
        bg_window: Color32::from_rgb(29, 32, 33),
        bg_card: Color32::from_rgb(40, 40, 40),
        bg_recessed: Color32::from_rgb(23, 25, 26),
        bg_control: Color32::from_rgb(60, 56, 54),
        bg_control_hover: Color32::from_rgb(80, 73, 69),
        border_subtle: Color32::from_rgb(80, 73, 69),
        accent: Color32::from_rgb(250, 189, 47),
        accent_hover: Color32::from_rgb(255, 209, 92),
        accent_tint: Color32::from_rgb(74, 58, 22),
        accent_muted: Color32::from_rgb(146, 131, 116),
        on_accent: Color32::from_rgb(29, 26, 20),
        text_primary: Color32::from_rgb(235, 219, 178),
        text_secondary: Color32::from_rgb(189, 174, 147),
        text_muted: Color32::from_rgb(146, 131, 116),
    },
    // 8. Sunset Orange
    ThemePalette {
        id: "sunset",
        name: "Sunset Orange",
        is_light: false,
        bg_window: Color32::from_rgb(20, 16, 18),
        bg_card: Color32::from_rgb(31, 25, 28),
        bg_recessed: Color32::from_rgb(15, 12, 14),
        bg_control: Color32::from_rgb(48, 38, 42),
        bg_control_hover: Color32::from_rgb(66, 52, 57),
        border_subtle: Color32::from_rgb(66, 52, 57),
        accent: Color32::from_rgb(255, 122, 61),
        accent_hover: Color32::from_rgb(255, 150, 102),
        accent_tint: Color32::from_rgb(77, 36, 20),
        accent_muted: Color32::from_rgb(144, 120, 124),
        on_accent: Color32::from_rgb(24, 14, 10),
        text_primary: Color32::from_rgb(252, 240, 235),
        text_secondary: Color32::from_rgb(196, 172, 168),
        text_muted: Color32::from_rgb(146, 124, 122),
    },
    // 9. Crimson Red
    ThemePalette {
        id: "crimson",
        name: "Crimson Red",
        is_light: false,
        bg_window: Color32::from_rgb(17, 14, 16),
        bg_card: Color32::from_rgb(27, 22, 25),
        bg_recessed: Color32::from_rgb(12, 10, 12),
        bg_control: Color32::from_rgb(44, 34, 39),
        bg_control_hover: Color32::from_rgb(60, 46, 52),
        border_subtle: Color32::from_rgb(62, 46, 53),
        accent: Color32::from_rgb(255, 71, 87),
        accent_hover: Color32::from_rgb(255, 107, 120),
        accent_tint: Color32::from_rgb(76, 20, 28),
        accent_muted: Color32::from_rgb(140, 114, 120),
        on_accent: Color32::from_rgb(255, 255, 255),
        text_primary: Color32::from_rgb(250, 242, 244),
        text_secondary: Color32::from_rgb(192, 168, 174),
        text_muted: Color32::from_rgb(140, 118, 124),
    },
    // 10. Clean Light
    ThemePalette {
        id: "clean_light",
        name: "Clean Light",
        is_light: true,
        bg_window: Color32::from_rgb(242, 245, 249),
        bg_card: Color32::from_rgb(255, 255, 255),
        bg_recessed: Color32::from_rgb(235, 239, 245),
        bg_control: Color32::from_rgb(238, 242, 247),
        bg_control_hover: Color32::from_rgb(225, 231, 239),
        border_subtle: Color32::from_rgb(212, 220, 230),
        accent: Color32::from_rgb(0, 168, 84),
        accent_hover: Color32::from_rgb(0, 191, 96),
        accent_tint: Color32::from_rgb(224, 247, 235),
        accent_muted: Color32::from_rgb(148, 163, 184),
        on_accent: Color32::from_rgb(255, 255, 255),
        text_primary: Color32::from_rgb(15, 23, 42),
        text_secondary: Color32::from_rgb(71, 85, 105),
        text_muted: Color32::from_rgb(100, 116, 139),
    },
];

impl ThemePalette {
    pub fn by_id(id: &str) -> &'static ThemePalette {
        ALL_THEMES
            .iter()
            .find(|t| t.id == id)
            .unwrap_or(&ALL_THEMES[0])
    }
}

pub fn apply_theme(ctx: &egui::Context, p: &ThemePalette) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 7.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.slider_width = 140.0;
    style.spacing.interact_size.y = 26.0;

    let mut v = if p.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.window_fill = p.bg_window;
    v.panel_fill = p.bg_window;
    v.extreme_bg_color = p.bg_recessed;
    v.faint_bg_color = p.bg_card;
    v.override_text_color = Some(p.text_primary);
    v.selection.bg_fill = p.accent_tint;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.hyperlink_color = p.accent;

    v.widgets.noninteractive.bg_fill = p.bg_card;
    v.widgets.noninteractive.weak_bg_fill = p.bg_card;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.noninteractive.rounding = Rounding::same(8.0);

    v.widgets.inactive.bg_fill = p.bg_control;
    v.widgets.inactive.weak_bg_fill = p.bg_control;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.inactive.rounding = Rounding::same(6.0);

    v.widgets.hovered.bg_fill = p.bg_control_hover;
    v.widgets.hovered.weak_bg_fill = p.bg_control_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_muted);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.hovered.rounding = Rounding::same(6.0);

    v.widgets.active.bg_fill = p.accent_tint;
    v.widgets.active.weak_bg_fill = p.accent_tint;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    v.widgets.active.rounding = Rounding::same(6.0);

    v.popup_shadow = egui::epaint::Shadow {
        offset: Vec2::new(0.0, 4.0),
        blur: 14.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.is_light { 35 } else { 110 }),
    };

    style.visuals = v;
    ctx.set_style(style);
}

fn accent_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn card_frame(p: &ThemePalette, highlighted: bool) -> egui::Frame {
    let border = if highlighted {
        Stroke::new(1.0_f32, accent_alpha(p.accent, 115))
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };
    egui::Frame::none()
        .fill(p.bg_card)
        .stroke(border)
        .rounding(Rounding::same(10.0))
        .inner_margin(Margin::same(14.0))
}

pub fn pill_badge(ui: &mut egui::Ui, p: &ThemePalette, text: &str, active: bool) {
    let (bg, fg, border) = if active {
        (
            p.accent_tint,
            p.accent,
            Stroke::new(1.0_f32, accent_alpha(p.accent, 130)),
        )
    } else {
        (p.bg_control, p.text_secondary, Stroke::new(1.0_f32, p.border_subtle))
    };

    egui::Frame::none()
        .fill(bg)
        .stroke(border)
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).strong().color(fg));
        });
}

pub fn segmented_option(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    selected: bool,
    label: &str,
    width: f32,
) -> egui::Response {
    let (bg, fg, border) = if selected {
        (
            p.accent_tint,
            p.accent,
            Stroke::new(1.0_f32, accent_alpha(p.accent, 165)),
        )
    } else {
        (p.bg_recessed, p.text_secondary, Stroke::new(1.0_f32, p.border_subtle))
    };

    let btn = egui::Button::new(egui::RichText::new(label).size(12.5).strong().color(fg))
        .fill(bg)
        .stroke(border)
        .rounding(Rounding::same(6.0))
        .min_size(Vec2::new(width, 28.0));
    let mut resp = ui.add(btn);
    if resp.hovered() {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn primary_button(ui: &mut egui::Ui, p: &ThemePalette, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(13.0)
            .strong()
            .color(p.on_accent),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE)
    .rounding(Rounding::same(7.0))
    .min_size(Vec2::new(140.0, 32.0));
    let mut resp = ui.add(btn);
    if resp.hovered() {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn secondary_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    label: &str,
    width: f32,
) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(label)
            .size(12.5)
            .color(p.text_primary),
    )
    .fill(p.bg_control)
    .stroke(Stroke::new(1.0_f32, p.border_subtle))
    .rounding(Rounding::same(7.0))
    .min_size(Vec2::new(width, 32.0));
    let mut resp = ui.add(btn);
    if resp.hovered() {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn keycap_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    text: &str,
    capturing: bool,
    disabled_bind: bool,
    width: f32,
) -> egui::Response {
    let (bg, fg, stroke) = if capturing {
        (p.accent_tint, p.accent, Stroke::new(1.5_f32, p.accent))
    } else if disabled_bind {
        (p.bg_recessed, p.text_muted, Stroke::new(1.0_f32, p.border_subtle))
    } else {
        (p.bg_control, p.text_primary, Stroke::new(1.0_f32, p.border_subtle))
    };

    let rich = if capturing {
        egui::RichText::new(text).size(11.5).strong().color(fg)
    } else if disabled_bind {
        egui::RichText::new(text).size(11.5).italics().color(fg)
    } else {
        egui::RichText::new(text).size(12.0).monospace().strong().color(fg)
    };

    let btn = egui::Button::new(rich)
        .fill(bg)
        .stroke(stroke)
        .rounding(Rounding::same(6.0))
        .min_size(Vec2::new(width, 26.0));
    let mut resp = ui.add(btn);
    if resp.hovered() {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn toggle_switch(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    on: &mut bool,
    label: &str,
) -> egui::Response {
    ui.horizontal(|ui| {
        let desired_size = Vec2::new(36.0, 20.0);
        let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        if response.hovered() {
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }

        let how_on = ui.ctx().animate_bool(response.id, *on);
        let radius = rect.height() * 0.5;
        let bg = if *on {
            if response.hovered() {
                p.accent_hover
            } else {
                p.accent
            }
        } else {
            p.bg_control_hover
        };

        ui.painter().rect(
            rect,
            Rounding::same(radius),
            bg,
            Stroke::new(1.0_f32, if *on { p.accent } else { p.border_subtle }),
        );

        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = egui::pos2(circle_x, rect.center().y);
        let knob_color = if *on { p.on_accent } else { p.text_primary };
        ui.painter().circle_filled(center, radius - 3.0, knob_color);

        ui.add_space(4.0);
        if ui
            .add(
                egui::Label::new(egui::RichText::new(label).size(12.5).color(p.text_primary))
                    .sense(Sense::click()),
            )
            .clicked()
        {
            *on = !*on;
            response.mark_changed();
        }
        response
    })
    .inner
}

/// Renders a "Temas" button with a colored swatch that opens a 10-theme picker popup.
pub fn theme_picker_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    current_theme_id: &mut String,
) -> bool {
    let mut changed = false;
    let popup_id = ui.make_persistent_id("theme_picker_popup");

    let btn_resp = ui
        .add(
            egui::Button::new(
                egui::RichText::new("Temas")
                    .size(12.5)
                    .strong()
                    .color(p.text_primary),
            )
            .fill(p.bg_control)
            .stroke(Stroke::new(1.0_f32, p.border_subtle))
            .rounding(Rounding::same(6.0))
            .min_size(Vec2::new(82.0, 28.0)),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    // Draw small accent color dot inside left edge of button
    let dot_center = egui::pos2(btn_resp.rect.left() + 12.0, btn_resp.rect.center().y);
    ui.painter().circle_filled(dot_center, 4.5, p.accent);

    if btn_resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }

    egui::popup_below_widget(
        ui,
        popup_id,
        &btn_resp,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(195.0);
            ui.label(
                egui::RichText::new("ESCOLHER TEMA (10)")
                    .size(10.5)
                    .strong()
                    .color(p.text_muted),
            );
            ui.add_space(4.0);

            for t in ALL_THEMES {
                let selected = current_theme_id == t.id;
                let row_bg = if selected { p.accent_tint } else { Color32::TRANSPARENT };
                let row_stroke = if selected {
                    Stroke::new(1.0_f32, accent_alpha(p.accent, 140))
                } else {
                    Stroke::NONE
                };

                let (rect, mut resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                if resp.hovered() {
                    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                }

                let fill = if resp.hovered() && !selected {
                    p.bg_control_hover
                } else {
                    row_bg
                };
                ui.painter().rect(rect, Rounding::same(6.0), fill, row_stroke);

                // Dual swatch: card bg + accent dot
                let sw_bg = egui::pos2(rect.left() + 14.0, rect.center().y);
                let sw_acc = egui::pos2(rect.left() + 26.0, rect.center().y);
                ui.painter().circle(
                    sw_bg,
                    5.5,
                    t.bg_card,
                    Stroke::new(1.0_f32, t.border_subtle),
                );
                ui.painter().circle_filled(sw_acc, 5.5, t.accent);

                ui.painter().text(
                    egui::pos2(rect.left() + 40.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    t.name,
                    egui::FontId::proportional(12.5),
                    if selected { p.accent } else { p.text_primary },
                );

                if resp.clicked() {
                    *current_theme_id = t.id.to_string();
                    changed = true;
                }
            }
        },
    );

    changed
}

fn draw_cursor_arrow_icon(
    painter: &egui::Painter,
    origin: egui::Pos2,
    scale: f32,
    fill: Color32,
    stroke: Color32,
) {
    // Classic Windows pointer silhouette (7 vertices)
    let pts = [
        (0.0, 0.0),
        (0.0, 14.5),
        (3.6, 11.1),
        (6.0, 15.8),
        (8.0, 14.9),
        (5.6, 10.2),
        (10.2, 10.0),
    ]
    .map(|(x, y)| egui::pos2(origin.x + x * scale, origin.y + y * scale));

    // Single seamless mesh (no internal anti-aliasing seams between triangles)
    let mut mesh = egui::Mesh::default();
    for pos in pts {
        mesh.colored_vertex(pos, fill);
    }
    mesh.indices.extend_from_slice(&[
        0, 1, 2, //
        0, 2, 5, //
        0, 5, 6, //
        2, 3, 4, //
        2, 4, 5, //
    ]);
    painter.add(egui::Shape::mesh(mesh));

    // Clean outline segments without sharp miter spike at the tip
    let outline = Stroke::new(1.1_f32, stroke);
    for i in 0..pts.len() {
        painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], outline);
    }
}

pub enum CursorPickerEvent {
    Changed,
    Error(String),
}

/// Renders a Windows-pointer icon button that opens a popup with built-in cursors + PNG import.
pub fn cursor_picker_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    cursor_spec: &mut Option<String>,
    cursor_size: &mut u32,
    only_in_mouse_mode: &mut bool,
) -> Option<CursorPickerEvent> {
    use mouse_setas_core::{load_cursor_png, BUILTIN_CURSORS};

    let mut event: Option<CursorPickerEvent> = None;
    let popup_id = ui.make_persistent_id("cursor_picker_popup");
    let has_custom = cursor_spec.is_some();

    let (rect, mut btn_resp) = ui.allocate_exact_size(Vec2::new(34.0, 28.0), Sense::click());
    if btn_resp.hovered() {
        btn_resp = btn_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    btn_resp = btn_resp.on_hover_text("Personalizar cursor");

    let bg = if has_custom {
        p.accent_tint
    } else if btn_resp.hovered() {
        p.bg_control_hover
    } else {
        p.bg_control
    };
    let border = if has_custom {
        Stroke::new(1.0_f32, accent_alpha(p.accent, 155))
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };
    ui.painter().rect(rect, Rounding::same(6.0), bg, border);

    // Draw standard Windows pointer icon centered inside the button
    let icon_origin = egui::pos2(rect.center().x - 5.0, rect.center().y - 7.5);
    let (arrow_fill, arrow_stroke) = if p.is_light {
        (Color32::WHITE, Color32::from_rgb(20, 24, 32))
    } else {
        (Color32::from_rgb(245, 248, 252), Color32::from_rgb(15, 18, 24))
    };
    draw_cursor_arrow_icon(ui.painter(), icon_origin, 0.95, arrow_fill, arrow_stroke);

    if has_custom {
        ui.painter().circle_filled(
            egui::pos2(rect.right() - 6.0, rect.top() + 6.0),
            3.0,
            p.accent,
        );
    }

    if btn_resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }

    egui::popup_below_widget(
        ui,
        popup_id,
        &btn_resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(235.0);
            ui.label(
                egui::RichText::new("ESCOLHER CURSOR")
                    .size(10.5)
                    .strong()
                    .color(p.text_muted),
            );
            ui.add_space(4.0);

            // Option 0: Windows Default
            {
                let selected = cursor_spec.is_none();
                let (r, mut resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                if resp.hovered() {
                    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
                let fill = if selected {
                    p.accent_tint
                } else if resp.hovered() {
                    p.bg_control_hover
                } else {
                    Color32::TRANSPARENT
                };
                let stroke = if selected {
                    Stroke::new(1.0_f32, accent_alpha(p.accent, 140))
                } else {
                    Stroke::NONE
                };
                ui.painter().rect(r, Rounding::same(6.0), fill, stroke);
                draw_cursor_arrow_icon(
                    ui.painter(),
                    egui::pos2(r.left() + 10.0, r.center().y - 6.5),
                    0.82,
                    Color32::WHITE,
                    Color32::from_rgb(20, 24, 30),
                );
                ui.painter().text(
                    egui::pos2(r.left() + 30.0, r.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Padrão do Windows",
                    egui::FontId::proportional(12.5),
                    if selected { p.accent } else { p.text_primary },
                );
                if resp.clicked() {
                    *cursor_spec = None;
                    event = Some(CursorPickerEvent::Changed);
                }
            }

            // Built-in cursors
            for c in BUILTIN_CURSORS {
                let selected = cursor_spec.as_deref() == Some(c.id);
                let (r, mut resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::click());
                if resp.hovered() {
                    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
                let fill = if selected {
                    p.accent_tint
                } else if resp.hovered() {
                    p.bg_control_hover
                } else {
                    Color32::TRANSPARENT
                };
                let stroke = if selected {
                    Stroke::new(1.0_f32, accent_alpha(p.accent, 140))
                } else {
                    Stroke::NONE
                };
                ui.painter().rect(r, Rounding::same(6.0), fill, stroke);

                let c_fill = Color32::from_rgb(c.preview_fill[0], c.preview_fill[1], c.preview_fill[2]);
                let c_stroke = Color32::from_rgb(c.preview_stroke[0], c.preview_stroke[1], c.preview_stroke[2]);
                if c.id == "builtin:crosshair" {
                    let ctr = egui::pos2(r.left() + 15.0, r.center().y);
                    ui.painter().line_segment(
                        [egui::pos2(ctr.x - 5.5, ctr.y), egui::pos2(ctr.x + 5.5, ctr.y)],
                        Stroke::new(1.6_f32, c_fill),
                    );
                    ui.painter().line_segment(
                        [egui::pos2(ctr.x, ctr.y - 5.5), egui::pos2(ctr.x, ctr.y + 5.5)],
                        Stroke::new(1.6_f32, c_fill),
                    );
                } else if c.id == "builtin:ring" {
                    let ctr = egui::pos2(r.left() + 15.0, r.center().y);
                    ui.painter().circle_stroke(ctr, 5.2, Stroke::new(1.7_f32, c_fill));
                    ui.painter().circle_filled(ctr, 1.5, c_fill);
                } else if c.id == "builtin:dot" {
                    let ctr = egui::pos2(r.left() + 15.0, r.center().y);
                    ui.painter().circle(ctr, 4.5, c_fill, Stroke::new(1.2_f32, c_stroke));
                } else {
                    draw_cursor_arrow_icon(
                        ui.painter(),
                        egui::pos2(r.left() + 10.0, r.center().y - 6.5),
                        0.82,
                        c_fill,
                        c_stroke,
                    );
                }

                ui.painter().text(
                    egui::pos2(r.left() + 30.0, r.center().y),
                    egui::Align2::LEFT_CENTER,
                    c.name,
                    egui::FontId::proportional(12.5),
                    if selected { p.accent } else { p.text_primary },
                );

                if resp.clicked() {
                    *cursor_spec = Some(c.id.to_string());
                    event = Some(CursorPickerEvent::Changed);
                }
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Custom PNG import
            let is_custom_png = cursor_spec
                .as_deref()
                .map_or(false, |s| !s.starts_with("builtin:"));
            if is_custom_png {
                if let Some(ref path) = cursor_spec {
                    let fname = std::path::Path::new(path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(path);
                    ui.label(
                        egui::RichText::new(format!("PNG atual: {fname}"))
                            .size(11.0)
                            .color(p.accent),
                    );
                    ui.add_space(3.0);
                }
            }

            if secondary_button(ui, p, "Importar PNG...", ui.available_width()).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Escolher PNG do cursor")
                    .add_filter("Imagem PNG", &["png"])
                    .pick_file()
                {
                    let stored_path = mouse_setas_core::copy_cursor_png_to_appdata(&path)
                        .unwrap_or_else(|_| path.to_string_lossy().to_string());
                    match load_cursor_png(&stored_path, *cursor_size) {
                        Ok(_) => {
                            *cursor_spec = Some(stored_path);
                            event = Some(CursorPickerEvent::Changed);
                        }
                        Err(e) => {
                            event = Some(CursorPickerEvent::Error(e));
                        }
                    }
                }
            }

            if cursor_spec.is_some() {
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Tamanho")
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                    if ui
                        .add(egui::Slider::new(cursor_size, 16..=96).suffix(" px"))
                        .changed()
                    {
                        event = Some(CursorPickerEvent::Changed);
                    }
                });
                ui.add_space(3.0);
                if toggle_switch(ui, p, only_in_mouse_mode, "Apenas no Modo Mouse").changed() {
                    event = Some(CursorPickerEvent::Changed);
                }
            }
        },
    );

    event
}

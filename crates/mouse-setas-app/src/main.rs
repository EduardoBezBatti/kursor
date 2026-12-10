#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod badge;
mod startup;
mod theme;
mod tray;

use badge::BadgeHandle;
use eframe::egui::{self, Margin, RichText, Rounding, Stroke};
use egui_plot::{Line, Plot, PlotPoints};
use mouse_setas_core::{
    config_dir, eval_curve, export_config_to, import_config_from, load_config, poll_any_key_down,
    save_config, AppConfig, CurveType, EngineHandle, EngineStatus, SpeedMode,
};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Duration;
use theme::ThemePalette;
use tray::AppTray;
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, TrayIconEvent};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
};

const WINDOW_TITLE: &str = "Kursor — Configurações";
const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/kursor.png");

fn show_settings_window_native() {
    let title: Vec<u16> = WINDOW_TITLE
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, PCWSTR(title.as_ptr())) {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

struct SingleInstanceGuard(HANDLE);

impl SingleInstanceGuard {
    fn acquire() -> Option<Self> {
        let name: Vec<u16> = "Local\\KursorSingleInstanceMutex\0"
            .encode_utf16()
            .collect();
        unsafe {
            let handle = CreateMutexW(None, true, PCWSTR(name.as_ptr())).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
                return None;
            }
            Some(Self(handle))
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

enum TrayAction {
    OpenSettings,
    Reload,
}

fn main() -> eframe::Result<()> {
    let Some(_instance_guard) = SingleInstanceGuard::acquire() else {
        return Ok(());
    };

    let config = load_config();
    let engine = Arc::new(EngineHandle::start(config.clone()));
    let badge = BadgeHandle::start(engine.clone());
    let tray = AppTray::new().expect("Failed to create tray icon");

    let id_settings = tray.id_settings.clone();
    let id_reload = tray.id_reload.clone();
    let id_exit = tray.id_exit.clone();

    let (tx, rx) = mpsc::channel::<TrayAction>();

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([830.0, 710.0])
        .with_min_inner_size([760.0, 520.0])
        .with_resizable(true)
        .with_visible(false)
        .with_title(WINDOW_TITLE);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| {
            let initial_palette = ThemePalette::by_id(&config.theme);
            theme::apply_theme(&cc.egui_ctx, initial_palette);

            let ctx_menu = cc.egui_ctx.clone();
            let tx_menu = tx.clone();
            let engine_menu = engine.clone();
            MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
                if ev.id == id_settings {
                    let _ = tx_menu.send(TrayAction::OpenSettings);
                    show_settings_window_native();
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx_menu.request_repaint();
                } else if ev.id == id_reload {
                    let cfg = load_config();
                    engine_menu.update_config(cfg);
                    let _ = tx_menu.send(TrayAction::Reload);
                    ctx_menu.request_repaint();
                } else if ev.id == id_exit {
                    engine_menu.shutdown();
                    std::process::exit(0);
                }
            }));

            let ctx_tray = cc.egui_ctx.clone();
            let tx_tray = tx.clone();
            TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
                if let TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } = ev
                {
                    let _ = tx_tray.send(TrayAction::OpenSettings);
                    show_settings_window_native();
                    ctx_tray.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx_tray.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx_tray.request_repaint();
                }
            }));

            Ok(Box::new(MouseSetasApp::new(
                config,
                engine,
                badge,
                tray,
                rx,
            )))
        }),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BindTab {
    Shortcuts,
    Movement,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BindTarget {
    MainKey,
    LeftClick,
    LeftClickAlt,
    RightClick,
    ScrollUp,
    ScrollDown,
    CapsToggle,
    DragToggle,
    ScrollLeft,
    ScrollRight,
    Unlock,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
}

struct MouseSetasApp {
    draft: AppConfig,
    applied_theme_id: String,
    startup_enabled: bool,
    active_tab: BindTab,
    capturing: Option<(BindTarget, bool)>,
    wait_key_release: bool,
    engine: Arc<EngineHandle>,
    _badge: BadgeHandle,
    tray: AppTray,
    rx: Receiver<TrayAction>,
    last_status: EngineStatus,
    window_visible: bool,
    status_msg: Option<String>,
}

impl MouseSetasApp {
    fn new(
        config: AppConfig,
        engine: Arc<EngineHandle>,
        badge: BadgeHandle,
        tray: AppTray,
        rx: Receiver<TrayAction>,
    ) -> Self {
        let applied_theme_id = config.theme.clone();
        Self {
            draft: config,
            applied_theme_id,
            startup_enabled: startup::is_startup_enabled(),
            active_tab: BindTab::Shortcuts,
            capturing: None,
            wait_key_release: false,
            engine,
            _badge: badge,
            tray,
            rx,
            last_status: EngineStatus::default(),
            window_visible: false,
            status_msg: None,
        }
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        if self.applied_theme_id != self.draft.theme {
            let p = ThemePalette::by_id(&self.draft.theme);
            theme::apply_theme(ctx, p);
            self.applied_theme_id = self.draft.theme.clone();
        }
    }

    fn process_tray_actions(&mut self, ctx: &egui::Context) {
        while let Ok(action) = self.rx.try_recv() {
            match action {
                TrayAction::OpenSettings => {
                    self.draft = load_config();
                    self.startup_enabled = startup::is_startup_enabled();
                    self.status_msg = None;
                    self.window_visible = true;
                    self.sync_theme(ctx);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::Reload => {
                    let cfg = load_config();
                    self.draft = cfg;
                    self.sync_theme(ctx);
                    self.status_msg = Some("Configuração recarregada.".to_string());
                }
            }
        }
    }

    fn sync_tray_tooltip(&mut self) {
        let st = self.engine.status();
        if st != self.last_status {
            let tip = if st.mouse_active {
                if st.mouse_locked {
                    "Kursor (MODO MOUSE TRAVADO)"
                } else {
                    "Kursor (MODO MOUSE ATIVO)"
                }
            } else {
                "Kursor"
            };
            self.tray.set_tooltip(tip);
            self.last_status = st;
        }
    }

    fn handle_key_capture(&mut self, ctx: &egui::Context) {
        let Some((target, allow_clear)) = self.capturing else {
            return;
        };

        ctx.request_repaint_after(Duration::from_millis(20));

        if self.wait_key_release {
            if poll_any_key_down().is_none() {
                self.wait_key_release = false;
            }
            return;
        }

        if let Some(key_name) = poll_any_key_down() {
            if key_name == "Escape" {
                self.capturing = None;
                self.engine.set_paused_for_capture(false);
                return;
            }
            let new_val = if allow_clear && key_name == "Delete" {
                None
            } else {
                Some(key_name)
            };
            self.apply_captured_bind(target, new_val);
            self.capturing = None;
            self.engine.set_paused_for_capture(false);
        }
    }

    fn apply_captured_bind(&mut self, target: BindTarget, value: Option<String>) {
        let b = &mut self.draft.binds;
        match target {
            BindTarget::MainKey => {
                if let Some(v) = value {
                    b.main_key = v;
                }
            }
            BindTarget::LeftClick => b.left_click = value,
            BindTarget::LeftClickAlt => b.left_click_alt = value,
            BindTarget::RightClick => b.right_click = value,
            BindTarget::ScrollUp => b.scroll_up = value,
            BindTarget::ScrollDown => b.scroll_down = value,
            BindTarget::CapsToggle => b.caps_toggle = value,
            BindTarget::DragToggle => b.drag_toggle = value,
            BindTarget::ScrollLeft => b.scroll_left = value,
            BindTarget::ScrollRight => b.scroll_right = value,
            BindTarget::Unlock => b.unlock = value,
            BindTarget::MoveUp => {
                if let Some(v) = value {
                    b.move_up = v;
                }
            }
            BindTarget::MoveDown => {
                if let Some(v) = value {
                    b.move_down = v;
                }
            }
            BindTarget::MoveLeft => {
                if let Some(v) = value {
                    b.move_left = v;
                }
            }
            BindTarget::MoveRight => {
                if let Some(v) = value {
                    b.move_right = v;
                }
            }
        }
    }

    fn bind_row(
        &mut self,
        ui: &mut egui::Ui,
        p: &ThemePalette,
        label: &str,
        current: &str,
        target: BindTarget,
        allow_clear: bool,
    ) {
        let is_capturing = self.capturing.map_or(false, |(t, _)| t == target);
        let is_empty = current.is_empty();
        let btn_text = if is_capturing {
            "Pressione uma tecla..."
        } else if is_empty {
            "Desativado"
        } else {
            current
        };

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label)
                    .size(12.5)
                    .color(if is_empty && !is_capturing {
                        p.text_secondary
                    } else {
                        p.text_primary
                    }),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                if theme::keycap_button(ui, p, btn_text, is_capturing, is_empty, 138.0).clicked() {
                    self.capturing = Some((target, allow_clear));
                    self.wait_key_release = true;
                    self.engine.set_paused_for_capture(true);
                }
            });
        });
    }
}

impl eframe::App for MouseSetasApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_tray_actions(ctx);
        self.sync_tray_tooltip();
        self.sync_theme(ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            let saved = load_config();
            self.draft = saved.clone();
            self.engine.update_config(saved);
            self.sync_theme(ctx);
            self.capturing = None;
            self.window_visible = false;
            self.engine.set_paused_for_capture(false);
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        if self.window_visible {
            ctx.request_repaint_after(Duration::from_millis(80));
        }

        self.handle_key_capture(ctx);

        let p = ThemePalette::by_id(&self.draft.theme);

        // Top Header Bar
        egui::TopBottomPanel::top("header_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin::symmetric(18.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Kursor")
                                    .size(17.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.add_space(6.0);
                            let st = self.engine.status();
                            let (badge_txt, badge_on) = if st.mouse_locked {
                                ("TRAVADO", true)
                            } else if st.mouse_active {
                                ("ATIVO", true)
                            } else {
                                ("EM ESPERA", false)
                            };
                            theme::pill_badge(ui, p, badge_txt, badge_on);
                        });
                        ui.label(
                            RichText::new("Controle o cursor, cliques e scroll pelas teclas")
                                .size(11.5)
                                .color(p.text_secondary),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(ev) = theme::cursor_picker_button(
                            ui,
                            p,
                            &mut self.draft.cursor_png_path,
                            &mut self.draft.cursor_size,
                            &mut self.draft.cursor_only_in_mouse_mode,
                        ) {
                            match ev {
                                theme::CursorPickerEvent::Changed => {
                                    self.engine.update_config(self.draft.clone());
                                }
                                theme::CursorPickerEvent::Error(e) => {
                                    self.status_msg = Some(e);
                                }
                            }
                        }
                        ui.add_space(4.0);
                        if theme::theme_picker_button(ui, p, &mut self.draft.theme) {
                            let new_p = ThemePalette::by_id(&self.draft.theme);
                            theme::apply_theme(ctx, new_p);
                            self.applied_theme_id = self.draft.theme.clone();
                        }
                        ui.add_space(6.0);
                        let is_grad = self.draft.speed_mode == SpeedMode::Gradual;
                        if theme::segmented_option(ui, p, is_grad, "Modo gradual", 114.0).clicked()
                        {
                            self.draft.speed_mode = SpeedMode::Gradual;
                        }
                        if theme::segmented_option(ui, p, !is_grad, "Velocidades fixas", 124.0)
                            .clicked()
                        {
                            self.draft.speed_mode = SpeedMode::Fixed;
                        }
                    });
                });
            });

        // Bottom Footer Action Bar
        egui::TopBottomPanel::bottom("footer_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .inner_margin(Margin::symmetric(18.0, 11.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(msg) = &self.status_msg {
                        ui.label(RichText::new(msg).size(12.0).color(p.accent));
                    } else {
                        ui.label(
                            RichText::new("Dica: duplo toque na tecla principal trava o Modo Mouse")
                                .size(11.5)
                                .color(p.text_muted),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_button(ui, p, "Salvar e Aplicar").clicked() {
                            if let Err(e) = save_config(&self.draft) {
                                self.status_msg = Some(format!("Erro ao salvar: {e}"));
                            } else {
                                startup::set_startup_enabled(self.startup_enabled);
                                self.engine.update_config(self.draft.clone());
                                self.capturing = None;
                                self.engine.set_paused_for_capture(false);
                                self.status_msg = Some("Salvo e aplicado!".to_string());
                            }
                        }
                        ui.add_space(4.0);
                        if theme::secondary_button(ui, p, "Cancelar", 92.0).clicked() {
                            let saved = load_config();
                            self.draft = saved.clone();
                            self.engine.update_config(saved);
                            self.sync_theme(ctx);
                            self.capturing = None;
                            self.window_visible = false;
                            self.engine.set_paused_for_capture(false);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                        }
                        ui.add_space(4.0);
                        if theme::secondary_button(ui, p, "Restaurar padrões", 132.0).clicked() {
                            self.draft = AppConfig::default();
                            self.sync_theme(ctx);
                            self.status_msg = Some(
                                "Padrões restaurados (clique em Salvar para aplicar).".to_string(),
                            );
                        }
                    });
                });
            });

        // Main Content Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.bg_window)
                    .inner_margin(Margin::symmetric(16.0, 14.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("main_content_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.columns(2, |cols| {
                            // ==================== COLUNA ESQUERDA ====================
                            let left = &mut cols[0];
                            let is_fixed = self.draft.speed_mode == SpeedMode::Fixed;
                            let is_grad = !is_fixed;

                            // Card: Velocidades Fixas
                            theme::card_frame(p, is_fixed).show(left, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Velocidades fixas")
                                            .size(13.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            theme::pill_badge(
                                                ui,
                                                p,
                                                if is_fixed { "ATIVO" } else { "INATIVO" },
                                                is_fixed,
                                            );
                                        },
                                    );
                                });
                                ui.add_space(6.0);

                                ui.add_enabled_ui(is_fixed, |ui| {
                                    egui::Grid::new("fixed_speeds_grid")
                                        .num_columns(2)
                                        .spacing([12.0, 8.0])
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("Padrão (Setas)")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.speed_normal,
                                                    1..=250,
                                                )
                                                .suffix(" px"),
                                            );
                                            ui.end_row();

                                            ui.label(
                                                RichText::new("Precisão (Shift)")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.speed_slow,
                                                    1..=100,
                                                )
                                                .suffix(" px"),
                                            );
                                            ui.end_row();

                                            ui.label(
                                                RichText::new("Rápido (Ctrl)")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.speed_fast,
                                                    1..=400,
                                                )
                                                .suffix(" px"),
                                            );
                                            ui.end_row();
                                        });
                                });
                            });

                            left.add_space(10.0);

                            // Card: Curva Gradual (RawAccel)
                            theme::card_frame(p, is_grad).show(left, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Curva gradual")
                                            .size(13.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {:.0} -> {:.0} px",
                                                    self.draft.gradual.curve_type.label(),
                                                    self.draft.gradual.v0,
                                                    self.draft.gradual.v_max
                                                ))
                                                .size(11.5)
                                                .color(if is_grad {
                                                    p.accent
                                                } else {
                                                    p.text_muted
                                                }),
                                            );
                                        },
                                    );
                                });

                                ui.add_space(6.0);

                                // Recessed plot container
                                egui::Frame::none()
                                    .fill(p.bg_recessed)
                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                    .rounding(Rounding::same(8.0))
                                    .inner_margin(Margin::same(6.0))
                                    .show(ui, |ui| {
                                        let points: PlotPoints = (0..=64)
                                            .map(|i| {
                                                let t = i as f64 / 64.0;
                                                let ms = t * self.draft.gradual.ramp_ms as f64;
                                                let v = eval_curve(t, &self.draft.gradual);
                                                [ms, v]
                                            })
                                            .collect();

                                        let line_color = if is_grad {
                                            p.accent
                                        } else {
                                            p.accent_muted
                                        };

                                        Plot::new("gradual_curve_plot")
                                            .height(132.0)
                                            .allow_drag(false)
                                            .allow_zoom(false)
                                            .allow_scroll(false)
                                            .show_background(false)
                                            .include_y(0.0)
                                            .include_y(60.0)
                                            .show(ui, |plot_ui| {
                                                plot_ui.line(
                                                    Line::new(points)
                                                        .color(line_color)
                                                        .width(2.4_f32)
                                                        .fill(0.0_f32),
                                                );
                                            });
                                    });

                                ui.add_space(8.0);

                                ui.add_enabled_ui(is_grad, |ui| {
                                    ui.horizontal(|ui| {
                                        let w = (ui.available_width() - 16.0) / 3.0;
                                        if theme::segmented_option(
                                            ui,
                                            p,
                                            self.draft.gradual.curve_type == CurveType::Linear,
                                            "Linear",
                                            w,
                                        )
                                        .clicked()
                                        {
                                            self.draft.gradual.curve_type = CurveType::Linear;
                                        }
                                        if theme::segmented_option(
                                            ui,
                                            p,
                                            self.draft.gradual.curve_type == CurveType::Power,
                                            "Power",
                                            w,
                                        )
                                        .clicked()
                                        {
                                            self.draft.gradual.curve_type = CurveType::Power;
                                        }
                                        if theme::segmented_option(
                                            ui,
                                            p,
                                            self.draft.gradual.curve_type == CurveType::Natural,
                                            "Natural",
                                            w,
                                        )
                                        .clicked()
                                        {
                                            self.draft.gradual.curve_type = CurveType::Natural;
                                        }
                                    });

                                    ui.add_space(6.0);

                                    egui::Grid::new("gradual_grid")
                                        .num_columns(2)
                                        .spacing([12.0, 7.0])
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("Inicial")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.gradual.v0,
                                                    1.0..=60.0,
                                                )
                                                .step_by(1.0)
                                                .suffix(" px"),
                                            );
                                            ui.end_row();

                                            if self.draft.gradual.v_max < self.draft.gradual.v0 {
                                                self.draft.gradual.v_max = self.draft.gradual.v0;
                                            }
                                            ui.label(
                                                RichText::new("Máxima")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.gradual.v_max,
                                                    1.0..=60.0,
                                                )
                                                .step_by(1.0)
                                                .suffix(" px"),
                                            );
                                            ui.end_row();

                                            ui.label(
                                                RichText::new("Curvatura")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add_enabled_ui(
                                                self.draft.gradual.curve_type != CurveType::Linear,
                                                |ui| {
                                                    ui.add(
                                                        egui::Slider::new(
                                                            &mut self.draft.gradual.curve,
                                                            0.5..=4.0,
                                                        )
                                                        .step_by(0.1),
                                                    );
                                                },
                                            );
                                            ui.end_row();

                                            ui.label(
                                                RichText::new("Tempo rampa")
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                            );
                                            ui.add(
                                                egui::Slider::new(
                                                    &mut self.draft.gradual.ramp_ms,
                                                    50..=2000,
                                                )
                                                .suffix(" ms"),
                                            );
                                            ui.end_row();
                                        });
                                });
                            });

                            // ==================== COLUNA DIREITA ====================
                            let right = &mut cols[1];

                            // Card: Atalhos e Movimento
                            theme::card_frame(p, false).show(right, |ui| {
                                ui.horizontal(|ui| {
                                    let w = (ui.available_width() - 8.0) / 2.0;
                                    if theme::segmented_option(
                                        ui,
                                        p,
                                        self.active_tab == BindTab::Shortcuts,
                                        "Atalhos",
                                        w,
                                    )
                                    .clicked()
                                    {
                                        self.active_tab = BindTab::Shortcuts;
                                    }
                                    if theme::segmented_option(
                                        ui,
                                        p,
                                        self.active_tab == BindTab::Movement,
                                        "Movimento",
                                        w,
                                    )
                                    .clicked()
                                    {
                                        self.active_tab = BindTab::Movement;
                                    }
                                });

                                ui.add_space(8.0);

                                match self.active_tab {
                                    BindTab::Shortcuts => {
                                        ui.label(
                                            RichText::new("Clique em uma tecla para alterar · Del limpa · Esc cancela")
                                                .size(11.0)
                                                .color(p.text_muted),
                                        );
                                        ui.add_space(6.0);
                                        egui::ScrollArea::vertical()
                                            .id_salt("shortcuts_scroll")
                                            .max_height(312.0)
                                            .auto_shrink([false, false])
                                            .show(ui, |ui| {
                                                let b = self.draft.binds.clone();
                                                self.bind_row(ui, p, "Tecla principal", &b.main_key, BindTarget::MainKey, false);
                                                self.bind_row(ui, p, "Clique esquerdo", b.left_click.as_deref().unwrap_or(""), BindTarget::LeftClick, true);
                                                self.bind_row(ui, p, "Clique esquerdo (alt)", b.left_click_alt.as_deref().unwrap_or(""), BindTarget::LeftClickAlt, true);
                                                self.bind_row(ui, p, "Clique direito", b.right_click.as_deref().unwrap_or(""), BindTarget::RightClick, true);
                                                self.bind_row(ui, p, "Scroll cima", b.scroll_up.as_deref().unwrap_or(""), BindTarget::ScrollUp, true);
                                                self.bind_row(ui, p, "Scroll baixo", b.scroll_down.as_deref().unwrap_or(""), BindTarget::ScrollDown, true);
                                                self.bind_row(ui, p, "Alternar CapsLock", b.caps_toggle.as_deref().unwrap_or(""), BindTarget::CapsToggle, true);

                                                ui.add_space(8.0);
                                                ui.separator();
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new("OPCIONAIS")
                                                        .size(10.5)
                                                        .strong()
                                                        .color(p.text_muted),
                                                );
                                                ui.add_space(4.0);
                                                self.bind_row(ui, p, "Arrastar (Drag)", b.drag_toggle.as_deref().unwrap_or(""), BindTarget::DragToggle, true);
                                                self.bind_row(ui, p, "Scroll esquerda", b.scroll_left.as_deref().unwrap_or(""), BindTarget::ScrollLeft, true);
                                                self.bind_row(ui, p, "Scroll direita", b.scroll_right.as_deref().unwrap_or(""), BindTarget::ScrollRight, true);
                                                self.bind_row(ui, p, "Sair do Lock", b.unlock.as_deref().unwrap_or(""), BindTarget::Unlock, true);
                                            });
                                    }
                                    BindTab::Movement => {
                                        ui.label(
                                            RichText::new("Teclas de direção do cursor (clique para redefinir)")
                                                .size(11.5)
                                                .color(p.text_muted),
                                        );
                                        ui.add_space(8.0);
                                        let b = self.draft.binds.clone();
                                        self.bind_row(ui, p, "Mover para cima", &b.move_up, BindTarget::MoveUp, false);
                                        self.bind_row(ui, p, "Mover para baixo", &b.move_down, BindTarget::MoveDown, false);
                                        self.bind_row(ui, p, "Mover para esquerda", &b.move_left, BindTarget::MoveLeft, false);
                                        self.bind_row(ui, p, "Mover para direita", &b.move_right, BindTarget::MoveRight, false);

                                        ui.add_space(14.0);
                                        egui::Frame::none()
                                            .fill(p.bg_recessed)
                                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                            .rounding(Rounding::same(8.0))
                                            .inner_margin(Margin::same(10.0))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(
                                                        "Padrão: Up, Down, Left, Right.\nExemplos: W / S / A / D ou I / K / J / L.\n\nNo modo fixo, Shift e Ctrl ajustam a velocidade. Alt + Cima/Baixo faz scroll vertical.",
                                                    )
                                                    .size(11.5)
                                                    .color(p.text_secondary),
                                                );
                                            });
                                        ui.add_space(84.0);
                                    }
                                }
                            });

                            right.add_space(10.0);

                            // Card: Sistema / Preferências
                            theme::card_frame(p, false).show(right, |ui| {
                                ui.label(
                                    RichText::new("Sistema")
                                        .size(13.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.add_space(6.0);
                                theme::toggle_switch(
                                    ui,
                                    p,
                                    &mut self.draft.show_badge,
                                    "Mostrar badge \"MOUSE\" na tela",
                                );
                                ui.add_space(4.0);
                                theme::toggle_switch(
                                    ui,
                                    p,
                                    &mut self.startup_enabled,
                                    "Executar ao iniciar com o Windows",
                                );

                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(6.0);

                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Backup de configurações")
                                            .size(12.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new("%APPDATA%\\Kursor")
                                                    .size(10.5)
                                                    .monospace()
                                                    .color(p.text_muted),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(5.0);
                                ui.horizontal(|ui| {
                                    let btn_w = (ui.available_width() - 16.0) / 3.0;
                                    if theme::secondary_button(ui, p, "Baixar config", btn_w)
                                        .clicked()
                                    {
                                        if let Some(dest) = rfd::FileDialog::new()
                                            .set_title("Baixar / Exportar configurações")
                                            .set_file_name("kursor-config.toml")
                                            .add_filter("Configuração TOML", &["toml"])
                                            .save_file()
                                        {
                                            match export_config_to(&self.draft, &dest) {
                                                Ok(()) => {
                                                    self.status_msg = Some(
                                                        "Configurações exportadas com sucesso!"
                                                            .to_string(),
                                                    );
                                                }
                                                Err(e) => {
                                                    self.status_msg =
                                                        Some(format!("Erro ao exportar: {e}"));
                                                }
                                            }
                                        }
                                    }
                                    if theme::secondary_button(ui, p, "Importar config", btn_w)
                                        .clicked()
                                    {
                                        if let Some(src) = rfd::FileDialog::new()
                                            .set_title("Importar configurações")
                                            .add_filter("Configurações", &["toml", "ini"])
                                            .pick_file()
                                        {
                                            match import_config_from(&src) {
                                                Ok(imported) => {
                                                    self.draft = imported.clone();
                                                    self.sync_theme(ctx);
                                                    let _ = save_config(&imported);
                                                    self.engine.update_config(imported);
                                                    self.status_msg = Some(
                                                        "Configurações importadas e aplicadas!"
                                                            .to_string(),
                                                    );
                                                }
                                                Err(e) => {
                                                    self.status_msg = Some(e);
                                                }
                                            }
                                        }
                                    }
                                    if theme::secondary_button(ui, p, "Abrir pasta", btn_w)
                                        .clicked()
                                    {
                                        let dir = config_dir();
                                        let _ = std::fs::create_dir_all(&dir);
                                        let _ = std::process::Command::new("explorer")
                                            .arg(dir)
                                            .spawn();
                                    }
                                });
                            });
                        });
                    });
            });
    }
}

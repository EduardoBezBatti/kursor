use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeedMode {
    Fixed,
    Gradual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurveType {
    Linear,
    Power,
    Natural,
}

impl CurveType {
    pub fn label(self) -> &'static str {
        match self {
            CurveType::Linear => "Linear",
            CurveType::Power => "Power",
            CurveType::Natural => "Natural",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradualConfig {
    pub curve_type: CurveType,
    pub v0: f64,
    pub v_max: f64,
    pub curve: f64,
    pub ramp_ms: u64,
}

impl Default for GradualConfig {
    fn default() -> Self {
        Self {
            curve_type: CurveType::Power,
            v0: 3.0,
            v_max: 45.0,
            curve: 2.0,
            ramp_ms: 600,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BindsConfig {
    pub main_key: String,
    pub left_click: Option<String>,
    pub left_click_alt: Option<String>,
    pub right_click: Option<String>,
    pub scroll_up: Option<String>,
    pub scroll_down: Option<String>,
    pub caps_toggle: Option<String>,
    pub drag_toggle: Option<String>,
    pub scroll_left: Option<String>,
    pub scroll_right: Option<String>,
    pub unlock: Option<String>,
    pub move_up: String,
    pub move_down: String,
    pub move_left: String,
    pub move_right: String,
}

impl Default for BindsConfig {
    fn default() -> Self {
        Self {
            main_key: "CapsLock".to_string(),
            left_click: Some("Enter".to_string()),
            left_click_alt: Some("Space".to_string()),
            right_click: Some("Backspace".to_string()),
            scroll_up: Some("PgUp".to_string()),
            scroll_down: Some("PgDn".to_string()),
            caps_toggle: Some("Tab".to_string()),
            drag_toggle: None,
            scroll_left: None,
            scroll_right: None,
            unlock: None,
            move_up: "Up".to_string(),
            move_down: "Down".to_string(),
            move_left: "Left".to_string(),
            move_right: "Right".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: String,
    pub show_badge: bool,
    pub cursor_png_path: Option<String>,
    pub cursor_size: u32,
    pub cursor_only_in_mouse_mode: bool,
    pub speed_mode: SpeedMode,
    pub speed_normal: i32,
    pub speed_slow: i32,
    pub speed_fast: i32,
    pub gradual: GradualConfig,
    pub binds: BindsConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "emerald_dark".to_string(),
            show_badge: true,
            cursor_png_path: None,
            cursor_size: 32,
            cursor_only_in_mouse_mode: false,
            speed_mode: SpeedMode::Fixed,
            speed_normal: 70,
            speed_slow: 15,
            speed_fast: 150,
            gradual: GradualConfig::default(),
            binds: BindsConfig::default(),
        }
    }
}

/// Evaluates the gradual acceleration curve for normalized time `t` in `[0.0, 1.0]`.
pub fn eval_curve(t: f64, cfg: &GradualConfig) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let f = match cfg.curve_type {
        CurveType::Linear => t,
        CurveType::Power => t.powf(cfg.curve.max(0.2)),
        CurveType::Natural => {
            let k_norm = (cfg.curve * 2.0).max(0.2);
            (1.0 - (-k_norm * t).exp()) / (1.0 - (-k_norm).exp())
        }
    };
    cfg.v0 + (cfg.v_max - cfg.v0) * f
}

/// Returns `%APPDATA%\Kursor` (creating it if needed). Falls back to exe dir if `APPDATA` is unset.
pub fn config_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let trimmed = appdata.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("Kursor");
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
    }
    PathBuf::from(".")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

fn legacy_exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

pub fn load_config() -> AppConfig {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = config_path();

    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = toml::from_str::<AppConfig>(&content) {
            return cfg;
        }
    }

    // First launch in %APPDATA%\Kursor: migrate from %APPDATA%\mouse-setas or legacy exe-dir files
    let mut initial = AppConfig::default();
    let mut migrated = false;

    if let Ok(appdata) = std::env::var("APPDATA") {
        let old_appdata = PathBuf::from(appdata.trim())
            .join("mouse-setas")
            .join("config.toml");
        if let Ok(content) = std::fs::read_to_string(&old_appdata) {
            if let Ok(cfg) = toml::from_str::<AppConfig>(&content) {
                initial = cfg;
                migrated = true;
            }
        }
    }

    if !migrated {
        if let Some(exe_dir) = legacy_exe_dir() {
            let legacy_toml = exe_dir.join("mouse-setas.toml");
            let legacy_ini = exe_dir.join("mouse-setas.ini");
            if let Ok(content) = std::fs::read_to_string(&legacy_toml) {
                if let Ok(cfg) = toml::from_str::<AppConfig>(&content) {
                    initial = cfg;
                }
            } else if let Ok(ini_content) = std::fs::read_to_string(&legacy_ini) {
                initial = parse_legacy_ini(&ini_content);
            }
        }
    }

    // Automatically create config.toml inside %APPDATA%\Kursor on first launch
    let _ = save_config(&initial);
    initial
}

pub fn export_config_to(cfg: &AppConfig, dest: &Path) -> std::io::Result<()> {
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content = toml::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    std::fs::write(dest, content)
}

pub fn import_config_from(src: &Path) -> Result<AppConfig, String> {
    let content =
        std::fs::read_to_string(src).map_err(|e| format!("Não foi possível ler o arquivo: {e}"))?;

    let is_ini = src
        .extension()
        .and_then(|e| e.to_str())
        .map_or(false, |e| e.eq_ignore_ascii_case("ini"));

    if is_ini {
        return Ok(parse_legacy_ini(&content));
    }

    toml::from_str::<AppConfig>(&content)
        .map_err(|e| format!("Arquivo de configuração inválido: {e}"))
}

/// Copies a user-selected cursor PNG into `%APPDATA%\mouse-setas\cursors\` so it never breaks if the original is moved/deleted.
pub fn copy_cursor_png_to_appdata(src: &Path) -> Result<String, String> {
    let cursors_dir = config_dir().join("cursors");
    std::fs::create_dir_all(&cursors_dir)
        .map_err(|e| format!("Erro ao criar pasta de cursores: {e}"))?;

    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("cursor.png");
    let dest = cursors_dir.join(file_name);

    if src != dest {
        std::fs::copy(src, &dest)
            .map_err(|e| format!("Erro ao copiar PNG para AppData: {e}"))?;
    }
    Ok(dest.to_string_lossy().to_string())
}

fn parse_legacy_ini(content: &str) -> AppConfig {
    let mut cfg = AppConfig::default();
    let mut section = String::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        let opt_val = if val.is_empty() {
            None
        } else {
            Some(val.to_string())
        };

        match (section.as_str(), key.as_str()) {
            ("speed", "mode") => {
                cfg.speed_mode = if val.eq_ignore_ascii_case("gradual") {
                    SpeedMode::Gradual
                } else {
                    SpeedMode::Fixed
                };
            }
            ("speed", "normal") => {
                if let Ok(n) = val.parse() {
                    cfg.speed_normal = n;
                }
            }
            ("speed", "slow") => {
                if let Ok(n) = val.parse() {
                    cfg.speed_slow = n;
                }
            }
            ("speed", "fast") => {
                if let Ok(n) = val.parse() {
                    cfg.speed_fast = n;
                }
            }
            ("gradual", "type") => {
                cfg.gradual.curve_type = if val.eq_ignore_ascii_case("linear") {
                    CurveType::Linear
                } else if val.eq_ignore_ascii_case("natural") {
                    CurveType::Natural
                } else {
                    CurveType::Power
                };
            }
            ("gradual", "v0") => {
                if let Ok(n) = val.parse() {
                    cfg.gradual.v0 = n;
                }
            }
            ("gradual", "vmax") => {
                if let Ok(n) = val.parse() {
                    cfg.gradual.v_max = n;
                }
            }
            ("gradual", "curve") => {
                if let Ok(n) = val.replace(',', ".").parse() {
                    cfg.gradual.curve = n;
                }
            }
            ("gradual", "rampms") => {
                if let Ok(n) = val.parse() {
                    cfg.gradual.ramp_ms = n;
                }
            }
            ("ui", "showbadge") => {
                cfg.show_badge = val != "0" && !val.eq_ignore_ascii_case("false");
            }
            ("binds", "mainkey") if !val.is_empty() => cfg.binds.main_key = val.to_string(),
            ("binds", "leftclick") => cfg.binds.left_click = opt_val,
            ("binds", "leftclickalt") => cfg.binds.left_click_alt = opt_val,
            ("binds", "rightclick") => cfg.binds.right_click = opt_val,
            ("binds", "scrollup") => cfg.binds.scroll_up = opt_val,
            ("binds", "scrolldown") => cfg.binds.scroll_down = opt_val,
            ("binds", "capstoggle") => cfg.binds.caps_toggle = opt_val,
            ("binds", "dragtoggle") => cfg.binds.drag_toggle = opt_val,
            ("binds", "scrollleft") => cfg.binds.scroll_left = opt_val,
            ("binds", "scrollright") => cfg.binds.scroll_right = opt_val,
            ("binds", "unlock") => cfg.binds.unlock = opt_val,
            ("binds", "moveup") if !val.is_empty() => cfg.binds.move_up = val.to_string(),
            ("binds", "movedown") if !val.is_empty() => cfg.binds.move_down = val.to_string(),
            ("binds", "moveleft") if !val.is_empty() => cfg.binds.move_left = val.to_string(),
            ("binds", "moveright") if !val.is_empty() => cfg.binds.move_right = val.to_string(),
            _ => {}
        }
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eval_curve_bounds() {
        for curve_type in [CurveType::Linear, CurveType::Power, CurveType::Natural] {
            let cfg = GradualConfig {
                curve_type,
                v0: 3.0,
                v_max: 45.0,
                curve: 2.0,
                ramp_ms: 600,
            };
            assert!((eval_curve(0.0, &cfg) - 3.0).abs() < 1e-6);
            assert!((eval_curve(1.0, &cfg) - 45.0).abs() < 1e-6);
            let mid = eval_curve(0.5, &cfg);
            assert!(mid > 3.0 && mid < 45.0);
        }
    }

    #[test]
    fn test_parse_legacy_ini() {
        let ini = r#"
[Speed]
Mode=Gradual
Normal=80
Slow=10
Fast=200

[Gradual]
Type=Natural
V0=5
VMax=50
Curve=1.5
RampMs=450

[Binds]
MainKey=LAlt
DragToggle=D
MoveUp=W

[UI]
ShowBadge=0
"#;
        let cfg = parse_legacy_ini(ini);
        assert_eq!(cfg.speed_mode, SpeedMode::Gradual);
        assert_eq!(cfg.speed_normal, 80);
        assert_eq!(cfg.speed_slow, 10);
        assert_eq!(cfg.speed_fast, 200);
        assert_eq!(cfg.gradual.curve_type, CurveType::Natural);
        assert_eq!(cfg.gradual.v0, 5.0);
        assert_eq!(cfg.gradual.v_max, 50.0);
        assert_eq!(cfg.gradual.curve, 1.5);
        assert_eq!(cfg.gradual.ramp_ms, 450);
        assert_eq!(cfg.binds.main_key, "LAlt");
        assert_eq!(cfg.binds.drag_toggle.as_deref(), Some("D"));
        assert_eq!(cfg.binds.move_up, "W");
        assert!(!cfg.show_badge);
    }
}

pub fn save_config(cfg: &AppConfig) -> std::io::Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    export_config_to(cfg, &config_path())
}

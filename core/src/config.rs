use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMethod {
    Telex,
    Vni,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineConfig {
    pub input_method: InputMethod,
    pub modern_tone: bool,
    pub smart_code_guard: bool,
    pub w_to_u: bool,
    pub free_marking: bool,
    pub preedit_underline: bool,
    pub auto_english_apps: Vec<String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            input_method: InputMethod::Telex,
            modern_tone: true,
            smart_code_guard: false,
            w_to_u: true,
            free_marking: true,
            preedit_underline: false,
            auto_english_apps: Vec::new(),
        }
    }
}

impl EngineConfig {
    pub fn config_path() -> Option<PathBuf> {
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("viet-rs").join("config.conf"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(content) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse(&content)
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::config_path() else {
            return Err("Không xác định được thư mục ~/.config".to_string());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Không tạo được thư mục config: {e}"))?;
        }
        fs::write(&path, self.serialize()).map_err(|e| format!("Không ghi được config: {e}"))
    }

    pub fn parse(content: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();
            match key {
                "input_method" => {
                    cfg.input_method = if val.eq_ignore_ascii_case("vni") {
                        InputMethod::Vni
                    } else {
                        InputMethod::Telex
                    };
                }
                "modern_tone" => cfg.modern_tone = parse_bool(val, cfg.modern_tone),
                "smart_code_guard" => cfg.smart_code_guard = parse_bool(val, cfg.smart_code_guard),
                "w_to_u" => cfg.w_to_u = parse_bool(val, cfg.w_to_u),
                "free_marking" => cfg.free_marking = parse_bool(val, cfg.free_marking),
                "preedit_underline" => {
                    cfg.preedit_underline = parse_bool(val, cfg.preedit_underline)
                }
                "auto_english_apps" => {
                    cfg.auto_english_apps = val
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_ascii_lowercase())
                        .collect();
                }
                _ => {}
            }
        }
        cfg
    }

    pub fn serialize(&self) -> String {
        let im = match self.input_method {
            InputMethod::Telex => "telex",
            InputMethod::Vni => "vni",
        };
        format!(
            "# Viet-RS configuration\n\
             input_method={im}\n\
             modern_tone={}\n\
             smart_code_guard={}\n\
             w_to_u={}\n\
             free_marking={}\n\
             preedit_underline={}\n\
             auto_english_apps={}\n",
            self.modern_tone,
            self.smart_code_guard,
            self.w_to_u,
            self.free_marking,
            self.preedit_underline,
            self.auto_english_apps.join(",")
        )
    }

    pub fn is_auto_english_app(&self, program: &str) -> bool {
        if program.is_empty() || self.auto_english_apps.is_empty() {
            return false;
        }
        let prog_lower = program.to_ascii_lowercase();
        self.auto_english_apps
            .iter()
            .any(|rule| prog_lower == *rule || prog_lower.contains(rule.as_str()))
    }
}

fn parse_bool(val: &str, fallback: bool) -> bool {
    match val.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => fallback,
    }
}

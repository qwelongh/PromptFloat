use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DockSide {
    Right,
    Left,
}

impl Default for DockSide {
    fn default() -> Self {
        Self::Right
    }
}

impl DockSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_panel_width() -> f64 {
    650.0
}

fn default_panel_height() -> f64 {
    500.0
}

fn default_trigger_width() -> u32 {
    8
}

fn default_animation_ms() -> u64 {
    220
}

fn default_auto_hide_delay_ms() -> u64 {
    800
}

fn default_opacity() -> f64 {
    0.97
}

fn default_temperature() -> f64 {
    0.7
}

fn default_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

fn default_model() -> String {
    "gpt-4o-mini".to_string()
}

fn default_provider() -> String {
    "OpenAI Compatible".to_string()
}

fn default_city() -> String {
    "北京".to_string()
}

fn default_shortcut() -> String {
    "Alt+Shift+P".to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub dock_side: DockSide,
    #[serde(default = "default_trigger_width")]
    pub trigger_width: u32,
    #[serde(default = "default_panel_width")]
    pub panel_width: f64,
    #[serde(default = "default_panel_height")]
    pub panel_height: f64,
    #[serde(default = "default_animation_ms")]
    pub animation_ms: u64,
    #[serde(default = "default_auto_hide_delay_ms")]
    pub auto_hide_delay_ms: u64,
    #[serde(default = "default_true")]
    pub auto_hide: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub always_on_top: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_opacity")]
    pub panel_opacity: f64,
    #[serde(default = "default_true")]
    pub start_hidden: bool,

    #[serde(default = "default_provider")]
    pub provider_name: String,
    #[serde(default = "default_base_url")]
    pub api_base_url: String,
    #[serde(default = "default_model")]
    pub model_name: String,
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    #[serde(default = "default_true")]
    pub stream: bool,

    #[serde(default = "default_city")]
    pub default_city: String,

    #[serde(default)]
    pub launch_at_startup: bool,
    #[serde(default = "default_shortcut")]
    pub global_shortcut: String,
    #[serde(default = "default_true")]
    pub tray_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dock_side: DockSide::Right,
            trigger_width: default_trigger_width(),
            panel_width: default_panel_width(),
            panel_height: default_panel_height(),
            animation_ms: default_animation_ms(),
            auto_hide_delay_ms: default_auto_hide_delay_ms(),
            auto_hide: true,
            pinned: false,
            always_on_top: true,
            theme: default_theme(),
            panel_opacity: default_opacity(),
            start_hidden: true,
            provider_name: default_provider(),
            api_base_url: default_base_url(),
            model_name: default_model(),
            temperature: default_temperature(),
            stream: true,
            default_city: default_city(),
            launch_at_startup: false,
            global_shortcut: default_shortcut(),
            tray_enabled: true,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        self.trigger_width = self.trigger_width.clamp(4, 24);
        self.panel_width = self.panel_width.clamp(420.0, 1400.0);
        self.panel_height = self.panel_height.clamp(320.0, 1200.0);
        self.animation_ms = self.animation_ms.clamp(0, 1200);
        self.auto_hide_delay_ms = self.auto_hide_delay_ms.clamp(150, 10_000);
        self.temperature = self.temperature.clamp(0.0, 2.0);
        self.panel_opacity = self.panel_opacity.clamp(0.55, 1.0);
        if self.theme != "light" && self.theme != "dark" && self.theme != "system" {
            self.theme = "dark".to_string();
        }
        self
    }
}
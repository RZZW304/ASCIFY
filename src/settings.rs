//! Configuration and user preferences for ASCIFY.

use serde::{Deserialize, Serialize};
use std::default::Default;

/// Overall application mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppMode {
    Image,
    Video,
}

/// Color rendering mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorMode {
    Monochrome,
    FullColor,
}

/// Built-in character density presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DensityPreset {
    VeryLow,
    Low,
    Medium,
    High,
    Maximum,
}

impl DensityPreset {
    pub fn label(self) -> &'static str {
        match self {
            DensityPreset::VeryLow => "Very low density",
            DensityPreset::Low => "Low density",
            DensityPreset::Medium => "Medium density",
            DensityPreset::High => "High density",
            DensityPreset::Maximum => "Maximum detail",
        }
    }

    /// Number of characters to use from the alphabet.
    pub fn count(self) -> usize {
        match self {
            DensityPreset::VeryLow => 4,
            DensityPreset::Low => 8,
            DensityPreset::Medium => 16,
            DensityPreset::High => 32,
            DensityPreset::Maximum => 64,
        }
    }
}

/// All built-in character sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CharacterSet {
    Classic,
    Extended,
    Binary,
    Matrix,
    Blocks,
    Numbers,
    Letters,
    Hacker,
    Symbols,
    Custom(String),
}

impl CharacterSet {
    pub fn label(&self) -> &'static str {
        match self {
            CharacterSet::Classic => "Classic ASCII",
            CharacterSet::Extended => "Extended ASCII",
            CharacterSet::Binary => "Binary",
            CharacterSet::Matrix => "Matrix",
            CharacterSet::Blocks => "Blocks",
            CharacterSet::Numbers => "Numbers",
            CharacterSet::Letters => "Letters",
            CharacterSet::Hacker => "Hacker",
            CharacterSet::Symbols => "Symbols",
            CharacterSet::Custom(_) => "Custom",
        }
    }

    /// Return the character string for this set.
    pub fn chars(&self) -> &'static str {
        match self {
            CharacterSet::Classic => " .:-=+*#%@",
            CharacterSet::Extended => " .:-=+*#%@§$&()[]{}/\\|!?;,.<>",
            CharacterSet::Binary => "01",
            CharacterSet::Matrix => "01アイウエオカキクケコサシスセソ",
            CharacterSet::Blocks => " ░▒▓█",
            CharacterSet::Numbers => "0123456789",
            CharacterSet::Letters => "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            CharacterSet::Hacker => "01{}[]<>/\\\\|#$%&",
            CharacterSet::Symbols => "!@#$%^&*()-_=+[]{}|;:',.<>/?`~",
            CharacterSet::Custom(_) => "",
        }
    }
}

impl Default for CharacterSet {
    fn default() -> Self {
        CharacterSet::Classic
    }
}

/// Font styles available for rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontStyle {
    Terminal,
    ClassicMonospace,
    BoldMonospace,
    RetroTerminal,
    MatrixStyle,
    PixelStyle,
    Minimal,
    ThinMonospace,
    RoundedMonospace,
    Serif,
    SansSerif,
    Condensed,
    Futuristic,
}

impl FontStyle {
    pub fn label(self) -> &'static str {
        match self {
            FontStyle::Terminal => "Terminal / Hacker",
            FontStyle::ClassicMonospace => "Classic Monospace",
            FontStyle::BoldMonospace => "Bold Monospace",
            FontStyle::RetroTerminal => "Retro Terminal",
            FontStyle::MatrixStyle => "Matrix Style",
            FontStyle::PixelStyle => "Pixel Style",
            FontStyle::Minimal => "Minimal",
            FontStyle::ThinMonospace => "Thin Monospace",
            FontStyle::RoundedMonospace => "Rounded Monospace",
            FontStyle::Serif => "Serif",
            FontStyle::SansSerif => "Sans Serif",
            FontStyle::Condensed => "Condensed",
            FontStyle::Futuristic => "Futuristic",
        }
    }

    /// Preview string shown next to the font option.
    pub fn preview_text(self) -> &'static str {
        "ASCII"
    }
}

const ALL_FONTS: [FontStyle; 13] = [
    FontStyle::Terminal,
    FontStyle::ClassicMonospace,
    FontStyle::BoldMonospace,
    FontStyle::RetroTerminal,
    FontStyle::MatrixStyle,
    FontStyle::PixelStyle,
    FontStyle::Minimal,
    FontStyle::ThinMonospace,
    FontStyle::RoundedMonospace,
    FontStyle::Serif,
    FontStyle::SansSerif,
    FontStyle::Condensed,
    FontStyle::Futuristic,
];

impl FontStyle {
    pub fn all() -> &'static [FontStyle] {
        &ALL_FONTS
    }
}

/// Color presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorPreset {
    Classic,
    MatrixGreen,
    Amber,
    FullColor,
    Custom,
}

impl ColorPreset {
    pub fn label(self) -> &'static str {
        match self {
            ColorPreset::Classic => "Classic white on black",
            ColorPreset::MatrixGreen => "Matrix green",
            ColorPreset::Amber => "Amber terminal",
            ColorPreset::FullColor => "Full original colors",
            ColorPreset::Custom => "Custom colors",
        }
    }
}

/// RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_egui(self) -> egui::Color32 {
        egui::Color32::from_rgb(self.r, self.g, self.b)
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn to_rgb(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }
}

impl Default for RgbColor {
    fn default() -> Self {
        Self::new(255, 255, 255)
    }
}

/// Main conversion settings shared between image and video.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConversionSettings {
    pub app_mode: AppMode,
    pub color_mode: ColorMode,
    pub color_preset: ColorPreset,
    pub density_preset: DensityPreset,
    pub custom_density_count: usize,
    pub character_set: CharacterSet,
    pub custom_chars: String,
    pub reverse_mapping: bool,
    pub font_style: FontStyle,
    pub font_size: f32,
    pub bold_font: bool,
    pub output_width: u32,
    pub output_height: u32,
    pub preserve_aspect_ratio: bool,
    pub char_aspect_ratio: f32, // character height / width (terminal chars are taller)
    pub foreground_color: RgbColor,
    pub background_color: RgbColor,
    // Video-specific
    pub video_fps: f32,
    pub video_speed: f32,
}

impl Default for ConversionSettings {
    fn default() -> Self {
        Self {
            app_mode: AppMode::Image,
            color_mode: ColorMode::Monochrome,
            color_preset: ColorPreset::Classic,
            density_preset: DensityPreset::Medium,
            custom_density_count: 16,
            character_set: CharacterSet::Classic,
            custom_chars: String::new(),
            reverse_mapping: false,
            font_style: FontStyle::Terminal,
            font_size: 14.0,
            bold_font: false,
            output_width: 100,
            output_height: 50,
            preserve_aspect_ratio: true,
            char_aspect_ratio: 0.5,
            foreground_color: RgbColor::new(255, 255, 255),
            background_color: RgbColor::new(0, 0, 0),
            video_fps: 10.0,
            video_speed: 1.0,
        }
    }
}

impl ConversionSettings {
    /// Returns the effective alphabet to use.
    pub fn alphabet(&self) -> String {
        match &self.character_set {
            CharacterSet::Custom(s) if !s.is_empty() => s.clone(),
            _ => self.character_set.clone().chars().to_string(),
        }
    }

    /// Effective character count based on density.
    pub fn char_count(&self) -> usize {
        match self.density_preset {
            DensityPreset::Maximum => self.custom_density_count.clamp(1, 256),
            _ => self.density_preset.count(),
        }
    }

    /// Apply a color preset to foreground/background colors.
    pub fn apply_color_preset(&mut self) {
        match self.color_preset {
            ColorPreset::Classic => {
                self.foreground_color = RgbColor::new(255, 255, 255);
                self.background_color = RgbColor::new(0, 0, 0);
            }
            ColorPreset::MatrixGreen => {
                self.foreground_color = RgbColor::new(0, 255, 0);
                self.background_color = RgbColor::new(0, 0, 0);
            }
            ColorPreset::Amber => {
                self.foreground_color = RgbColor::new(255, 165, 0);
                self.background_color = RgbColor::new(0, 0, 0);
            }
            ColorPreset::FullColor => {
                self.foreground_color = RgbColor::new(255, 255, 255);
                self.background_color = RgbColor::new(0, 0, 0);
            }
            ColorPreset::Custom => {}
        }
    }
}

/// Application-wide settings persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub conversion: ConversionSettings,
    pub last_input_path: Option<String>,
    pub window_width: f32,
    pub window_height: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            conversion: ConversionSettings::default(),
            last_input_path: None,
            window_width: 1200.0,
            window_height: 800.0,
        }
    }
}

pub const SETTINGS_FILE: &str = "settings.json";

impl AppSettings {
    pub fn load() -> Self {
        if let Ok(data) = std::fs::read_to_string(SETTINGS_FILE) {
            if let Ok(s) = serde_json::from_str::<AppSettings>(&data) {
                return s;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Ok(data) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(SETTINGS_FILE, data);
        }
    }
}

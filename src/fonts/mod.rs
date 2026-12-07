//! Font management and previews.
//!
//! Locates real font files (bundled or system), registers them with egui,
//! and provides FontId lookups plus preview rendering.

use crate::settings::FontStyle;
use egui::FontData;

/// A located font file with optional bold variant.
#[derive(Debug, Clone)]
pub struct FontFile {
    pub regular: Option<Vec<u8>>,
    pub bold: Option<Vec<u8>>,
}

impl FontFile {
    pub fn empty() -> Self {
        Self {
            regular: None,
            bold: None,
        }
    }
}

/// Manages fonts for the application.
pub struct FontManager {
    fonts: std::collections::HashMap<FontStyle, FontFile>,
    /// Next available text style id offset.
    next_id: usize,
}

impl FontManager {
    pub fn new() -> Self {
        let mut fonts = std::collections::HashMap::new();
        for style in FontStyle::all() {
            fonts.insert(*style, Self::locate_font(*style));
        }
        Self { fonts, next_id: 0 }
    }

    /// Locate a font file on disk (bundled dir first, then system paths).
    fn locate_font(style: FontStyle) -> FontFile {
        let candidates = font_candidates(style);
        let mut regular = None;
        let mut bold = None;
        for cand in &candidates {
            if std::path::Path::new(cand).exists() {
                if let Ok(data) = std::fs::read(cand) {
                    let is_bold = cand.to_lowercase().contains("bold")
                        || cand.to_lowercase().contains("-bold");
                    if is_bold && bold.is_none() {
                        bold = Some(data);
                    } else if regular.is_none() {
                        regular = Some(data);
                    }
                }
            }
        }
        FontFile { regular, bold }
    }

    /// Get font data for a style, preferring bold if requested.
    pub fn font_data(&self, style: FontStyle, bold: bool) -> Option<&Vec<u8>> {
        self.fonts.get(&style).and_then(|ff| {
            if bold {
                ff.bold.as_ref().or(ff.regular.as_ref())
            } else {
                ff.regular.as_ref().or(ff.bold.as_ref())
            }
        })
    }

    pub fn has_font(&self, style: FontStyle) -> bool {
        self.fonts
            .get(&style)
            .map(|ff| ff.regular.is_some() || ff.bold.is_some())
            .unwrap_or(false)
    }

    /// Apply all located fonts to an egui context.
    pub fn apply_to_context(&self, ctx: &egui::Context) {
        let mut defs = egui::FontDefinitions::default();

        for style in FontStyle::all() {
            if let Some(data) = self.font_data(*style, false) {
                let family_name = style_family_name(*style);
                defs.font_data.insert(
                    family_name.to_string(),
                    FontData::from_owned(data.clone()),
                );
            }
        }

        ctx.set_fonts(defs);
    }

    /// Build an egui FontId for the given style/size/weight using the font family name.
    pub fn font_id(&self, style: FontStyle, size: f32, _bold: bool) -> egui::FontId {
        let family = egui::FontFamily::Name(style_family_name(style).into());
        egui::FontId {
            size,
            family,
        }
    }
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Map a FontStyle to an egui font family name.
fn style_family_name(style: FontStyle) -> &'static str {
    match style {
        FontStyle::Terminal => "JetBrains Mono",
        FontStyle::ClassicMonospace => "DejaVu Sans Mono",
        FontStyle::BoldMonospace => "DejaVu Sans Mono",
        FontStyle::RetroTerminal => "Liberation Mono",
        FontStyle::MatrixStyle => "JetBrains Mono",
        FontStyle::PixelStyle => "DejaVu Sans Mono",
        FontStyle::Minimal => "Liberation Mono",
        FontStyle::ThinMonospace => "JetBrains Mono",
        FontStyle::RoundedMonospace => "DejaVu Sans Mono",
        FontStyle::Serif => "DejaVu Serif",
        FontStyle::SansSerif => "DejaVu Sans",
        FontStyle::Condensed => "DejaVu Sans Condensed",
        FontStyle::Futuristic => "JetBrains Mono",
    }
}

/// Candidate system font paths for a style (Linux).
fn font_candidates(style: FontStyle) -> Vec<&'static str> {
    let mono_regular = [
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFontMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    ];
    let mono_bold = [
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFontMono-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf",
        "/usr/share/fonts/liberation/LiberationMono-Bold.ttf",
    ];
    let serif = [
        "/usr/share/fonts/TTF/DejaVuSerif.ttf",
        "/usr/share/fonts/liberation/LiberationSerif-Regular.ttf",
    ];
    let sans = [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
    ];
    let condensed = [
        "/usr/share/fonts/TTF/DejaVuSansCondensed.ttf",
    ];

    match style {
        FontStyle::Terminal => mono_regular.to_vec(),
        FontStyle::ClassicMonospace => mono_regular.to_vec(),
        FontStyle::BoldMonospace => mono_bold.to_vec(),
        FontStyle::RetroTerminal => mono_regular.to_vec(),
        FontStyle::MatrixStyle => mono_regular.to_vec(),
        FontStyle::PixelStyle => mono_regular.to_vec(),
        FontStyle::Minimal => mono_regular.to_vec(),
        FontStyle::ThinMonospace => mono_regular.to_vec(),
        FontStyle::RoundedMonospace => mono_regular.to_vec(),
        FontStyle::Serif => serif.to_vec(),
        FontStyle::SansSerif => sans.to_vec(),
        FontStyle::Condensed => condensed.to_vec(),
        FontStyle::Futuristic => mono_regular.to_vec(),
    }
}

/// Preview text rendered as egui widgets for a font style using the given alphabet.
pub fn font_preview_labels(
    style: FontStyle,
    alphabet: &str,
    size: f32,
    bold: bool,
    manager: &FontManager,
) -> Vec<egui::TextStyle> {
    // We return text styles; the GUI paints labels with them.
    let _ = (manager, style, size, bold, alphabet);
    vec![]
}

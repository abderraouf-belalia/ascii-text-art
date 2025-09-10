//! Rust ASCII Art - Generate beautiful ASCII art logos with gradient colors
//!
//! This library provides functionality to create stunning ASCII art logos with colorful gradients.
//! It supports two rendering modes: traditional ASCII art and filled block characters.

pub mod palettes;
pub mod gradient;
pub mod renderer;
pub mod utils;
pub mod fonts;

pub use palettes::{Palette, PaletteName, resolve_palette, get_palette_names, get_palette_preview};
pub use gradient::{GradientDirection, create_gradient};
pub use renderer::{render_ascii, render_filled};
pub use renderer::filled::render_filled_with_shadow;
pub use renderer::filled::ShadowStyle;
pub use utils::{colors::RgbColor, terminal::should_use_color};

use anyhow::Result;

/// Default palette name
pub const DEFAULT_PALETTE: &str = "grad-blue";

/// Default font for ASCII rendering
pub const DEFAULT_FONT: &str = "standard";

/// Options for ASCII art rendering
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Color palette to use (name or custom colors)
    pub palette: Option<PaletteName>,
    /// Custom colors (overrides palette if provided)
    pub custom_colors: Option<Vec<RgbColor>>,
    /// Font name for figlet
    pub font: String,
    /// Gradient direction
    pub direction: GradientDirection,
    /// Whether to reverse the gradient
    pub reverse_gradient: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            palette: Some(DEFAULT_PALETTE.to_string()),
            custom_colors: None,
            font: DEFAULT_FONT.to_string(),
            direction: GradientDirection::Vertical,
            reverse_gradient: false,
        }
    }
}

/// Options for filled block character rendering
#[derive(Debug, Clone)]
pub struct FilledOptions {
    /// Color palette to use (name or custom colors)
    pub palette: Option<PaletteName>,
    /// Custom colors (overrides palette if provided)
    pub custom_colors: Option<Vec<RgbColor>>,
    /// Block font style
    pub font: String,
    /// Letter spacing (spaces between characters)
    pub letter_spacing: usize,
    /// Gradient direction
    pub direction: GradientDirection,
    /// Whether to reverse the gradient
    pub reverse_gradient: bool,
    /// Shadow style for filled mode
    pub shadow_style: ShadowStyle,
    /// Shadow offset X (pixels/characters)
    pub shadow_offset_x: i32,
    /// Shadow offset Y (pixels/characters)
    pub shadow_offset_y: i32,
    /// Shadow opacity (0.0 to 1.0)
    pub shadow_opacity: f32,
}

impl Default for FilledOptions {
    fn default() -> Self {
        Self {
            palette: Some(DEFAULT_PALETTE.to_string()),
            custom_colors: None,
            font: "block".to_string(),
            letter_spacing: 1,
            direction: GradientDirection::Vertical,
            reverse_gradient: false,
            shadow_style: ShadowStyle::None,
            shadow_offset_x: 2,
            shadow_offset_y: 1,
            shadow_opacity: 0.5,
        }
    }
}

/// Render ASCII art with gradient colors
///
/// # Arguments
/// * `text` - Text to render
/// * `options` - Rendering options
///
/// # Returns
/// * `Result<String>` - Colored ASCII art string
///
/// # Example
/// ```
/// use rust_ascii_art::{render, RenderOptions};
///
/// let result = render("HELLO", &RenderOptions::default()).unwrap();
/// println!("{}", result);
/// ```
pub fn render(text: &str, options: &RenderOptions) -> Result<String> {
    let colors = resolve_colors(options)?;
    render_ascii(text, &colors, &options.font, options.direction)
}

/// Render filled block characters (outputs directly to stdout)
///
/// # Arguments
/// * `text` - Text to render
/// * `options` - Rendering options
///
/// # Example
/// ```no_run
/// use rust_ascii_art::{render_filled_blocks, FilledOptions};
///
/// render_filled_blocks("HELLO", &FilledOptions::default()).unwrap();
/// ```
pub fn render_filled_blocks(text: &str, options: &FilledOptions) -> Result<()> {
    let colors = resolve_filled_colors(options)?;
    render_filled_with_shadow(
        text, 
        &colors, 
        &options.font, 
        options.letter_spacing, 
        options.direction,
        options.shadow_style.clone(),
        options.shadow_offset_x,
        options.shadow_offset_y,
        options.shadow_opacity,
    )
}

/// Helper function to resolve colors from options
fn resolve_colors(options: &RenderOptions) -> Result<Vec<RgbColor>> {
    if let Some(ref custom_colors) = options.custom_colors {
        let mut colors = custom_colors.clone();
        if options.reverse_gradient {
            colors.reverse();
        }
        return Ok(colors);
    }

    let default_palette = DEFAULT_PALETTE.to_string();
    let palette_name = options.palette.as_ref().unwrap_or(&default_palette);
    let mut colors = resolve_palette(palette_name)?;
    if options.reverse_gradient {
        colors.reverse();
    }
    Ok(colors)
}

/// Helper function to resolve colors for filled rendering
fn resolve_filled_colors(options: &FilledOptions) -> Result<Vec<RgbColor>> {
    if let Some(ref custom_colors) = options.custom_colors {
        let mut colors = custom_colors.clone();
        if options.reverse_gradient {
            colors.reverse();
        }
        return Ok(colors);
    }

    let default_palette = DEFAULT_PALETTE.to_string();
    let palette_name = options.palette.as_ref().unwrap_or(&default_palette);
    let mut colors = resolve_palette(palette_name)?;
    if options.reverse_gradient {
        colors.reverse();
    }
    Ok(colors)
}
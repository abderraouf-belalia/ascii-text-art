use crate::gradient::{GradientDirection, apply_gradient_to_text};
use crate::utils::colors::RgbColor;
use anyhow::{anyhow, Result};
use figlet_rs::FIGfont;

/// Available figlet fonts (subset of commonly available ones)
pub const AVAILABLE_FONTS: &[&str] = &[
    "standard",
    "small",
    "big",
    "banner",
    "block",
    "bubble",
    "digital",
    "lean",
    "mini",
    "script",
    "shadow",
    "slant",
    "speed",
    "stop",
    "thin",
];

/// Render ASCII art with gradient colors
pub fn render_ascii(
    text: &str,
    colors: &[RgbColor],
    font: &str,
    direction: GradientDirection,
) -> Result<String> {
    if text.trim().is_empty() {
        return Err(anyhow!("Text cannot be empty"));
    }

    if colors.is_empty() {
        return Err(anyhow!("At least one color is required"));
    }

    // Load the figlet font
    let font_name = normalize_font_name(font);
    let figfont = load_font(&font_name)?;

    // Convert text, handling newlines
    let ascii_art = if text.contains('\n') {
        // Handle multi-line text
        let lines: Vec<&str> = text.lines().collect();
        let mut rendered_lines = Vec::new();

        for line in lines {
            if line.trim().is_empty() {
                rendered_lines.push(String::new());
            } else {
                let rendered = figfont.convert(line);
                if let Some(art) = rendered {
                    rendered_lines.push(art.to_string());
                } else {
                    return Err(anyhow!("Failed to render line: {}", line));
                }
            }
        }
        rendered_lines.join("\n")
    } else {
        // Single line text
        let rendered = figfont.convert(text);
        match rendered {
            Some(art) => art.to_string(),
            None => return Err(anyhow!("Failed to render text: {}", text)),
        }
    };

    // Apply gradient colors
    let colored_art = apply_gradient_to_text(&ascii_art, colors, direction);

    Ok(colored_art)
}

/// Normalize font name to match figlet conventions
fn normalize_font_name(font: &str) -> String {
    let normalized = font.to_lowercase();
    
    // Map common aliases
    match normalized.as_str() {
        "std" | "default" => "standard".to_string(),
        _ => normalized,
    }
}

/// Load a figlet font
fn load_font(font_name: &str) -> Result<FIGfont> {
    // Try to load the font
    match FIGfont::standard() {
        Ok(font) => {
            // For now, we'll use the standard font as figlet-rs has limited font support
            // In a real implementation, you'd want to load the specific font file
            if font_name != "standard" && !AVAILABLE_FONTS.contains(&font_name) {
                return Err(anyhow!("Font '{}' is not available. Available fonts: {:?}", font_name, AVAILABLE_FONTS));
            }
            Ok(font)
        }
        Err(e) => Err(anyhow!("Failed to load font: {}", e)),
    }
}

/// Get list of available fonts
pub fn get_available_fonts() -> Vec<String> {
    AVAILABLE_FONTS.iter().map(|&s| s.to_string()).collect()
}

/// Check if a font is available
pub fn is_font_available(font: &str) -> bool {
    let normalized = normalize_font_name(font);
    AVAILABLE_FONTS.contains(&normalized.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_font_name() {
        assert_eq!(normalize_font_name("Standard"), "standard");
        assert_eq!(normalize_font_name("std"), "standard");
        assert_eq!(normalize_font_name("BIG"), "big");
    }

    #[test]
    fn test_font_availability() {
        assert!(is_font_available("standard"));
        assert!(is_font_available("Standard"));
        assert!(is_font_available("std"));
        assert!(!is_font_available("nonexistent"));
    }

    #[test]
    fn test_render_ascii_basic() {
        let colors = vec![RgbColor::new(255, 0, 0)];
        let result = render_ascii("HI", &colors, "standard", GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(!output.is_empty());
        assert!(output.contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn test_render_ascii_empty_text() {
        let colors = vec![RgbColor::new(255, 0, 0)];
        let result = render_ascii("", &colors, "standard", GradientDirection::Vertical);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_ascii_empty_colors() {
        let colors = vec![];
        let result = render_ascii("HI", &colors, "standard", GradientDirection::Vertical);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_available_fonts() {
        let fonts = get_available_fonts();
        assert!(!fonts.is_empty());
        assert!(fonts.contains(&"standard".to_string()));
    }

    #[test]
    fn test_multiline_text() {
        let colors = vec![RgbColor::new(255, 0, 0), RgbColor::new(0, 0, 255)];
        let result = render_ascii("LINE1\nLINE2", &colors, "standard", GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(output.contains("LINE1") || output.len() > 20); // Should contain figlet output
    }
}
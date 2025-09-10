use std::fmt;
use serde::{Deserialize, Serialize};

/// RGB color representation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    /// Create a new RGB color
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Create RGB color from hex string (e.g., "#ff0000" or "ff0000")
    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let hex = hex.trim_start_matches('#');
        
        if hex.len() != 6 {
            return Err(format!("Invalid hex color length: {}", hex));
        }

        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| format!("Invalid hex color: {}", hex))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| format!("Invalid hex color: {}", hex))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| format!("Invalid hex color: {}", hex))?;

        Ok(Self::new(r, g, b))
    }

    /// Convert to hex string
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Convert to ANSI 256-color code (approximation)
    pub fn to_ansi_256(&self) -> u8 {
        // Convert RGB to 256-color palette
        // This is a simplified mapping
        if self.r == self.g && self.g == self.b {
            // Grayscale
            if self.r < 8 {
                16
            } else if self.r > 248 {
                231
            } else {
                232 + (self.r - 8) / 10
            }
        } else {
            // Color cube (6x6x6)
            let r = (self.r as f32 / 255.0 * 5.0).round() as u8;
            let g = (self.g as f32 / 255.0 * 5.0).round() as u8;
            let b = (self.b as f32 / 255.0 * 5.0).round() as u8;
            16 + 36 * r + 6 * g + b
        }
    }

    /// Generate ANSI escape sequence for foreground color
    pub fn to_ansi_fg(&self) -> String {
        format!("\x1b[38;2;{};{};{}m", self.r, self.g, self.b)
    }

    /// Generate ANSI escape sequence for background color
    pub fn to_ansi_bg(&self) -> String {
        format!("\x1b[48;2;{};{};{}m", self.r, self.g, self.b)
    }

    /// Interpolate between two colors
    pub fn interpolate(&self, other: &RgbColor, t: f32) -> RgbColor {
        let t = t.clamp(0.0, 1.0);
        let r = (self.r as f32 * (1.0 - t) + other.r as f32 * t) as u8;
        let g = (self.g as f32 * (1.0 - t) + other.g as f32 * t) as u8;
        let b = (self.b as f32 * (1.0 - t) + other.b as f32 * t) as u8;
        RgbColor::new(r, g, b)
    }

    /// Darken the color by a factor (0.0 = black, 1.0 = unchanged)
    pub fn darken(&self, factor: f32) -> RgbColor {
        let factor = factor.clamp(0.0, 1.0);
        let r = (self.r as f32 * factor) as u8;
        let g = (self.g as f32 * factor) as u8;
        let b = (self.b as f32 * factor) as u8;
        RgbColor::new(r, g, b)
    }

    /// Lighten the color by a factor (0.0 = unchanged, 1.0 = white)
    pub fn lighten(&self, factor: f32) -> RgbColor {
        let factor = factor.clamp(0.0, 1.0);
        let r = (self.r as f32 + (255.0 - self.r as f32) * factor) as u8;
        let g = (self.g as f32 + (255.0 - self.g as f32) * factor) as u8;
        let b = (self.b as f32 + (255.0 - self.b as f32) * factor) as u8;
        RgbColor::new(r, g, b)
    }
}

impl fmt::Display for RgbColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RGB({}, {}, {})", self.r, self.g, self.b)
    }
}

impl From<(u8, u8, u8)> for RgbColor {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self::new(r, g, b)
    }
}

/// ANSI reset sequence
pub const ANSI_RESET: &str = "\x1b[0m";

/// Helper function to create a gradient between multiple colors
pub fn create_color_gradient(colors: &[RgbColor], steps: usize) -> Vec<RgbColor> {
    if colors.is_empty() {
        return vec![];
    }
    
    if colors.len() == 1 {
        return vec![colors[0]; steps];
    }
    
    let mut gradient = Vec::with_capacity(steps);
    let segments = colors.len() - 1;
    let steps_per_segment = (steps - 1) as f32 / segments as f32;
    
    for i in 0..steps {
        let position = i as f32;
        let segment = (position / steps_per_segment) as usize;
        let segment = segment.min(segments - 1);
        
        let local_t = (position - segment as f32 * steps_per_segment) / steps_per_segment;
        let color = colors[segment].interpolate(&colors[segment + 1], local_t);
        gradient.push(color);
    }
    
    gradient
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_color_creation() {
        let color = RgbColor::new(255, 128, 64);
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 128);
        assert_eq!(color.b, 64);
    }

    #[test]
    fn test_hex_parsing() {
        let color = RgbColor::from_hex("#ff8040").unwrap();
        assert_eq!(color, RgbColor::new(255, 128, 64));
        
        let color2 = RgbColor::from_hex("ff8040").unwrap();
        assert_eq!(color2, RgbColor::new(255, 128, 64));
    }

    #[test]
    fn test_hex_conversion() {
        let color = RgbColor::new(255, 128, 64);
        assert_eq!(color.to_hex(), "#ff8040");
    }

    #[test]
    fn test_interpolation() {
        let red = RgbColor::new(255, 0, 0);
        let blue = RgbColor::new(0, 0, 255);
        let purple = red.interpolate(&blue, 0.5);
        assert_eq!(purple, RgbColor::new(127, 0, 127));
    }

    #[test]
    fn test_gradient_creation() {
        let colors = vec![
            RgbColor::new(255, 0, 0),
            RgbColor::new(0, 255, 0),
            RgbColor::new(0, 0, 255),
        ];
        let gradient = create_color_gradient(&colors, 5);
        assert_eq!(gradient.len(), 5);
        assert_eq!(gradient[0], colors[0]);
        assert_eq!(gradient[4], colors[2]);
    }
}
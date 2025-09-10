use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::{anyhow, Result};

/// CFonts font definition structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CFontData {
    pub name: String,
    pub version: String,
    pub homepage: String,
    pub colors: u8,
    pub lines: u8,
    pub buffer: Vec<String>,
    pub letterspace: Vec<String>,
    pub letterspace_size: u8,
    pub chars: HashMap<String, Vec<String>>,
}

impl CFontData {
    /// Load font data from embedded JSON
    pub fn load_embedded(font_name: &str) -> Result<Self> {
        let json_data = match font_name {
            "block" => include_str!("block.json"),
            "chrome" => include_str!("chrome.json"),
            "shade" => include_str!("shade.json"),
            "simple" => include_str!("simple.json"),
            "grid" => include_str!("grid.json"),
            _ => return Err(anyhow!("Font '{}' not found", font_name)),
        };

        let font_data: CFontData = serde_json::from_str(json_data)
            .map_err(|e| anyhow!("Failed to parse font {}: {}", font_name, e))?;

        Ok(font_data)
    }

    /// Get character definition for a given character
    pub fn get_char(&self, ch: char) -> Option<&Vec<String>> {
        // Try uppercase first (most common)
        if let Some(lines) = self.chars.get(&ch.to_uppercase().to_string()) {
            return Some(lines);
        }

        // Try the character as-is
        if let Some(lines) = self.chars.get(&ch.to_string()) {
            return Some(lines);
        }

        // Try space for unknown characters
        self.chars.get(" ")
    }

    /// Get available character set
    pub fn get_available_chars(&self) -> Vec<String> {
        self.chars.keys().cloned().collect()
    }
}

/// Available cfonts font names
pub const AVAILABLE_CFONTS: &[&str] = &["block", "chrome", "shade", "simple", "grid"];

/// Check if a cfont is available
pub fn is_cfont_available(font_name: &str) -> bool {
    AVAILABLE_CFONTS.contains(&font_name)
}

/// List all available cfonts
pub fn list_available_cfonts() -> Vec<String> {
    AVAILABLE_CFONTS.iter().map(|&s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_block_font() {
        let font = CFontData::load_embedded("block").unwrap();
        assert_eq!(font.name, "block");
        assert_eq!(font.colors, 2);
        assert_eq!(font.lines, 6);
        assert!(font.chars.contains_key("A"));
    }

    #[test]
    fn test_load_chrome_font() {
        let font = CFontData::load_embedded("chrome").unwrap();
        assert_eq!(font.name, "chrome");
        assert_eq!(font.colors, 3);
        assert_eq!(font.lines, 3);
        assert!(font.chars.contains_key("A"));
    }

    #[test]
    fn test_get_char() {
        let font = CFontData::load_embedded("block").unwrap();
        
        // Test uppercase
        let char_a = font.get_char('A').unwrap();
        assert_eq!(char_a.len(), 6); // 6 lines for block font
        
        // Test lowercase (should convert to uppercase)
        let char_a_lower = font.get_char('a').unwrap();
        assert_eq!(char_a, char_a_lower);
    }

    #[test]
    fn test_invalid_font() {
        let result = CFontData::load_embedded("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_cfont_availability() {
        assert!(is_cfont_available("block"));
        assert!(is_cfont_available("chrome"));
        assert!(!is_cfont_available("nonexistent"));
    }
}
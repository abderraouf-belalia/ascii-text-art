use crate::utils::colors::RgbColor;
use anyhow::{anyhow, Result};
use std::collections::HashMap;

/// Type alias for palette names
pub type PaletteName = String;

/// Color palette definition
#[derive(Debug, Clone)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<RgbColor>,
}

impl Palette {
    pub fn new(name: &str, hex_colors: &[&str]) -> Result<Self> {
        let mut colors = Vec::new();
        for hex in hex_colors {
            colors.push(RgbColor::from_hex(hex).map_err(|e| anyhow!(e))?);
        }
        Ok(Self {
            name: name.to_string(),
            colors,
        })
    }

    /// Get a preview string of the palette colors
    pub fn preview(&self) -> String {
        self.colors
            .iter()
            .map(|c| c.to_hex())
            .collect::<Vec<_>>()
            .join(" → ")
    }
}

/// Lazy static palette collection
pub struct Palettes {
    palettes: HashMap<String, Palette>,
}

impl Palettes {
    pub fn new() -> Result<Self> {
        let mut palettes = HashMap::new();

        // Define all palettes matching oh-my-logo
        let palette_definitions = [
            ("grad-blue", vec!["#4ea8ff", "#7f88ff"]),
            ("sunset", vec!["#ff9966", "#ff5e62", "#ffa34e"]),
            ("dawn", vec!["#00c6ff", "#0072ff"]),
            ("nebula", vec!["#654ea3", "#eaafc8"]),
            ("mono", vec!["#f07178", "#f07178"]),
            ("ocean", vec!["#667eea", "#764ba2"]),
            ("fire", vec!["#ff0844", "#ffb199"]),
            ("forest", vec!["#134e5e", "#71b280"]),
            ("gold", vec!["#f7971e", "#ffd200"]),
            ("purple", vec!["#667db6", "#0082c8", "#0078ff"]),
            ("mint", vec!["#00d2ff", "#3a7bd5"]),
            ("coral", vec!["#ff9a9e", "#fecfef"]),
            ("matrix", vec!["#00ff41", "#008f11"]),
        ];

        for (name, hex_colors) in palette_definitions {
            let palette = Palette::new(name, &hex_colors)?;
            palettes.insert(name.to_string(), palette);
        }

        Ok(Self { palettes })
    }

    pub fn get(&self, name: &str) -> Option<&Palette> {
        self.palettes.get(name)
    }

    pub fn get_colors(&self, name: &str) -> Option<Vec<RgbColor>> {
        self.palettes.get(name).map(|p| p.colors.clone())
    }

    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.palettes.keys().cloned().collect();
        names.sort();
        names
    }

    pub fn all(&self) -> &HashMap<String, Palette> {
        &self.palettes
    }
}

impl Default for Palettes {
    fn default() -> Self {
        Self::new().expect("Failed to create default palettes")
    }
}

lazy_static::lazy_static! {
    /// Global palette instance
    pub static ref PALETTES: Palettes = Palettes::default();
}

/// Resolve a palette name to RGB colors
pub fn resolve_palette(name: &str) -> Result<Vec<RgbColor>> {
    PALETTES
        .get_colors(name)
        .ok_or_else(|| anyhow!("Unknown palette: {}", name))
}

/// Get all available palette names
pub fn get_palette_names() -> Vec<String> {
    PALETTES.names()
}

/// Get the default palette colors
pub fn get_default_palette() -> Vec<RgbColor> {
    resolve_palette("grad-blue").expect("Default palette should always exist")
}

/// Get a preview string for a palette
pub fn get_palette_preview(name: &str) -> Result<String> {
    PALETTES
        .get(name)
        .map(|p| p.preview())
        .ok_or_else(|| anyhow!("Unknown palette: {}", name))
}

/// Check if a palette exists
pub fn palette_exists(name: &str) -> bool {
    PALETTES.get(name).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palette_creation() {
        let palette = Palette::new("test", &["#ff0000", "#00ff00", "#0000ff"]).unwrap();
        assert_eq!(palette.name, "test");
        assert_eq!(palette.colors.len(), 3);
        assert_eq!(palette.colors[0], RgbColor::new(255, 0, 0));
    }

    #[test]
    fn test_palettes_loading() {
        let palettes = Palettes::new().unwrap();
        assert!(palettes.get("sunset").is_some());
        assert!(palettes.get("nonexistent").is_none());
        
        let names = palettes.names();
        assert!(names.contains(&"sunset".to_string()));
        assert!(names.len() >= 13); // Should have at least 13 palettes
    }

    #[test]
    fn test_resolve_palette() {
        let colors = resolve_palette("sunset").unwrap();
        assert_eq!(colors.len(), 3);
        
        let invalid = resolve_palette("invalid");
        assert!(invalid.is_err());
    }

    #[test]
    fn test_palette_preview() {
        let preview = get_palette_preview("grad-blue").unwrap();
        assert!(preview.contains("#4ea8ff"));
        assert!(preview.contains("→"));
    }
}
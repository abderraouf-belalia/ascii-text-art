use crate::fonts::{CFontData, is_cfont_available};
use crate::utils::colors::RgbColor;
use crate::gradient::{apply_gradient_to_text, GradientDirection};
use anyhow::{anyhow, Result};
use regex::Regex;

/// CFonts-compatible filled block renderer
pub struct CFontsRenderer {
    font_data: CFontData,
    letter_spacing: usize,
}

impl CFontsRenderer {
    /// Create a new CFonts renderer
    pub fn new(font_name: &str, letter_spacing: usize) -> Result<Self> {
        if !is_cfont_available(font_name) {
            return Err(anyhow!("Font '{}' is not available", font_name));
        }

        let font_data = CFontData::load_embedded(font_name)?;

        Ok(Self {
            font_data,
            letter_spacing,
        })
    }

    /// Render text using the loaded font
    pub fn render(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        if text.trim().is_empty() {
            return Err(anyhow!("Text cannot be empty"));
        }

        if colors.is_empty() {
            return Err(anyhow!("At least one color is required"));
        }

        // Split text into lines
        let lines: Vec<&str> = text.lines().collect();
        let mut output_lines = Vec::new();

        for line in lines {
            if line.trim().is_empty() {
                // Add empty lines with proper height
                for _ in 0..self.font_data.lines {
                    output_lines.push(String::new());
                }
            } else {
                let rendered_line = self.render_line_uncolored(line)?;
                output_lines.extend(rendered_line);
            }
        }

        // Apply gradient to the entire rendered text
        let plain_text = output_lines.join("\n");
        let colored_text = apply_gradient_to_text(&plain_text, colors, direction);

        Ok(colored_text)
    }

    /// Render a single line of text without colors
    fn render_line_uncolored(&self, line: &str) -> Result<Vec<String>> {
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            return Ok(vec![String::new(); self.font_data.lines as usize]);
        }

        // Get character data for each character
        let mut char_data = Vec::new();
        for &ch in &chars {
            if let Some(lines) = self.font_data.get_char(ch) {
                char_data.push(lines.clone());
            } else {
                // Use space for unknown characters
                if let Some(space_lines) = self.font_data.get_char(' ') {
                    char_data.push(space_lines.clone());
                } else {
                    // Fallback: create empty lines
                    char_data.push(vec![String::new(); self.font_data.lines as usize]);
                }
            }
        }

        // Combine characters horizontally
        let mut result_lines = vec![String::new(); self.font_data.lines as usize];
        
        for (char_idx, char_lines) in char_data.iter().enumerate() {
            // Add letter spacing (except before first character)
            if char_idx > 0 {
                for (line_idx, result_line) in result_lines.iter_mut().enumerate() {
                    if line_idx < self.font_data.letterspace.len() {
                        result_line.push_str(&self.font_data.letterspace[line_idx].repeat(self.letter_spacing));
                    } else {
                        result_line.push_str(&" ".repeat(self.letter_spacing));
                    }
                }
            }

            // Add character lines
            for (line_idx, char_line) in char_lines.iter().enumerate() {
                if line_idx < result_lines.len() {
                    result_lines[line_idx].push_str(char_line);
                }
            }
        }

        // Remove color tags from the result since we'll apply gradient later
        let clean_lines = result_lines.iter().map(|line| {
            let re = Regex::new(r"<c\d+>(.*?)</c\d+>").unwrap();
            re.replace_all(line, "$1").to_string()
        }).collect();

        Ok(clean_lines)
    }

}

/// Render filled blocks using cfonts data
pub fn render_cfonts(
    text: &str,
    colors: &[RgbColor],
    font_name: &str,
    letter_spacing: usize,
    direction: GradientDirection,
) -> Result<String> {
    let renderer = CFontsRenderer::new(font_name, letter_spacing)?;
    renderer.render(text, colors, direction)
}

/// Render filled blocks and print to stdout
pub fn render_cfonts_to_stdout(
    text: &str,
    colors: &[RgbColor],
    font_name: &str,
    letter_spacing: usize,
    direction: GradientDirection,
) -> Result<()> {
    let output = render_cfonts(text, colors, font_name, letter_spacing, direction)?;
    println!("{}", output);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cfonts_renderer_creation() {
        let renderer = CFontsRenderer::new("block", 1);
        assert!(renderer.is_ok());

        let renderer = CFontsRenderer::new("invalid", 1);
        assert!(renderer.is_err());
    }

    #[test]
    fn test_render_single_char() {
        let renderer = CFontsRenderer::new("block", 1).unwrap();
        let colors = vec![RgbColor::new(255, 0, 0)];
        
        let result = renderer.render("A", &colors, GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(!output.is_empty());
        // Should contain block character content
        assert!(output.contains("█"));
    }

    #[test]
    fn test_render_multiple_chars() {
        let renderer = CFontsRenderer::new("chrome", 1).unwrap();
        let colors = vec![RgbColor::new(0, 255, 0)];
        
        let result = renderer.render("AB", &colors, GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(!output.is_empty());
        // Chrome font uses box drawing characters
        assert!(output.contains("╔") || output.contains("╗") || output.contains("╣"));
    }

    #[test]
    fn test_render_empty_text() {
        let renderer = CFontsRenderer::new("block", 1).unwrap();
        let colors = vec![RgbColor::new(255, 0, 0)];
        
        let result = renderer.render("", &colors, GradientDirection::Vertical);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_with_spacing() {
        let renderer = CFontsRenderer::new("block", 3).unwrap();
        let colors = vec![RgbColor::new(255, 0, 0)];
        
        let result = renderer.render("AB", &colors, GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        // Should have extra spacing between characters
        assert!(output.len() > 50); // Rough check for expanded content
    }
}
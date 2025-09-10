use crate::fonts::{CFontData, is_cfont_available};
use crate::utils::colors::RgbColor;
use crate::gradient::create_gradient;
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
    pub fn render(&self, text: &str, colors: &[RgbColor]) -> Result<String> {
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
                let rendered_line = self.render_line(line, colors)?;
                output_lines.extend(rendered_line);
            }
        }

        Ok(output_lines.join("\n"))
    }

    /// Render a single line of text
    fn render_line(&self, line: &str, colors: &[RgbColor]) -> Result<Vec<String>> {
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

        // Apply colors to the result
        let colored_lines = self.apply_colors_to_lines(&result_lines, colors)?;

        Ok(colored_lines)
    }

    /// Apply gradient colors to rendered lines
    fn apply_colors_to_lines(&self, lines: &[String], colors: &[RgbColor]) -> Result<Vec<String>> {
        let gradient = create_gradient(colors, lines.len());
        let mut colored_lines = Vec::new();

        // Create color mapping based on font's color count
        let color_map = self.create_color_map(&gradient)?;

        for (line_idx, line) in lines.iter().enumerate() {
            let base_color = gradient.get(line_idx).unwrap_or(&colors[0]);
            let colored_line = self.process_color_tags(line, base_color, &color_map)?;
            colored_lines.push(colored_line);
        }

        Ok(colored_lines)
    }

    /// Create color mapping for multi-color fonts
    fn create_color_map(&self, gradient: &[RgbColor]) -> Result<Vec<RgbColor>> {
        let color_count = self.font_data.colors as usize;
        let default_color = RgbColor::new(255, 255, 255);
        
        if color_count == 1 {
            // Single color font - use the first gradient color
            Ok(vec![gradient.first().unwrap_or(&default_color).clone()])
        } else {
            // Multi-color font - create variations of the base colors
            let base = gradient.first().unwrap_or(&default_color);
            Ok((0..color_count).map(|i| {
                // Create slight variations for each color layer
                let factor = 1.0 - (i as f32 * 0.2);
                RgbColor::new(
                    (base.r as f32 * factor) as u8,
                    (base.g as f32 * factor) as u8,
                    (base.b as f32 * factor) as u8,
                )
            }).collect())
        }
    }

    /// Process color tags in a line
    fn process_color_tags(&self, line: &str, base_color: &RgbColor, color_map: &[RgbColor]) -> Result<String> {
        let mut result = line.to_string();

        // Remove color tags and apply ANSI colors
        let re = Regex::new(r"<c(\d+)>(.*?)</c\d+>").unwrap();
        
        result = re.replace_all(&result, |caps: &regex::Captures| {
            let color_num: usize = caps[1].parse().unwrap_or(1);
            let content = &caps[2];
            
            // Get color for this layer (c1, c2, c3, etc.)
            let color = if color_num == 0 || color_num > color_map.len() {
                base_color
            } else {
                &color_map[color_num - 1]
            };

            format!("{}{}", color.to_ansi_fg(), content)
        }).to_string();

        // Add reset at the end if there were any color changes
        if line.contains("<c") {
            result.push_str("\x1b[0m");
        }

        Ok(result)
    }
}

/// Render filled blocks using cfonts data
pub fn render_cfonts(
    text: &str,
    colors: &[RgbColor],
    font_name: &str,
    letter_spacing: usize,
) -> Result<String> {
    let renderer = CFontsRenderer::new(font_name, letter_spacing)?;
    renderer.render(text, colors)
}

/// Render filled blocks and print to stdout
pub fn render_cfonts_to_stdout(
    text: &str,
    colors: &[RgbColor],
    font_name: &str,
    letter_spacing: usize,
) -> Result<()> {
    let output = render_cfonts(text, colors, font_name, letter_spacing)?;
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
        
        let result = renderer.render("A", &colors);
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
        
        let result = renderer.render("AB", &colors);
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
        
        let result = renderer.render("", &colors);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_with_spacing() {
        let renderer = CFontsRenderer::new("block", 3).unwrap();
        let colors = vec![RgbColor::new(255, 0, 0)];
        
        let result = renderer.render("AB", &colors);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        // Should have extra spacing between characters
        assert!(output.len() > 50); // Rough check for expanded content
    }
}
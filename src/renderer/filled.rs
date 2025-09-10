use crate::gradient::{apply_gradient_to_text, GradientDirection};
use crate::utils::colors::RgbColor;
use anyhow::{anyhow, Result};

/// Block character styles for filled rendering
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockStyle {
    Block,      // Full blocks ██
    Chrome,     // Box drawing ╦╗║
    Shade,      // Shaded blocks ░▒▓█
    Simple,     // Simple ASCII #*+
    Grid,       // Grid-like ┌┐└┘
}

/// Shadow styles for filled rendering
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShadowStyle {
    None,       // No shadow
    Drop,       // Drop shadow offset behind text
    Inner,      // Inner shadow effect
    Outer,      // Outer glow effect
    Glow,       // Soft glow around text
}

impl std::str::FromStr for BlockStyle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "block" => Ok(BlockStyle::Block),
            "chrome" => Ok(BlockStyle::Chrome),
            "shade" => Ok(BlockStyle::Shade),
            "simple" => Ok(BlockStyle::Simple),
            "grid" => Ok(BlockStyle::Grid),
            _ => Err(format!("Invalid block style: {}", s)),
        }
    }
}

impl std::str::FromStr for ShadowStyle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "none" => Ok(ShadowStyle::None),
            "drop" => Ok(ShadowStyle::Drop),
            "inner" => Ok(ShadowStyle::Inner),
            "outer" => Ok(ShadowStyle::Outer),
            "glow" => Ok(ShadowStyle::Glow),
            _ => Err(format!("Invalid shadow style: {}", s)),
        }
    }
}

impl std::fmt::Display for BlockStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BlockStyle::Block => write!(f, "block"),
            BlockStyle::Chrome => write!(f, "chrome"),
            BlockStyle::Shade => write!(f, "shade"),
            BlockStyle::Simple => write!(f, "simple"),
            BlockStyle::Grid => write!(f, "grid"),
        }
    }
}

impl std::fmt::Display for ShadowStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShadowStyle::None => write!(f, "none"),
            ShadowStyle::Drop => write!(f, "drop"),
            ShadowStyle::Inner => write!(f, "inner"),
            ShadowStyle::Outer => write!(f, "outer"),
            ShadowStyle::Glow => write!(f, "glow"),
        }
    }
}

/// Character patterns for different block styles
const BLOCK_CHARS: &str = "██";
const CHROME_CHARS: &str = "╦╗║╚═╝";
const SHADE_CHARS: &str = "░▒▓█";
const SIMPLE_CHARS: &str = "#*+@";
const GRID_CHARS: &str = "┌┐└┘─│";

/// Filled block renderer
pub struct FilledRenderer {
    style: BlockStyle,
    letter_spacing: usize,
    shadow_style: ShadowStyle,
    shadow_offset_x: i32,
    shadow_offset_y: i32,
    shadow_opacity: f32,
}

impl FilledRenderer {
    pub fn new(style: BlockStyle, letter_spacing: usize) -> Self {
        Self {
            style,
            letter_spacing,
            shadow_style: ShadowStyle::None,
            shadow_offset_x: 2,
            shadow_offset_y: 1,
            shadow_opacity: 0.5,
        }
    }

    pub fn new_with_shadow(
        style: BlockStyle,
        letter_spacing: usize,
        shadow_style: ShadowStyle,
        shadow_offset_x: i32,
        shadow_offset_y: i32,
        shadow_opacity: f32,
    ) -> Self {
        Self {
            style,
            letter_spacing,
            shadow_style,
            shadow_offset_x,
            shadow_offset_y,
            shadow_opacity: shadow_opacity.clamp(0.0, 1.0),
        }
    }

    /// Render text as filled blocks
    pub fn render(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        if text.trim().is_empty() {
            return Err(anyhow!("Text cannot be empty"));
        }

        if colors.is_empty() {
            return Err(anyhow!("At least one color is required"));
        }

        // Create block text representation
        let lines = self.create_block_text(text);
        let plain_text = lines.join("\n");

        // Apply shadow if needed
        let final_text = if self.shadow_style != ShadowStyle::None {
            self.apply_shadow(&plain_text, colors, direction)?
        } else {
            apply_gradient_to_text(&plain_text, colors, direction)
        };

        Ok(final_text)
    }

    /// Create block text representation
    fn create_block_text(&self, text: &str) -> Vec<String> {
        let chars = self.get_block_chars();
        let mut lines = Vec::new();

        // Create a simple 5x7 representation for each character
        for _ in 0..7 {
            let mut line = String::new();
            for (i, ch) in text.chars().enumerate() {
                if i > 0 {
                    line.push_str(&" ".repeat(self.letter_spacing));
                }
                line.push_str(&self.char_to_blocks(ch, chars));
            }
            lines.push(line);
        }

        lines
    }

    /// Convert a character to block representation
    fn char_to_blocks(&self, ch: char, block_chars: &str) -> String {
        let main_char = block_chars.chars().next().unwrap_or('█');
        
        // Simple character mapping - in a real implementation, 
        // this would use proper font data
        match ch.to_ascii_uppercase() {
            'A' => format!("{}{}{}", main_char, main_char, main_char),
            'B' => format!("{}{}{}", main_char, main_char, main_char),
            'C' => format!("{}{} ", main_char, main_char),
            'D' => format!("{}{}{}", main_char, main_char, main_char),
            'E' => format!("{}{} ", main_char, main_char),
            'F' => format!("{}{} ", main_char, main_char),
            'G' => format!("{}{}{}", main_char, main_char, main_char),
            'H' => format!("{} {}", main_char, main_char),
            'I' => format!(" {} ", main_char),
            'J' => format!("  {}", main_char),
            'K' => format!("{} {}", main_char, main_char),
            'L' => format!("{}  ", main_char),
            'M' => format!("{}{}{}", main_char, main_char, main_char),
            'N' => format!("{} {}", main_char, main_char),
            'O' => format!("{}{}{}", main_char, main_char, main_char),
            'P' => format!("{}{} ", main_char, main_char),
            'Q' => format!("{}{}{}", main_char, main_char, main_char),
            'R' => format!("{}{}{}", main_char, main_char, main_char),
            'S' => format!("{}{}{}", main_char, main_char, main_char),
            'T' => format!(" {} ", main_char),
            'U' => format!("{} {}", main_char, main_char),
            'V' => format!("{} {}", main_char, main_char),
            'W' => format!("{}{}{}", main_char, main_char, main_char),
            'X' => format!("{} {}", main_char, main_char),
            'Y' => format!(" {} ", main_char),
            'Z' => format!("{}{}{}", main_char, main_char, main_char),
            ' ' => "   ".to_string(),
            _ => format!("{}{}{}", main_char, main_char, main_char),
        }
    }

    /// Get characters for the current block style
    fn get_block_chars(&self) -> &'static str {
        match self.style {
            BlockStyle::Block => BLOCK_CHARS,
            BlockStyle::Chrome => CHROME_CHARS,
            BlockStyle::Shade => SHADE_CHARS,
            BlockStyle::Simple => SIMPLE_CHARS,
            BlockStyle::Grid => GRID_CHARS,
        }
    }

    /// Apply shadow effects to the text
    fn apply_shadow(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        match self.shadow_style {
            ShadowStyle::None => Ok(apply_gradient_to_text(text, colors, direction)),
            ShadowStyle::Drop => self.apply_drop_shadow(text, colors, direction),
            ShadowStyle::Inner => self.apply_inner_shadow(text, colors, direction),
            ShadowStyle::Outer => self.apply_outer_shadow(text, colors, direction),
            ShadowStyle::Glow => self.apply_glow_shadow(text, colors, direction),
        }
    }

    /// Apply drop shadow effect
    fn apply_drop_shadow(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        let lines: Vec<&str> = text.lines().collect();
        if lines.is_empty() {
            return Ok(String::new());
        }

        // Create shadow color (darker version of the first color)
        let _shadow_color = colors[0].darken(1.0 - self.shadow_opacity);
        
        // Calculate dimensions for the combined output
        let max_width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
        let height = lines.len();
        let shadow_width = max_width + self.shadow_offset_x.abs() as usize;
        let shadow_height = height + self.shadow_offset_y.abs() as usize;

        // Create shadow layer
        let mut result_lines = vec![vec![' '; shadow_width]; shadow_height];
        
        // Place shadow
        let shadow_start_x = if self.shadow_offset_x >= 0 { self.shadow_offset_x as usize } else { 0 };
        let shadow_start_y = if self.shadow_offset_y >= 0 { self.shadow_offset_y as usize } else { 0 };
        
        for (line_idx, line) in lines.iter().enumerate() {
            let y = shadow_start_y + line_idx;
            if y < shadow_height {
                for (char_idx, ch) in line.chars().enumerate() {
                    let x = shadow_start_x + char_idx;
                    if x < shadow_width && !ch.is_whitespace() {
                        result_lines[y][x] = '▓'; // Use a shadow character
                    }
                }
            }
        }

        // Place main text
        let text_start_x = if self.shadow_offset_x < 0 { (-self.shadow_offset_x) as usize } else { 0 };
        let text_start_y = if self.shadow_offset_y < 0 { (-self.shadow_offset_y) as usize } else { 0 };
        
        for (line_idx, line) in lines.iter().enumerate() {
            let y = text_start_y + line_idx;
            if y < shadow_height {
                for (char_idx, ch) in line.chars().enumerate() {
                    let x = text_start_x + char_idx;
                    if x < shadow_width && !ch.is_whitespace() {
                        result_lines[y][x] = ch;
                    }
                }
            }
        }

        // Convert back to string and apply gradients
        let combined_lines: Vec<String> = result_lines
            .iter()
            .map(|line| line.iter().collect())
            .collect();
        let combined_text = combined_lines.join("\n");
        
        Ok(apply_gradient_to_text(&combined_text, colors, direction))
    }

    /// Apply inner shadow effect
    fn apply_inner_shadow(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        // For inner shadow, we'll darken the edges of characters
        let colored_text = apply_gradient_to_text(text, colors, direction);
        // This is a simplified implementation - a full implementation would modify character edges
        Ok(colored_text)
    }

    /// Apply outer shadow effect (similar to drop shadow but softer)
    fn apply_outer_shadow(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        // Similar to drop shadow but with softer characters
        self.apply_drop_shadow(text, colors, direction)
    }

    /// Apply glow effect
    fn apply_glow_shadow(&self, text: &str, colors: &[RgbColor], direction: GradientDirection) -> Result<String> {
        // For glow, we'll add lighter characters around the text
        let lines: Vec<&str> = text.lines().collect();
        if lines.is_empty() {
            return Ok(String::new());
        }

        // Create glow by expanding the text area with lighter characters
        let max_width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
        let glow_radius = 1;
        let expanded_width = max_width + (glow_radius * 2);
        let expanded_height = lines.len() + (glow_radius * 2);

        let mut result_lines = vec![vec![' '; expanded_width]; expanded_height];
        
        // Place glow effect (lighter characters around main text)
        for (line_idx, line) in lines.iter().enumerate() {
            let base_y = glow_radius + line_idx;
            for (char_idx, ch) in line.chars().enumerate() {
                let base_x = glow_radius + char_idx;
                if !ch.is_whitespace() {
                    // Add glow around character
                    for dy in 0..=2 {
                        for dx in 0..=2 {
                            let y = base_y + dy - 1;
                            let x = base_x + dx - 1;
                            if y < expanded_height && x < expanded_width && result_lines[y][x] == ' ' {
                                if dx == 1 && dy == 1 {
                                    result_lines[y][x] = ch; // Original character
                                } else {
                                    result_lines[y][x] = '░'; // Glow character
                                }
                            }
                        }
                    }
                }
            }
        }

        let combined_lines: Vec<String> = result_lines
            .iter()
            .map(|line| line.iter().collect())
            .collect();
        let combined_text = combined_lines.join("\n");
        
        Ok(apply_gradient_to_text(&combined_text, colors, direction))
    }

}

/// Render filled blocks with the specified options
pub fn render_filled(
    text: &str,
    colors: &[RgbColor],
    style: &str,
    letter_spacing: usize,
    direction: GradientDirection,
) -> Result<()> {
    let block_style: BlockStyle = style.parse()
        .map_err(|e| anyhow!("Invalid block style: {}", e))?;

    let renderer = FilledRenderer::new(block_style, letter_spacing);
    let output = renderer.render(text, colors, direction)?;

    println!("{}", output);
    Ok(())
}

/// Render filled blocks with shadow support
pub fn render_filled_with_shadow(
    text: &str,
    colors: &[RgbColor],
    style: &str,
    letter_spacing: usize,
    direction: GradientDirection,
    shadow_style: ShadowStyle,
    shadow_offset_x: i32,
    shadow_offset_y: i32,
    shadow_opacity: f32,
) -> Result<()> {
    let block_style: BlockStyle = style.parse()
        .map_err(|e| anyhow!("Invalid block style: {}", e))?;

    let renderer = FilledRenderer::new_with_shadow(
        block_style, 
        letter_spacing, 
        shadow_style, 
        shadow_offset_x, 
        shadow_offset_y, 
        shadow_opacity
    );
    let output = renderer.render(text, colors, direction)?;

    println!("{}", output);
    Ok(())
}

/// Render filled blocks and return the string (for library use)
pub fn render_filled_string(
    text: &str,
    colors: &[RgbColor],
    style: &str,
    letter_spacing: usize,
    direction: GradientDirection,
) -> Result<String> {
    let block_style: BlockStyle = style.parse()
        .map_err(|e| anyhow!("Invalid block style: {}", e))?;

    let renderer = FilledRenderer::new(block_style, letter_spacing);
    renderer.render(text, colors, direction)
}

/// Get available block styles
pub fn get_available_styles() -> Vec<String> {
    vec![
        "block".to_string(),
        "chrome".to_string(),
        "shade".to_string(),
        "simple".to_string(),
        "grid".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_style_parsing() {
        assert_eq!("block".parse::<BlockStyle>().unwrap(), BlockStyle::Block);
        assert_eq!("chrome".parse::<BlockStyle>().unwrap(), BlockStyle::Chrome);
        assert_eq!("shade".parse::<BlockStyle>().unwrap(), BlockStyle::Shade);
        assert!("invalid".parse::<BlockStyle>().is_err());
    }

    #[test]
    fn test_filled_renderer_creation() {
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        assert_eq!(renderer.style, BlockStyle::Block);
        assert_eq!(renderer.letter_spacing, 1);
    }

    #[test]
    fn test_char_to_blocks() {
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.char_to_blocks('A', BLOCK_CHARS);
        assert!(result.contains('█'));
    }

    #[test]
    fn test_render_filled_basic() {
        let colors = vec![RgbColor::new(255, 0, 0)];
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.render("A", &colors, GradientDirection::Vertical);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(!output.is_empty());
        assert!(output.contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn test_render_filled_empty_text() {
        let colors = vec![RgbColor::new(255, 0, 0)];
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.render("", &colors, GradientDirection::Vertical);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_filled_empty_colors() {
        let colors = vec![];
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.render("A", &colors, GradientDirection::Vertical);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_available_styles() {
        let styles = get_available_styles();
        assert!(!styles.is_empty());
        assert!(styles.contains(&"block".to_string()));
        assert!(styles.contains(&"chrome".to_string()));
    }
}
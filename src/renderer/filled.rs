use crate::gradient::create_gradient;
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
}

impl FilledRenderer {
    pub fn new(style: BlockStyle, letter_spacing: usize) -> Self {
        Self {
            style,
            letter_spacing,
        }
    }

    /// Render text as filled blocks
    pub fn render(&self, text: &str, colors: &[RgbColor]) -> Result<String> {
        if text.trim().is_empty() {
            return Err(anyhow!("Text cannot be empty"));
        }

        if colors.is_empty() {
            return Err(anyhow!("At least one color is required"));
        }

        // For now, create a simple block representation
        // In a full implementation, this would use a proper font library
        let lines = self.create_block_text(text);
        let colored_text = self.apply_colors(&lines, colors);

        Ok(colored_text)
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

    /// Apply gradient colors to the block text
    fn apply_colors(&self, lines: &[String], colors: &[RgbColor]) -> String {
        if lines.is_empty() {
            return String::new();
        }

        let gradient = create_gradient(colors, lines.len());
        let mut result = Vec::new();

        for (i, line) in lines.iter().enumerate() {
            if line.trim().is_empty() {
                result.push(line.clone());
            } else {
                let color = gradient.get(i).unwrap_or(&colors[0]);
                let colored_line = format!("{}{}\x1b[0m", color.to_ansi_fg(), line);
                result.push(colored_line);
            }
        }

        result.join("\n")
    }
}

/// Render filled blocks with the specified options
pub fn render_filled(
    text: &str,
    colors: &[RgbColor],
    style: &str,
    letter_spacing: usize,
) -> Result<()> {
    let block_style: BlockStyle = style.parse()
        .map_err(|e| anyhow!("Invalid block style: {}", e))?;

    let renderer = FilledRenderer::new(block_style, letter_spacing);
    let output = renderer.render(text, colors)?;

    println!("{}", output);
    Ok(())
}

/// Render filled blocks and return the string (for library use)
pub fn render_filled_string(
    text: &str,
    colors: &[RgbColor],
    style: &str,
    letter_spacing: usize,
) -> Result<String> {
    let block_style: BlockStyle = style.parse()
        .map_err(|e| anyhow!("Invalid block style: {}", e))?;

    let renderer = FilledRenderer::new(block_style, letter_spacing);
    renderer.render(text, colors)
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
        let result = renderer.render("A", &colors);
        assert!(result.is_ok());
        
        let output = result.unwrap();
        assert!(!output.is_empty());
        assert!(output.contains("\x1b[38;2;255;0;0m"));
    }

    #[test]
    fn test_render_filled_empty_text() {
        let colors = vec![RgbColor::new(255, 0, 0)];
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.render("", &colors);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_filled_empty_colors() {
        let colors = vec![];
        let renderer = FilledRenderer::new(BlockStyle::Block, 1);
        let result = renderer.render("A", &colors);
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
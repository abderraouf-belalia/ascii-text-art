use crate::utils::colors::{RgbColor, create_color_gradient};

/// Diagonal direction types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiagonalType {
    NE, // Top-left to bottom-right (Northeast)
    NW, // Top-right to bottom-left (Northwest)
    SE, // Bottom-left to top-right (Southeast)
    SW, // Bottom-right to top-left (Southwest)
}

/// Gradient direction options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientDirection {
    Vertical,
    Horizontal,
    Diagonal,           // Default diagonal (top-left to bottom-right)
    DiagonalNE,        // Top-left to bottom-right (Northeast)
    DiagonalNW,        // Top-right to bottom-left (Northwest) 
    DiagonalSE,        // Bottom-left to top-right (Southeast)
    DiagonalSW,        // Bottom-right to top-left (Southwest)
}

impl std::str::FromStr for GradientDirection {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "vertical" | "v" => Ok(GradientDirection::Vertical),
            "horizontal" | "h" => Ok(GradientDirection::Horizontal),
            "diagonal" | "d" => Ok(GradientDirection::Diagonal),
            "diagonal-ne" | "dne" | "northeast" => Ok(GradientDirection::DiagonalNE),
            "diagonal-nw" | "dnw" | "northwest" => Ok(GradientDirection::DiagonalNW),
            "diagonal-se" | "dse" | "southeast" => Ok(GradientDirection::DiagonalSE),
            "diagonal-sw" | "dsw" | "southwest" => Ok(GradientDirection::DiagonalSW),
            _ => Err(format!("Invalid gradient direction: {}", s)),
        }
    }
}

impl std::fmt::Display for GradientDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GradientDirection::Vertical => write!(f, "vertical"),
            GradientDirection::Horizontal => write!(f, "horizontal"),
            GradientDirection::Diagonal => write!(f, "diagonal"),
            GradientDirection::DiagonalNE => write!(f, "diagonal-ne"),
            GradientDirection::DiagonalNW => write!(f, "diagonal-nw"),
            GradientDirection::DiagonalSE => write!(f, "diagonal-se"),
            GradientDirection::DiagonalSW => write!(f, "diagonal-sw"),
        }
    }
}

/// Create a gradient with the specified number of steps
pub fn create_gradient(colors: &[RgbColor], steps: usize) -> Vec<RgbColor> {
    create_color_gradient(colors, steps)
}

/// Apply gradient colors to ASCII art text
pub fn apply_gradient_to_text(
    text: &str,
    colors: &[RgbColor],
    direction: GradientDirection,
) -> String {
    if colors.is_empty() {
        return text.to_string();
    }

    match direction {
        GradientDirection::Vertical => apply_vertical_gradient(text, colors),
        GradientDirection::Horizontal => apply_horizontal_gradient(text, colors),
        GradientDirection::Diagonal | GradientDirection::DiagonalNE => apply_diagonal_gradient(text, colors, DiagonalType::NE),
        GradientDirection::DiagonalNW => apply_diagonal_gradient(text, colors, DiagonalType::NW),
        GradientDirection::DiagonalSE => apply_diagonal_gradient(text, colors, DiagonalType::SE),
        GradientDirection::DiagonalSW => apply_diagonal_gradient(text, colors, DiagonalType::SW),
    }
}

/// Apply vertical gradient (top to bottom)
fn apply_vertical_gradient(text: &str, colors: &[RgbColor]) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return String::new();
    }

    let gradient = create_gradient(colors, lines.len());
    let mut result = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            result.push(line.to_string());
        } else {
            let color = gradient.get(i).unwrap_or(&colors[0]);
            let colored_line = format!("{}{}\x1b[0m", color.to_ansi_fg(), line);
            result.push(colored_line);
        }
    }

    result.join("\n")
}

/// Apply horizontal gradient (left to right on each line)
fn apply_horizontal_gradient(text: &str, colors: &[RgbColor]) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut result = Vec::new();

    for line in lines {
        if line.trim().is_empty() {
            result.push(line.to_string());
        } else {
            let chars: Vec<char> = line.chars().collect();
            let gradient = create_gradient(colors, chars.len());
            let mut colored_line = String::new();

            for (i, ch) in chars.iter().enumerate() {
                if ch.is_whitespace() {
                    colored_line.push(*ch);
                } else {
                    let color = gradient.get(i).unwrap_or(&colors[0]);
                    colored_line.push_str(&format!("{}{}", color.to_ansi_fg(), ch));
                }
            }
            colored_line.push_str("\x1b[0m");
            result.push(colored_line);
        }
    }

    result.join("\n")
}

/// Apply diagonal gradient
fn apply_diagonal_gradient(text: &str, colors: &[RgbColor], diagonal_type: DiagonalType) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return String::new();
    }

    let mut result = Vec::new();
    let line_count = lines.len();
    
    // Find the maximum line width for consistent normalization
    let max_width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);

    for (line_idx, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            result.push(line.to_string());
        } else {
            let chars: Vec<char> = line.chars().collect();
            let mut colored_line = String::new();

            for (char_idx, ch) in chars.iter().enumerate() {
                if ch.is_whitespace() {
                    colored_line.push(*ch);
                } else {
                    // Calculate diagonal position based on direction using proper normalization
                    let diagonal_position = match diagonal_type {
                        DiagonalType::NE => {
                            // Top-left to bottom-right - normalize by diagonal distance
                            let norm_y = line_idx as f32 / (line_count - 1).max(1) as f32;
                            let norm_x = char_idx as f32 / (max_width - 1).max(1) as f32;
                            (norm_x + norm_y) * 0.5
                        },
                        DiagonalType::NW => {
                            // Top-right to bottom-left
                            let norm_y = line_idx as f32 / (line_count - 1).max(1) as f32;
                            let norm_x = (max_width - 1 - char_idx).max(0) as f32 / (max_width - 1).max(1) as f32;
                            (norm_x + norm_y) * 0.5
                        },
                        DiagonalType::SE => {
                            // Bottom-left to top-right
                            let norm_y = (line_count - 1 - line_idx).max(0) as f32 / (line_count - 1).max(1) as f32;
                            let norm_x = char_idx as f32 / (max_width - 1).max(1) as f32;
                            (norm_x + norm_y) * 0.5
                        },
                        DiagonalType::SW => {
                            // Bottom-right to top-left
                            let norm_y = (line_count - 1 - line_idx).max(0) as f32 / (line_count - 1).max(1) as f32;
                            let norm_x = (max_width - 1 - char_idx).max(0) as f32 / (max_width - 1).max(1) as f32;
                            (norm_x + norm_y) * 0.5
                        },
                    };
                    
                    // Clamp position to [0, 1] and interpolate colors properly
                    let clamped_position = diagonal_position.clamp(0.0, 1.0);
                    let color = interpolate_color_at_position(colors, clamped_position);
                    colored_line.push_str(&format!("{}{}", color.to_ansi_fg(), ch));
                }
            }
            colored_line.push_str("\x1b[0m");
            result.push(colored_line);
        }
    }

    result.join("\n")
}

/// Interpolate color at a specific position (0.0 to 1.0) within the color array
fn interpolate_color_at_position(colors: &[RgbColor], position: f32) -> RgbColor {
    if colors.is_empty() {
        return RgbColor::new(255, 255, 255); // Default white
    }
    
    if colors.len() == 1 {
        return colors[0];
    }
    
    // Handle edge cases
    if position <= 0.0 {
        return colors[0];
    }
    if position >= 1.0 {
        return colors[colors.len() - 1];
    }
    
    // Find the segment and interpolate
    let segment_size = 1.0 / (colors.len() - 1) as f32;
    let segment_index = (position / segment_size).floor() as usize;
    let local_position = (position % segment_size) / segment_size;
    
    // Make sure we don't go out of bounds
    let start_index = segment_index.min(colors.len() - 1);
    let end_index = (segment_index + 1).min(colors.len() - 1);
    
    if start_index == end_index {
        return colors[start_index];
    }
    
    // Linear interpolation between the two colors
    let start_color = colors[start_index];
    let end_color = colors[end_index];
    
    let r = (start_color.r as f32 * (1.0 - local_position) + end_color.r as f32 * local_position) as u8;
    let g = (start_color.g as f32 * (1.0 - local_position) + end_color.g as f32 * local_position) as u8;
    let b = (start_color.b as f32 * (1.0 - local_position) + end_color.b as f32 * local_position) as u8;
    
    RgbColor::new(r, g, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gradient_direction_parsing() {
        assert_eq!("vertical".parse::<GradientDirection>().unwrap(), GradientDirection::Vertical);
        assert_eq!("horizontal".parse::<GradientDirection>().unwrap(), GradientDirection::Horizontal);
        assert_eq!("diagonal".parse::<GradientDirection>().unwrap(), GradientDirection::Diagonal);
        assert_eq!("h".parse::<GradientDirection>().unwrap(), GradientDirection::Horizontal);
        
        // Test new diagonal directions
        assert_eq!("diagonal-ne".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalNE);
        assert_eq!("diagonal-nw".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalNW);
        assert_eq!("diagonal-se".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalSE);
        assert_eq!("diagonal-sw".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalSW);
        assert_eq!("northeast".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalNE);
        assert_eq!("dne".parse::<GradientDirection>().unwrap(), GradientDirection::DiagonalNE);
        
        assert!("invalid".parse::<GradientDirection>().is_err());
    }

    #[test]
    fn test_create_gradient() {
        let colors = vec![
            RgbColor::new(255, 0, 0),
            RgbColor::new(0, 0, 255),
        ];
        let gradient = create_gradient(&colors, 3);
        assert_eq!(gradient.len(), 3);
        assert_eq!(gradient[0], colors[0]);
        assert_eq!(gradient[2], colors[1]);
    }

    #[test]
    fn test_vertical_gradient_application() {
        let colors = vec![RgbColor::new(255, 0, 0), RgbColor::new(0, 0, 255)];
        let text = "Line 1\nLine 2";
        let result = apply_vertical_gradient(text, &colors);
        assert!(result.contains("\x1b[38;2;255;0;0m"));
        assert!(result.contains("Line 1"));
        assert!(result.contains("Line 2"));
    }

    #[test]
    fn test_horizontal_gradient_application() {
        let colors = vec![RgbColor::new(255, 0, 0), RgbColor::new(0, 0, 255)];
        let text = "HELLO";
        let result = apply_horizontal_gradient(text, &colors);
        assert!(result.contains("\x1b[38;2;"));
        assert!(result.contains("H"));
        assert!(result.contains("O"));
    }

    #[test]
    fn test_empty_colors() {
        let colors = vec![];
        let text = "Hello";
        let result = apply_gradient_to_text(text, &colors, GradientDirection::Vertical);
        assert_eq!(result, "Hello");
    }

    #[test]
    fn test_interpolate_color_at_position() {
        let colors = vec![
            RgbColor::new(255, 0, 0),   // Red
            RgbColor::new(0, 255, 0),   // Green
            RgbColor::new(0, 0, 255),   // Blue
        ];
        
        // Test edge cases
        let start_color = interpolate_color_at_position(&colors, 0.0);
        assert_eq!(start_color, colors[0]);
        
        let end_color = interpolate_color_at_position(&colors, 1.0);
        assert_eq!(end_color, colors[2]);
        
        // Test middle interpolation (should be between red and green)
        let mid_color = interpolate_color_at_position(&colors, 0.25);
        assert!(mid_color.r > 0 && mid_color.g > 0 && mid_color.b == 0);
        
        // Test single color
        let single = vec![RgbColor::new(100, 100, 100)];
        let result = interpolate_color_at_position(&single, 0.5);
        assert_eq!(result, single[0]);
    }

    #[test]
    fn test_diagonal_gradient_smooth() {
        let colors = vec![
            RgbColor::new(255, 0, 0),   // Red
            RgbColor::new(0, 0, 255),   // Blue
        ];
        let text = "██\n██";
        let result = apply_diagonal_gradient(text, &colors, DiagonalType::NE);
        // Should contain color codes and not just edge colors
        assert!(result.contains("\x1b[38;2;"));
        assert!(result.len() > text.len());
    }
}
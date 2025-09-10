use std::io::{self, IsTerminal};

/// Terminal color support detection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSupport {
    None,
    Basic,      // 8 colors
    Extended,   // 256 colors
    TrueColor,  // 24-bit RGB
}

/// Options for color output control
#[derive(Debug, Clone)]
pub struct ColorOptions {
    pub force_color: bool,
    pub no_color: bool,
}

impl Default for ColorOptions {
    fn default() -> Self {
        Self {
            force_color: false,
            no_color: false,
        }
    }
}

/// Determine if colors should be used based on environment and options
pub fn should_use_color(options: &ColorOptions) -> bool {
    // Explicit control takes precedence
    if options.no_color {
        return false;
    }
    if options.force_color {
        return true;
    }

    // Check environment variables
    if std::env::var("NO_COLOR").is_ok() && !std::env::var("NO_COLOR").unwrap().is_empty() {
        return false;
    }
    
    if std::env::var("FORCE_COLOR").is_ok() {
        return true;
    }

    // Check if stdout is a terminal
    io::stdout().is_terminal()
}

/// Detect the level of color support available
pub fn detect_color_support() -> ColorSupport {
    if !io::stdout().is_terminal() {
        return ColorSupport::None;
    }

    // Check environment variables for color support hints
    let term = std::env::var("TERM").unwrap_or_default();
    let colorterm = std::env::var("COLORTERM").unwrap_or_default();

    // True color support
    if colorterm.contains("truecolor") || colorterm.contains("24bit") {
        return ColorSupport::TrueColor;
    }

    // Extended color support (256 colors)
    if term.contains("256color") || term.contains("256") {
        return ColorSupport::Extended;
    }

    // Basic color support
    if term.contains("color") || !term.is_empty() {
        return ColorSupport::Basic;
    }

    // Fallback
    ColorSupport::None
}

/// Check if the terminal supports true color (24-bit RGB)
pub fn supports_truecolor() -> bool {
    matches!(detect_color_support(), ColorSupport::TrueColor)
}

/// Check if the terminal supports at least basic colors
pub fn supports_color() -> bool {
    !matches!(detect_color_support(), ColorSupport::None)
}

/// Strip ANSI escape codes from a string
pub fn strip_ansi_codes(text: &str) -> String {
    // Simple regex-like approach to remove ANSI codes
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            // Skip escape sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                
                // Skip until we find a letter (the command)
                while let Some(next_ch) = chars.next() {
                    if next_ch.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            result.push(ch);
        }
    }
    
    result
}

/// Get terminal width, with fallback
pub fn get_terminal_width() -> usize {
    // Try to get terminal width
    if let Some((width, _)) = term_size::dimensions() {
        width
    } else {
        80 // Default fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_options() {
        let options = ColorOptions {
            force_color: true,
            no_color: false,
        };
        assert!(should_use_color(&options));

        let options = ColorOptions {
            force_color: false,
            no_color: true,
        };
        assert!(!should_use_color(&options));
    }

    #[test]
    fn test_strip_ansi_codes() {
        let colored = "\x1b[31mHello\x1b[0m World";
        let stripped = strip_ansi_codes(colored);
        assert_eq!(stripped, "Hello World");
    }

    #[test]
    fn test_color_support_detection() {
        // This test will vary based on the environment
        let support = detect_color_support();
        assert!(matches!(support, ColorSupport::None | ColorSupport::Basic | ColorSupport::Extended | ColorSupport::TrueColor));
    }
}
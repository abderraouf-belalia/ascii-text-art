use clap::{Arg, ArgAction, Command};
use anyhow::{anyhow, Result};

/// CLI argument structure
#[derive(Debug, Clone)]
pub struct CliArgs {
    pub text: String,
    pub palette: Option<String>,
    pub custom_colors: Option<Vec<String>>,
    pub font: String,
    pub direction: String,
    pub filled: bool,
    pub block_font: String,
    pub letter_spacing: usize,
    pub reverse_gradient: bool,
    pub list_palettes: bool,
    pub gallery: bool,
    pub force_color: bool,
    pub no_color: bool,
    pub shadow_style: String,
    pub shadow_offset_x: i32,
    pub shadow_offset_y: i32,
    pub shadow_opacity: f32,
}

impl Default for CliArgs {
    fn default() -> Self {
        Self {
            text: String::new(),
            palette: Some("grad-blue".to_string()),
            custom_colors: None,
            font: "standard".to_string(),
            direction: "vertical".to_string(),
            filled: false,
            block_font: "block".to_string(),
            letter_spacing: 1,
            reverse_gradient: false,
            list_palettes: false,
            gallery: false,
            force_color: false,
            no_color: false,
            shadow_style: "none".to_string(),
            shadow_offset_x: 2,
            shadow_offset_y: 1,
            shadow_opacity: 0.5,
        }
    }
}

/// Build the CLI command
pub fn build_cli() -> Command {
    Command::new("rust-ascii-art")
        .version(env!("CARGO_PKG_VERSION"))
        .author("Rust ASCII Art Team")
        .about("Display giant ASCII art logos with colorful gradients in your terminal")
        .arg(
            Arg::new("text")
                .help("Text to display (use \"\\n\" for newlines or \"-\" for stdin)")
                .value_name("TEXT")
                .index(1)
        )
        .arg(
            Arg::new("palette")
                .help("Color palette to use")
                .value_name("PALETTE")
                .index(2)
        )
        .arg(
            Arg::new("font")
                .short('f')
                .long("font")
                .help("Figlet font name")
                .value_name("FONT")
                .default_value("standard")
        )
        .arg(
            Arg::new("direction")
                .short('d')
                .long("direction")
                .help("Gradient direction: vertical, horizontal, diagonal, diagonal-ne, diagonal-nw, diagonal-se, diagonal-sw")
                .value_name("DIRECTION")
                .default_value("vertical")
                .value_parser(["vertical", "horizontal", "diagonal", "diagonal-ne", "diagonal-nw", "diagonal-se", "diagonal-sw"])
        )
        .arg(
            Arg::new("filled")
                .long("filled")
                .help("Use filled characters instead of outlined ASCII art")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("block-font")
                .long("block-font")
                .help("Font for filled mode (block, chrome, shade, simple, grid)")
                .value_name("FONT")
                .default_value("block")
                .value_parser(["block", "chrome", "shade", "simple", "grid"])
        )
        .arg(
            Arg::new("letter-spacing")
                .long("letter-spacing")
                .help("Letter spacing for filled mode")
                .value_name("NUMBER")
                .value_parser(clap::value_parser!(usize))
                .default_value("1")
        )
        .arg(
            Arg::new("reverse-gradient")
                .long("reverse-gradient")
                .help("Reverse gradient colors")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("list-palettes")
                .short('l')
                .long("list-palettes")
                .help("List available palettes")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("gallery")
                .long("gallery")
                .help("Render text in all available palettes")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("color")
                .long("color")
                .help("Force color output even in pipes")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("no-color")
                .long("no-color")
                .help("Disable color output")
                .action(ArgAction::SetTrue)
                .conflicts_with("color")
        )
        .arg(
            Arg::new("custom-colors")
                .long("custom-colors")
                .help("Use custom colors (comma-separated hex values)")
                .value_name("COLORS")
                .value_delimiter(',')
                .num_args(1..)
        )
        .arg(
            Arg::new("shadow-style")
                .long("shadow-style")
                .help("Shadow style for filled mode: none, drop, inner, outer, glow")
                .value_name("STYLE")
                .default_value("none")
                .value_parser(["none", "drop", "inner", "outer", "glow"])
        )
        .arg(
            Arg::new("shadow-offset-x")
                .long("shadow-offset-x")
                .help("Shadow horizontal offset")
                .value_name("PIXELS")
                .value_parser(clap::value_parser!(i32))
                .default_value("2")
        )
        .arg(
            Arg::new("shadow-offset-y")
                .long("shadow-offset-y")
                .help("Shadow vertical offset")
                .value_name("PIXELS")
                .value_parser(clap::value_parser!(i32))
                .default_value("1")
        )
        .arg(
            Arg::new("shadow-opacity")
                .long("shadow-opacity")
                .help("Shadow opacity (0.0 to 1.0)")
                .value_name("FLOAT")
                .value_parser(clap::value_parser!(f32))
                .default_value("0.5")
        )
}

/// Parse CLI arguments
pub fn parse_args() -> Result<CliArgs> {
    let matches = build_cli().get_matches();
    
    let mut args = CliArgs::default();
    
    // Text argument
    if let Some(text) = matches.get_one::<String>("text") {
        args.text = text.clone();
    }
    
    // Palette argument
    if let Some(palette) = matches.get_one::<String>("palette") {
        args.palette = Some(palette.clone());
    }
    
    // Custom colors
    if let Some(colors) = matches.get_many::<String>("custom-colors") {
        args.custom_colors = Some(colors.cloned().collect());
    }
    
    // Font
    if let Some(font) = matches.get_one::<String>("font") {
        args.font = font.clone();
    }
    
    // Direction
    if let Some(direction) = matches.get_one::<String>("direction") {
        args.direction = direction.clone();
    }
    
    // Filled mode
    args.filled = matches.get_flag("filled");
    
    // Block font
    if let Some(block_font) = matches.get_one::<String>("block-font") {
        args.block_font = block_font.clone();
    }
    
    // Letter spacing
    if let Some(spacing) = matches.get_one::<usize>("letter-spacing") {
        args.letter_spacing = *spacing;
    }
    
    // Other flags
    args.reverse_gradient = matches.get_flag("reverse-gradient");
    args.list_palettes = matches.get_flag("list-palettes");
    args.gallery = matches.get_flag("gallery");
    args.force_color = matches.get_flag("color");
    args.no_color = matches.get_flag("no-color");
    
    // Shadow options
    if let Some(shadow_style) = matches.get_one::<String>("shadow-style") {
        args.shadow_style = shadow_style.clone();
    }
    if let Some(offset_x) = matches.get_one::<i32>("shadow-offset-x") {
        args.shadow_offset_x = *offset_x;
    }
    if let Some(offset_y) = matches.get_one::<i32>("shadow-offset-y") {
        args.shadow_offset_y = *offset_y;
    }
    if let Some(opacity) = matches.get_one::<f32>("shadow-opacity") {
        args.shadow_opacity = opacity.clamp(0.0, 1.0);
    }
    
    // Validation
    if !args.list_palettes && !args.gallery && args.text.is_empty() {
        return Err(anyhow!("Text is required when not using --list-palettes or --gallery"));
    }
    
    Ok(args)
}

/// Handle stdin input
pub fn read_stdin() -> Result<String> {
    use std::io::{self, Read};
    
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer.trim().to_string())
}

/// Process text input (handle newlines and stdin)
pub fn process_text_input(text: &str) -> Result<String> {
    if text == "-" {
        read_stdin()
    } else {
        Ok(text.replace("\\n", "\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args_default() {
        let args = CliArgs::default();
        assert_eq!(args.font, "standard");
        assert_eq!(args.direction, "vertical");
        assert!(!args.filled);
        assert_eq!(args.letter_spacing, 1);
    }

    #[test]
    fn test_process_text_input() {
        let result = process_text_input("hello\\nworld").unwrap();
        assert_eq!(result, "hello\nworld");
        
        let result = process_text_input("simple").unwrap();
        assert_eq!(result, "simple");
    }

    #[test]
    fn test_build_cli() {
        let mut cmd = build_cli();
        assert_eq!(cmd.get_name(), "rust-ascii-art");
        
        // Test that the command can be built without panicking
        let help = cmd.render_help();
        assert!(help.to_string().contains("ASCII art"));
    }
}
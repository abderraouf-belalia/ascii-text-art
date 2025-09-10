mod cli;

use rust_ascii_art::{
    render, render_filled_blocks, RenderOptions, FilledOptions,
    get_palette_names, get_palette_preview, resolve_palette,
    utils::terminal::{should_use_color, strip_ansi_codes, ColorOptions},
    utils::colors::RgbColor,
    gradient::GradientDirection,
    renderer::render_cfonts_to_stdout,
    fonts::is_cfont_available,
    ShadowStyle,
};
use anyhow::{anyhow, Result};
use std::process;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = cli::parse_args()?;

    // Handle list palettes
    if args.list_palettes {
        list_palettes()?;
        return Ok(());
    }

    // Process input text
    let input_text = if args.text.is_empty() && !args.gallery {
        return Err(anyhow!("Text is required when not using --list-palettes"));
    } else if args.gallery {
        if args.text.is_empty() {
            return Err(anyhow!("Text is required for gallery mode"));
        }
        cli::process_text_input(&args.text)?
    } else {
        cli::process_text_input(&args.text)?
    };

    if input_text.trim().is_empty() && !args.gallery {
        return Err(anyhow!("Text must not be empty"));
    }

    // Handle gallery mode
    if args.gallery {
        return render_gallery(&input_text, &args);
    }

    // Resolve colors
    let colors = resolve_colors(&args)?;

    // Set up color options
    let color_options = ColorOptions {
        force_color: args.force_color,
        no_color: args.no_color,
    };

    // Render based on mode
    if args.filled {
        render_filled_mode(&input_text, &colors, &args)?;
    } else {
        render_ascii_mode(&input_text, &colors, &args, &color_options)?;
    }

    Ok(())
}

/// List all available palettes with previews
fn list_palettes() -> Result<()> {
    println!("Available palettes:");
    
    let palette_names = get_palette_names();
    for name in palette_names {
        let preview = get_palette_preview(&name)
            .unwrap_or_else(|_| "Error getting preview".to_string());
        println!("  - {:<12} {}", name, preview);
    }
    
    Ok(())
}

/// Render in gallery mode (all palettes)
fn render_gallery(text: &str, args: &cli::CliArgs) -> Result<()> {
    let palette_names = get_palette_names();
    
    for palette_name in palette_names {
        let suffix = if args.reverse_gradient { " (reversed)" } else { "" };
        println!("\n=== {}{} ===\n", palette_name.to_uppercase(), suffix);
        
        let mut colors = resolve_palette(&palette_name)?;
        if args.reverse_gradient {
            colors.reverse();
        }
        
        if args.filled {
            render_filled_mode(text, &colors, args)?;
        } else {
            let color_options = ColorOptions {
                force_color: args.force_color,
                no_color: args.no_color,
            };
            render_ascii_mode(text, &colors, args, &color_options)?;
        }
    }
    
    Ok(())
}

/// Render in ASCII art mode
fn render_ascii_mode(
    text: &str,
    colors: &[RgbColor],
    args: &cli::CliArgs,
    color_options: &ColorOptions,
) -> Result<()> {
    let direction: GradientDirection = args.direction.parse()
        .map_err(|e| anyhow!("Invalid gradient direction: {}", e))?;
    
    let options = RenderOptions {
        palette: None,
        custom_colors: Some(colors.to_vec()),
        font: args.font.clone(),
        direction,
        reverse_gradient: false, // Already handled in color resolution
    };
    
    let output = render(text, &options)?;
    
    let use_color = should_use_color(color_options);
    let final_output = if use_color {
        output
    } else {
        strip_ansi_codes(&output)
    };
    
    println!("{}", final_output);
    Ok(())
}

/// Render in filled block mode
fn render_filled_mode(
    text: &str,
    colors: &[RgbColor],
    args: &cli::CliArgs,
) -> Result<()> {
    let direction: GradientDirection = args.direction.parse()
        .map_err(|e| anyhow!("Invalid gradient direction: {}", e))?;
    
    // Check if the font is a cfonts font (preferred for exact compatibility)
    if is_cfont_available(&args.block_font) {
        render_cfonts_to_stdout(text, colors, &args.block_font, args.letter_spacing, direction)
    } else {
        // Fallback to the old filled renderer for non-cfonts fonts
        let shadow_style: ShadowStyle = args.shadow_style.parse()
            .map_err(|e| anyhow!("Invalid shadow style: {}", e))?;
            
        let options = FilledOptions {
            palette: None,
            custom_colors: Some(colors.to_vec()),
            font: args.block_font.clone(),
            letter_spacing: args.letter_spacing,
            direction,
            reverse_gradient: false, // Already handled in color resolution
            shadow_style,
            shadow_offset_x: args.shadow_offset_x,
            shadow_offset_y: args.shadow_offset_y,
            shadow_opacity: args.shadow_opacity,
        };
        
        render_filled_blocks(text, &options)
    }
}

/// Resolve colors from arguments
fn resolve_colors(args: &cli::CliArgs) -> Result<Vec<RgbColor>> {
    // Check for custom colors first
    if let Some(ref custom_colors) = args.custom_colors {
        let mut colors = Vec::new();
        for hex in custom_colors {
            colors.push(RgbColor::from_hex(hex)
                .map_err(|e| anyhow!("Invalid hex color '{}': {}", hex, e))?);
        }
        
        if args.reverse_gradient {
            colors.reverse();
        }
        
        return Ok(colors);
    }
    
    // Use palette
    let palette_name = args.palette.as_ref()
        .ok_or_else(|| anyhow!("No palette specified"))?;
    
    let mut colors = resolve_palette(palette_name)
        .map_err(|_| anyhow!("Unknown palette: {}", palette_name))?;
    
    if args.reverse_gradient {
        colors.reverse();
    }
    
    Ok(colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_colors_with_palette() {
        let args = cli::CliArgs {
            palette: Some("sunset".to_string()),
            reverse_gradient: false,
            ..Default::default()
        };
        
        let colors = resolve_colors(&args).unwrap();
        assert!(!colors.is_empty());
    }

    #[test]
    fn test_resolve_colors_with_custom() {
        let args = cli::CliArgs {
            custom_colors: Some(vec!["#ff0000".to_string(), "#00ff00".to_string()]),
            reverse_gradient: false,
            ..Default::default()
        };
        
        let colors = resolve_colors(&args).unwrap();
        assert_eq!(colors.len(), 2);
        assert_eq!(colors[0], RgbColor::new(255, 0, 0));
        assert_eq!(colors[1], RgbColor::new(0, 255, 0));
    }

    #[test]
    fn test_resolve_colors_reverse() {
        let args = cli::CliArgs {
            custom_colors: Some(vec!["#ff0000".to_string(), "#00ff00".to_string()]),
            reverse_gradient: true,
            ..Default::default()
        };
        
        let colors = resolve_colors(&args).unwrap();
        assert_eq!(colors[0], RgbColor::new(0, 255, 0));
        assert_eq!(colors[1], RgbColor::new(255, 0, 0));
    }
}

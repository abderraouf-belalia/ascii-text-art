use rust_ascii_art::{
    render, render_filled_blocks, 
    RenderOptions, FilledOptions,
    utils::colors::RgbColor,
    GradientDirection, ShadowStyle,
    get_palette_names, resolve_palette
};

fn main() -> anyhow::Result<()> {
    println!("=== Rust ASCII Art Library Examples ===\n");

    // Example 1: Basic ASCII art
    println!("1. Basic ASCII Art:");
    let options = RenderOptions {
        palette: Some("fire".to_string()),
        font: "standard".to_string(),
        direction: GradientDirection::Vertical,
        reverse_gradient: false,
        custom_colors: None,
    };
    let output = render("RUST", &options)?;
    println!("{}\n", output);

    // Example 2: Custom colors
    println!("2. Custom Colors:");
    let custom_colors = vec![
        RgbColor::from_hex("#ff0000").map_err(|e| anyhow::anyhow!(e))?,
        RgbColor::from_hex("#00ff00").map_err(|e| anyhow::anyhow!(e))?,
        RgbColor::from_hex("#0000ff").map_err(|e| anyhow::anyhow!(e))?
    ];
    let options = RenderOptions {
        custom_colors: Some(custom_colors),
        direction: GradientDirection::Horizontal,
        ..Default::default()
    };
    let output = render("RGB", &options)?;
    println!("{}\n", output);

    // Example 3: Filled blocks
    println!("3. Filled Blocks:");
    let options = FilledOptions {
        palette: Some("matrix".to_string()),
        font: "block".to_string(),
        letter_spacing: 2,
        direction: GradientDirection::Vertical,
        reverse_gradient: false,
        custom_colors: None,
        shadow_style: ShadowStyle::None,
        shadow_offset_x: 2,
        shadow_offset_y: 1,
        shadow_opacity: 0.5,
    };
    render_filled_blocks("CODE", &options)?;
    println!();

    // Example 4: Multi-line text
    println!("4. Multi-line Text:");
    let options = RenderOptions {
        palette: Some("purple".to_string()),
        direction: GradientDirection::Diagonal,
        ..Default::default()
    };
    let output = render("HELLO\nWORLD", &options)?;
    println!("{}\n", output);

    // Example 5: List available palettes
    println!("5. Available Palettes:");
    let palettes = get_palette_names();
    for palette in &palettes[..5] {  // Show first 5
        let colors = resolve_palette(palette)?;
        println!("  {} - {} colors", palette, colors.len());
    }
    println!("  ... and {} more\n", palettes.len() - 5);

    // Example 6: Reverse gradient
    println!("6. Reverse Gradient:");
    let options = RenderOptions {
        palette: Some("sunset".to_string()),
        reverse_gradient: true,
        ..Default::default()
    };
    let output = render("REVERSE", &options)?;
    println!("{}\n", output);

    Ok(())
}
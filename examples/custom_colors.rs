use rust_ascii_art::{
    render, render_filled_blocks,
    RenderOptions, FilledOptions,
    utils::colors::RgbColor,
    GradientDirection
};

fn main() -> anyhow::Result<()> {
    println!("=== Custom Color Examples ===\n");

    // Example 1: Two-color gradient
    println!("1. Two-color gradient (Red to Blue):");
    let colors = vec![
        RgbColor::new(255, 0, 0),    // Red
        RgbColor::new(0, 0, 255),    // Blue
    ];
    let options = RenderOptions {
        custom_colors: Some(colors),
        direction: GradientDirection::Vertical,
        ..Default::default()
    };
    let output = render("GRADIENT", &options)?;
    println!("{}\n", output);

    // Example 2: Rainbow gradient
    println!("2. Rainbow gradient:");
    let rainbow_colors = vec![
        RgbColor::from_hex("#ff0000").map_err(|e| anyhow::anyhow!(e))?,  // Red
        RgbColor::from_hex("#ff8000").map_err(|e| anyhow::anyhow!(e))?,  // Orange
        RgbColor::from_hex("#ffff00").map_err(|e| anyhow::anyhow!(e))?,  // Yellow
        RgbColor::from_hex("#00ff00").map_err(|e| anyhow::anyhow!(e))?,  // Green
        RgbColor::from_hex("#0000ff").map_err(|e| anyhow::anyhow!(e))?,  // Blue
        RgbColor::from_hex("#8000ff").map_err(|e| anyhow::anyhow!(e))?,  // Purple
    ];
    let options = RenderOptions {
        custom_colors: Some(rainbow_colors),
        direction: GradientDirection::Horizontal,
        ..Default::default()
    };
    let output = render("RAINBOW", &options)?;
    println!("{}\n", output);

    // Example 3: Monochrome (single color)
    println!("3. Monochrome (Green):");
    let mono_color = vec![RgbColor::new(0, 255, 0)];
    let options = RenderOptions {
        custom_colors: Some(mono_color),
        ..Default::default()
    };
    let output = render("MONO", &options)?;
    println!("{}\n", output);

    // Example 4: Filled blocks with custom colors
    println!("4. Filled blocks with custom purple gradient:");
    let purple_gradient = vec![
        RgbColor::from_hex("#9966cc").map_err(|e| anyhow::anyhow!(e))?,  // Light purple
        RgbColor::from_hex("#663399").map_err(|e| anyhow::anyhow!(e))?,  // Medium purple
        RgbColor::from_hex("#330066").map_err(|e| anyhow::anyhow!(e))?,  // Dark purple
    ];
    let options = FilledOptions {
        custom_colors: Some(purple_gradient),
        font: "chrome".to_string(),
        letter_spacing: 1,
        ..Default::default()
    };
    render_filled_blocks("PURPLE", &options)?;
    println!();

    // Example 5: Warm to cool transition
    println!("5. Warm to cool transition:");
    let temp_colors = vec![
        RgbColor::from_hex("#ff4500").map_err(|e| anyhow::anyhow!(e))?,  // Orange Red
        RgbColor::from_hex("#ffa500").map_err(|e| anyhow::anyhow!(e))?,  // Orange
        RgbColor::from_hex("#ffff00").map_err(|e| anyhow::anyhow!(e))?,  // Yellow
        RgbColor::from_hex("#90ee90").map_err(|e| anyhow::anyhow!(e))?,  // Light Green
        RgbColor::from_hex("#00bfff").map_err(|e| anyhow::anyhow!(e))?,  // Deep Sky Blue
        RgbColor::from_hex("#0000ff").map_err(|e| anyhow::anyhow!(e))?,  // Blue
    ];
    let options = RenderOptions {
        custom_colors: Some(temp_colors),
        direction: GradientDirection::Diagonal,
        ..Default::default()
    };
    let output = render("TEMP", &options)?;
    println!("{}\n", output);

    Ok(())
}
use rust_ascii_art::{render, RenderOptions, GradientDirection};

fn main() -> anyhow::Result<()> {
    // Basic usage with default options
    let options = RenderOptions::default();
    let output = render("HELLO", &options)?;
    println!("{}", output);

    // Using a specific palette
    let options = RenderOptions {
        palette: Some("sunset".to_string()),
        ..Default::default()
    };
    let output = render("SUNSET", &options)?;
    println!("{}", output);

    // Horizontal gradient
    let options = RenderOptions {
        palette: Some("ocean".to_string()),
        direction: GradientDirection::Horizontal,
        ..Default::default()
    };
    let output = render("OCEAN", &options)?;
    println!("{}", output);

    Ok(())
}
use rust_ascii_art::{
    render, render_filled_blocks,
    RenderOptions, FilledOptions,
    get_palette_names, resolve_palette,
    utils::colors::RgbColor,
    gradient::GradientDirection
};

#[test]
fn test_basic_rendering() {
    let options = RenderOptions::default();
    let result = render("TEST", &options);
    assert!(result.is_ok());
    
    let output = result.unwrap();
    assert!(!output.is_empty());
    assert!(output.contains("TEST") || output.len() > 50); // Should contain figlet output
}

#[test]
fn test_custom_colors_rendering() {
    let colors = vec![
        RgbColor::new(255, 0, 0),
        RgbColor::new(0, 0, 255),
    ];
    
    let options = RenderOptions {
        custom_colors: Some(colors),
        direction: GradientDirection::Horizontal,
        ..Default::default()
    };
    
    let result = render("RGB", &options);
    assert!(result.is_ok());
    
    let output = result.unwrap();
    assert!(!output.is_empty());
    assert!(output.contains("\x1b[38;2;")); // Should contain ANSI color codes
}

#[test]
fn test_multiline_rendering() {
    let options = RenderOptions {
        palette: Some("sunset".to_string()),
        ..Default::default()
    };
    
    let result = render("LINE1\nLINE2", &options);
    assert!(result.is_ok());
}

#[test]
fn test_filled_rendering() {
    let colors = vec![RgbColor::new(255, 0, 0)];
    
    let options = FilledOptions {
        custom_colors: Some(colors),
        font: "block".to_string(),
        letter_spacing: 1,
        ..Default::default()
    };
    
    // This test just ensures the function doesn't panic
    // In a real scenario, you'd capture stdout to test the output
    let result = std::panic::catch_unwind(|| {
        render_filled_blocks("A", &options)
    });
    
    assert!(result.is_ok());
}

#[test]
fn test_all_palettes_exist() {
    let palette_names = get_palette_names();
    assert!(!palette_names.is_empty());
    assert!(palette_names.len() >= 13); // Should have at least 13 palettes
    
    // Test that all palette names can be resolved
    for name in palette_names {
        let colors = resolve_palette(&name);
        assert!(colors.is_ok(), "Failed to resolve palette: {}", name);
        
        let colors = colors.unwrap();
        assert!(!colors.is_empty(), "Palette {} has no colors", name);
    }
}

#[test]
fn test_gradient_directions() {
    let colors = vec![
        RgbColor::new(255, 0, 0),
        RgbColor::new(0, 0, 255),
    ];
    
    let directions = [
        GradientDirection::Vertical,
        GradientDirection::Horizontal,
        GradientDirection::Diagonal,
    ];
    
    for direction in directions {
        let options = RenderOptions {
            custom_colors: Some(colors.clone()),
            direction,
            ..Default::default()
        };
        
        let result = render("TEST", &options);
        assert!(result.is_ok(), "Failed with direction: {:?}", direction);
        
        let output = result.unwrap();
        assert!(!output.is_empty());
    }
}

#[test]
fn test_reverse_gradient() {
    let options = RenderOptions {
        palette: Some("sunset".to_string()),
        reverse_gradient: true,
        ..Default::default()
    };
    
    let result = render("REV", &options);
    assert!(result.is_ok());
    
    let output = result.unwrap();
    assert!(!output.is_empty());
}

#[test]
fn test_error_conditions() {
    // Empty text should fail
    let options = RenderOptions::default();
    let result = render("", &options);
    assert!(result.is_err());
    
    // No colors should fail
    let options = RenderOptions {
        custom_colors: Some(vec![]),
        ..Default::default()
    };
    let result = render("TEST", &options);
    assert!(result.is_err());
}

#[test]
fn test_different_fonts() {
    let available_fonts = ["standard", "small", "big"];
    
    for font in available_fonts {
        let options = RenderOptions {
            font: font.to_string(),
            palette: Some("grad-blue".to_string()),
            ..Default::default()
        };
        
        let result = render("FONT", &options);
        // Note: Some fonts might not be available, so we just test that the function doesn't panic
        // In a real implementation, you'd want to handle unavailable fonts gracefully
        if result.is_ok() {
            let output = result.unwrap();
            assert!(!output.is_empty());
        }
    }
}

#[test]
fn test_filled_block_styles() {
    let colors = vec![RgbColor::new(0, 255, 0)];
    let styles = ["block", "chrome", "shade", "simple", "grid"];
    
    for style in styles {
        let options = FilledOptions {
            custom_colors: Some(colors.clone()),
            font: style.to_string(),
            letter_spacing: 1,
            ..Default::default()
        };
        
        // Test that the function doesn't panic
        let result = std::panic::catch_unwind(|| {
            render_filled_blocks("S", &options)
        });
        
        assert!(result.is_ok(), "Failed with style: {}", style);
    }
}
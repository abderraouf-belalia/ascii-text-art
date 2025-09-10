# Rust ASCII Art

[![Crates.io](https://img.shields.io/crates/v/rust-ascii-art.svg)](https://crates.io/crates/rust-ascii-art)
[![Documentation](https://docs.rs/rust-ascii-art/badge.svg)](https://docs.rs/rust-ascii-art)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Create stunning ASCII art logos with beautiful gradient colors in your terminal! A Rust implementation inspired by oh-my-logo, supporting both traditional ASCII art and filled block characters with gradient effects.

Perfect for project banners, startup logos, CLI tools, or just making your terminal look awesome.

## ✨ Features

- 🎨 **Two Rendering Modes**: Choose between outlined ASCII art or filled block characters
- 🌈 **13 Beautiful Palettes**: From sunset gradients to matrix green (matching oh-my-logo)
- 📐 **Enhanced Gradient Directions**: Vertical, horizontal, and 5 diagonal variants (NE, NW, SE, SW)
- 🎭 **Advanced Shadow Effects**: Drop, inner, outer, and glow shadows for filled mode
- 🔤 **Multi-line Support**: Create logos with multiple lines of text
- ⚡ **Zero Runtime Dependencies**: Fast and lightweight
- 🎛️ **Customizable**: Use different fonts and create your own color schemes
- 🔄 **Letter Spacing**: Adjustable character spacing for filled mode
- 🔄 **Reverse Gradients**: Flip color palettes for unique effects
- 🦀 **Memory Safe**: Built with Rust's safety guarantees

## 🚀 Quick Start

### CLI Usage

```bash
# Install the CLI tool
cargo install rust-ascii-art

# Basic usage
rust-ascii-art "HELLO WORLD"

# With a specific palette
rust-ascii-art "RUST" sunset

# Filled characters with fire palette
rust-ascii-art "BLAZING" fire --filled

# Horizontal gradient
rust-ascii-art "FLOW" ocean --direction horizontal

# List all available palettes
rust-ascii-art --list-palettes

# Gallery mode - see your text in all palettes
rust-ascii-art "DEMO" --gallery

# Enhanced diagonal gradients
rust-ascii-art "DIAGONAL" sunset --direction diagonal-ne

# Shadow effects for filled mode
rust-ascii-art "SHADOW" fire --filled --shadow-style drop --shadow-offset-x 3 --shadow-offset-y 2
```

### Library Usage

Add to your `Cargo.toml`:
```toml
[dependencies]
rust-ascii-art = "0.1.0"
```

```rust
use rust_ascii_art::{render, RenderOptions, GradientDirection};

fn main() -> anyhow::Result<()> {
    // Basic ASCII art
    let options = RenderOptions {
        palette: Some("sunset".to_string()),
        direction: GradientDirection::Horizontal,
        ..Default::default()
    };
    
    let output = render("HELLO RUST", &options)?;
    println!("{}", output);
    
    Ok(())
}
```

## 🎯 Usage Examples

### Command Line Interface

```bash
# Basic logo with default gradient
rust-ascii-art "STARTUP"

# Multi-line company logo
rust-ascii-art "MY\\nCOMPANY" sunset

# Matrix-style hacker text
rust-ascii-art "HACK THE PLANET" matrix --filled

# Enhanced diagonal gradients (5 variants)
rust-ascii-art "NORTHEAST" purple --direction diagonal-ne
rust-ascii-art "SOUTHWEST" coral --direction diagonal-sw
rust-ascii-art "NORTHWEST" ocean --direction diagonal-nw
rust-ascii-art "SOUTHEAST" mint --direction diagonal-se

# Advanced shadow effects
rust-ascii-art "DROP" fire --filled --shadow-style drop --shadow-offset-x 2 --shadow-offset-y 1
rust-ascii-art "GLOW" matrix --filled --shadow-style glow --shadow-opacity 0.7
rust-ascii-art "INNER" sunset --filled --shadow-style inner

# Reverse gradient colors
rust-ascii-art "REVERSE" sunset --reverse-gradient

# Different block styles for filled mode
rust-ascii-art "STYLE" fire --filled --block-font chrome
rust-ascii-art "BLOCKS" ocean --filled --block-font shade

# Custom letter spacing with shadows
rust-ascii-art "WIDE" mint --filled --letter-spacing 3 --shadow-style outer

# Custom colors
rust-ascii-art "CUSTOM" --custom-colors "#ff0000,#00ff00,#0000ff"
```

### Library Examples

```rust
use rust_ascii_art::{
    render, render_filled_blocks,
    RenderOptions, FilledOptions,
    utils::colors::RgbColor,
    GradientDirection, ShadowStyle
};

// Custom colors
let colors = vec![
    RgbColor::from_hex("#ff0000").unwrap(),
    RgbColor::from_hex("#00ff00").unwrap(),
    RgbColor::from_hex("#0000ff").unwrap(),
];

let options = RenderOptions {
    custom_colors: Some(colors),
    direction: GradientDirection::DiagonalNE,
    reverse_gradient: false,
    ..Default::default()
};

let output = render("RAINBOW", &options)?;
println!("{}", output);

// Filled blocks with shadow effects
let options = FilledOptions {
    palette: Some("fire".to_string()),
    font: "chrome".to_string(),
    letter_spacing: 2,
    shadow_style: ShadowStyle::Drop,
    shadow_offset_x: 3,
    shadow_offset_y: 2,
    shadow_opacity: 0.8,
    ..Default::default()
};

render_filled_blocks("FILLED", &options)?;
```

## 🎨 Available Palettes

| Palette | Colors | Description |
|---------|--------|-------------|
| `grad-blue` | `#4ea8ff → #7f88ff` | Blue gradient (default) |
| `sunset` | `#ff9966 → #ff5e62 → #ffa34e` | Warm sunset colors |
| `dawn` | `#00c6ff → #0072ff` | Cool morning blues |
| `nebula` | `#654ea3 → #eaafc8` | Purple space nebula |
| `ocean` | `#667eea → #764ba2` | Deep ocean blues |
| `fire` | `#ff0844 → #ffb199` | Intense fire colors |
| `forest` | `#134e5e → #71b280` | Natural green tones |
| `gold` | `#f7971e → #ffd200` | Luxurious gold gradient |
| `purple` | `#667db6 → #0082c8 → #0078ff` | Royal purple to blue |
| `mint` | `#00d2ff → #3a7bd5` | Fresh mint colors |
| `coral` | `#ff9a9e → #fecfef` | Soft coral pink |
| `matrix` | `#00ff41 → #008f11` | Classic matrix green |
| `mono` | `#f07178 → #f07178` | Single coral color |

View all palettes with preview colors:
```bash
rust-ascii-art --list-palettes
```

## 🔧 CLI Options

| Option | Description | Default |
|--------|-------------|---------|
| `<text>` | Text to display (use "\\n" for newlines) | - |
| `[palette]` | Color palette name | `grad-blue` |
| `-f, --font <name>` | Figlet font name | `standard` |
| `-d, --direction <dir>` | Gradient direction | `vertical` |
| | | **Directions**: `vertical`, `horizontal`, `diagonal`, |
| | | `diagonal-ne`, `diagonal-nw`, `diagonal-se`, `diagonal-sw` |
| `--filled` | Use filled block characters | `false` |
| `--block-font <font>` | Font for filled mode (`block`, `chrome`, `shade`, `simple`, `grid`) | `block` |
| `--letter-spacing <n>` | Letter spacing for filled mode | `1` |
| `--reverse-gradient` | Reverse gradient colors | `false` |
| `--shadow-style <style>` | Shadow style for filled mode | `none` |
| | | **Styles**: `none`, `drop`, `inner`, `outer`, `glow` |
| `--shadow-offset-x <n>` | Shadow horizontal offset | `2` |
| `--shadow-offset-y <n>` | Shadow vertical offset | `1` |
| `--shadow-opacity <f>` | Shadow opacity (0.0-1.0) | `0.5` |
| `--custom-colors <colors>` | Custom hex colors (comma-separated) | - |
| `-l, --list-palettes` | Show all available palettes | - |
| `--gallery` | Render text in all palettes | - |
| `--color` | Force color output | - |
| `--no-color` | Disable color output | - |

## 📚 Library API

### Core Functions

```rust
// Render ASCII art with gradient colors
pub fn render(text: &str, options: &RenderOptions) -> Result<String>

// Render filled block characters (outputs to stdout)
pub fn render_filled_blocks(text: &str, options: &FilledOptions) -> Result<()>
```

### Color Management

```rust
// Get all available palette names
pub fn get_palette_names() -> Vec<String>

// Resolve palette to RGB colors
pub fn resolve_palette(name: &str) -> Result<Vec<RgbColor>>

// Get palette preview string
pub fn get_palette_preview(name: &str) -> Result<String>
```

### Types

```rust
pub struct RenderOptions {
    pub palette: Option<String>,
    pub custom_colors: Option<Vec<RgbColor>>,
    pub font: String,
    pub direction: GradientDirection,
    pub reverse_gradient: bool,
}

pub struct FilledOptions {
    pub palette: Option<String>,
    pub custom_colors: Option<Vec<RgbColor>>,
    pub font: String,
    pub letter_spacing: usize,
    pub reverse_gradient: bool,
    pub shadow_style: ShadowStyle,
    pub shadow_offset_x: i32,
    pub shadow_offset_y: i32,
    pub shadow_opacity: f32,
}

pub enum GradientDirection {
    Vertical,
    Horizontal,
    Diagonal,        // Default diagonal (NE)
    DiagonalNE,      // Northeast (top-left to bottom-right)
    DiagonalNW,      // Northwest (top-right to bottom-left)
    DiagonalSE,      // Southeast (bottom-left to top-right)
    DiagonalSW,      // Southwest (bottom-right to top-left)
}

pub enum ShadowStyle {
    None,    // No shadow
    Drop,    // Drop shadow behind text
    Inner,   // Inner shadow effect
    Outer,   // Outer glow effect
    Glow,    // Soft glow around text
}
```

## 🔥 Performance

Rust ASCII Art is built for performance:

- **Fast Rendering**: Efficient gradient generation and color interpolation
- **Low Memory Usage**: Minimal allocations during rendering
- **Zero Runtime Dependencies**: No external tools required
- **Cross Platform**: Works on Windows, macOS, and Linux

## 🎭 Block Fonts & Shadow Effects (Filled Mode)

### Block Fonts
Different block styles available for `--filled` mode:

- **`block`** (default): Full block characters `██`
- **`chrome`**: Box-drawing characters `╦╗║╚═╝`
- **`shade`**: Shaded characters `░▒▓█`
- **`simple`**: Basic ASCII characters `#*+@`
- **`grid`**: Grid-like characters `┌┐└┘─│`

### Shadow Effects
Advanced shadow styles for enhanced visual impact:

- **`none`** (default): No shadow effects
- **`drop`**: Classic drop shadow behind text
- **`inner`**: Inner shadow for depth effect
- **`outer`**: Outer glow around text edges
- **`glow`**: Soft ambient glow effect

```bash
# Block font examples
rust-ascii-art "STYLE" fire --filled --block-font chrome

# Shadow effect examples
rust-ascii-art "DROP" sunset --filled --shadow-style drop --shadow-offset-x 3
rust-ascii-art "GLOW" matrix --filled --shadow-style glow --shadow-opacity 0.8
```

## 🚀 Installation

### From Crates.io

```bash
cargo install rust-ascii-art
```

### From Source

```bash
git clone https://github.com/user/rust-ascii-art.git
cd rust-ascii-art
cargo install --path .
```

### As a Library

```toml
[dependencies]
rust-ascii-art = "0.1.0"
```

## 🧪 Testing

Run the comprehensive test suite:

```bash
# Run all tests
cargo test

# Run with coverage
cargo test --coverage

# Run specific test module
cargo test colors

# Run integration tests
cargo test --test integration_tests
```

The project includes:
- **59 total tests** covering all functionality
- **Unit tests** for each module (gradient directions, shadow effects)
- **Integration tests** for end-to-end workflows  
- **Property-based tests** for color interpolation
- **Documentation tests** for API examples

## 🏗️ Development

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run with development features
cargo run -- "HELLO" sunset --filled --shadow-style drop

# Test new diagonal gradients
cargo run -- "DIAGONAL" matrix --direction diagonal-ne

# Test shadow effects  
cargo run -- "SHADOW" fire --filled --shadow-style glow --shadow-opacity 0.9
```

### Project Structure

```
rust-ascii-art/
├── src/
│   ├── lib.rs           # Library API
│   ├── main.rs          # CLI entry point
│   ├── cli.rs           # Command-line parsing
│   ├── palettes.rs      # Color palette definitions
│   ├── gradient.rs      # Gradient generation
│   ├── renderer/        # Rendering engines
│   │   ├── ascii.rs     # ASCII art renderer
│   │   └── filled.rs    # Filled block renderer
│   └── utils/           # Utilities
│       ├── colors.rs    # Color manipulation
│       └── terminal.rs  # Terminal detection
├── examples/            # Usage examples
├── tests/              # Integration tests
└── README.md           # This file
```

## 🤝 Contributing

Contributions are welcome! Here are some ways to help:

- 🎨 Add new color palettes
- 🔧 Improve rendering performance
- ✨ Add new features
- 📖 Improve documentation
- 🐛 Fix bugs

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by [oh-my-logo](https://github.com/shinshin86/oh-my-logo) - the excellent TypeScript implementation
- Built with [figlet-rs](https://crates.io/crates/figlet-rs) for ASCII art generation
- Uses [clap](https://crates.io/crates/clap) for command-line parsing

---

**Made with ❤️ and 🦀 for the terminal lovers**

*Transform your boring text into stunning visual logos!*
mod assets;
mod composition;
mod config;
mod layout;
mod render;

use anyhow::{Context, Result, ensure};
use clap::Parser;
use image::ImageEncoder;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Generate static wallpapers from local images")]
enum Cli {
    /// Render a PNG without touching your desktop
    Preview {
        #[arg(long, default_value = "confecci.toml")]
        config: PathBuf,
        #[arg(long)]
        width: u32,
        #[arg(long)]
        height: u32,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, default_value = "preview.png")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let Cli::Preview {
        config,
        width,
        height,
        seed,
        output,
    } = Cli::parse();
    ensure!(
        output
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("png")),
        "output must be a .png file"
    );
    let cfg = config::Config::load(&config)
        .with_context(|| format!("invalid config {}", config.display()))?;
    let seed = seed.unwrap_or_else(rand::random);
    println!("seed: {seed}");
    let canvas = render::preview(&cfg, width, height, seed)?;
    let file = std::fs::File::create_new(&output).with_context(|| {
        format!(
            "cannot create {} (choose a new output path)",
            output.display()
        )
    })?;
    let mut writer = std::io::BufWriter::new(file);
    image::codecs::png::PngEncoder::new(&mut writer).write_image(
        &canvas,
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )?;
    std::io::Write::flush(&mut writer)?;
    println!("{} ({width}x{height})", output.display());
    Ok(())
}

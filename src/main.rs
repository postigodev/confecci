mod assets;
#[cfg(any(windows, test))]
mod cache;
mod composition;
mod config;
#[cfg(windows)]
mod desktop;
mod layout;
mod render;
#[cfg(windows)]
mod scheduler;

use anyhow::{Context, Result, ensure};
use clap::Parser;
use image::ImageEncoder;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Generate static wallpapers from local images")]
enum Cli {
    /// List attached displays in physical pixels
    Monitors,
    /// Generate and apply one wallpaper per attached display
    Shuffle {
        #[arg(long, default_value = "confecci.toml")]
        config: PathBuf,
        #[arg(long)]
        seed: Option<u64>,
        /// Render and encode without touching the desktop or cache
        #[arg(long)]
        dry_run: bool,
    },
    /// Opt in to recurring shuffles in the current user's interactive session
    Schedule {
        #[arg(long, default_value = "confecci.toml")]
        config: PathBuf,
        #[arg(long,value_parser=clap::value_parser!(u32).range(1..=44640))]
        interval_minutes: Option<u32>,
    },
    /// Remove this user's recurring task
    Unschedule,
    /// Inspect this user's recurring task
    ScheduleStatus,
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
    match Cli::parse() {
        Cli::Preview {
            config,
            width,
            height,
            seed,
            output,
        } => preview(config, width, height, seed, output),
        #[cfg(windows)]
        Cli::Monitors => desktop::run(None),
        #[cfg(windows)]
        Cli::Shuffle {
            config,
            seed,
            dry_run,
        } => {
            let cfg = load(&config)?;
            desktop::run(Some((&cfg, seed.unwrap_or_else(rand::random), dry_run)))
        }
        #[cfg(windows)]
        Cli::Schedule {
            config,
            interval_minutes,
        } => {
            let cfg = load(&config)?;
            scheduler::register(
                &config,
                interval_minutes.unwrap_or(cfg.schedule.interval_minutes),
            )
        }
        #[cfg(windows)]
        Cli::Unschedule => scheduler::remove(),
        #[cfg(windows)]
        Cli::ScheduleStatus => scheduler::status(),
        #[cfg(not(windows))]
        _ => anyhow::bail!("this command requires Windows"),
    }
}

fn load(path: &std::path::Path) -> Result<config::Config> {
    config::Config::load(path).with_context(|| format!("invalid config {}", path.display()))
}

fn preview(
    config: PathBuf,
    width: u32,
    height: u32,
    seed: Option<u64>,
    output: PathBuf,
) -> Result<()> {
    ensure!(
        output
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("png")),
        "output must be a .png file"
    );
    let cfg = load(&config)?;
    let seed = seed.unwrap_or_else(rand::random);
    println!("seed: {seed}");
    let canvas = render::preview(&cfg, width, height, seed)?;
    let file = std::fs::File::create_new(&output).with_context(|| {
        format!(
            "cannot create {} (choose a new output path)",
            output.display()
        )
    })?;
    encode(&canvas, file)?;
    println!("{} ({width}x{height})", output.display());
    Ok(())
}

fn encode(canvas: &image::RgbaImage, file: impl std::io::Write) -> Result<()> {
    let (width, height) = canvas.dimensions();
    let mut writer = std::io::BufWriter::new(file);
    image::codecs::png::PngEncoder::new(&mut writer).write_image(
        canvas,
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )?;
    std::io::Write::flush(&mut writer)?;
    Ok(())
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    #[test]
    fn schedule_is_explicit_and_interval_is_bounded() {
        for interval in ["0", "44641", "-1"] {
            assert!(
                Cli::try_parse_from(["confecci", "schedule", "--interval-minutes", interval])
                    .is_err()
            );
        }
        assert!(matches!(
            Cli::try_parse_from(["confecci", "schedule"]).unwrap(),
            Cli::Schedule {
                interval_minutes: None,
                ..
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["confecci", "shuffle", "--dry-run", "--seed", "42"]).unwrap(),
            Cli::Shuffle {
                dry_run: true,
                seed: Some(42),
                ..
            }
        ));
        assert!(Cli::try_parse_from(["confecci"]).is_err());
    }
}

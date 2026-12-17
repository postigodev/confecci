use crate::{
    assets,
    config::{Config, color},
    layout,
};
use anyhow::{Context, Result, ensure};
use image::{Rgba, RgbaImage, imageops};
use rand::{
    Rng, SeedableRng,
    rngs::StdRng,
    seq::{IndexedRandom, SliceRandom},
};

pub fn preview(cfg: &Config, w: u32, h: u32, seed: u64) -> Result<RgbaImage> {
    layout::check_size(w, h)?;
    let mut rng = StdRng::seed_from_u64(seed);
    let [r, g, b] = color(
        cfg.background
            .palette
            .choose(&mut rng)
            .context("empty palette")?,
    )?;
    let a = &cfg.assets;
    let mut paths = assets::discover(&a.directory)?;
    ensure!(
        paths.len() >= a.min_count,
        "found {} assets, need at least {}",
        paths.len(),
        a.min_count
    );
    let n = rng.random_range(a.min_count..=a.max_count.min(paths.len()));
    paths.shuffle(&mut rng);
    paths.truncate(n);
    let sizes = paths
        .iter()
        .map(|p| assets::dimensions(p).with_context(|| format!("cannot inspect {}", p.display())))
        .collect::<Result<Vec<_>>>()?;
    let rects = layout::plan(&cfg.layout, w, h, &sizes, &mut rng)?;
    let mut canvas = RgbaImage::from_pixel(w, h, Rgba([r, g, b, 255]));
    for ((path, size), rect) in paths.iter().zip(sizes).zip(rects) {
        let mut src = assets::load(path, size)
            .with_context(|| format!("cannot decode {}", path.display()))?;
        // Filter premultiplied channels so invisible RGB never bleeds into edges.
        for pixel in src.pixels_mut() {
            let alpha = u16::from(pixel[3]);
            for c in &mut pixel.0[..3] {
                *c = ((u16::from(*c) * alpha + 127) / 255) as u8;
            }
        }
        let resized = imageops::resize(&src, rect.w, rect.h, imageops::FilterType::Triangle);
        for (x, y, pixel) in resized.enumerate_pixels() {
            let dst = canvas.get_pixel_mut(rect.x + x, rect.y + y);
            let remaining = 255 - u16::from(pixel[3]);
            for c in 0..3 {
                dst[c] =
                    pixel[c].saturating_add(((u16::from(dst[c]) * remaining + 127) / 255) as u8);
            }
        }
    }
    Ok(canvas)
}

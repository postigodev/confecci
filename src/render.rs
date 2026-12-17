use crate::{
    assets, composition,
    config::{Config, color},
    layout,
};
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage, imageops};
use rand::{SeedableRng, rngs::StdRng, seq::IndexedRandom};

pub fn preview(cfg: &Config, w: u32, h: u32, seed: u64) -> Result<RgbaImage> {
    generate(cfg, w, h, seed, None)
}

pub fn generate(
    cfg: &Config,
    w: u32,
    h: u32,
    seed: u64,
    background_seed: Option<u64>,
) -> Result<RgbaImage> {
    layout::check_size(w, h)?;
    let mut rng = StdRng::seed_from_u64(seed);
    // Always consume the same palette draw so sharing a color never changes geometry.
    let palette = &cfg.background.palette;
    let local = palette.choose(&mut rng).context("empty palette")?;
    let shared = background_seed.and_then(|s| palette.choose(&mut StdRng::seed_from_u64(s)));
    let [r, g, b] = color(shared.unwrap_or(local))?;
    let a = &cfg.assets;
    let mut paths = assets::discover(&a.directory)?;
    let kind = composition::select(cfg, &mut paths, &mut rng)?;
    let meta = paths.iter().map(|p| a.policy(p)).collect::<Vec<_>>();
    let sizes = paths
        .iter()
        .map(|p| assets::dimensions(p).with_context(|| format!("cannot inspect {}", p.display())))
        .collect::<Result<Vec<_>>>()?;
    let rects = composition::plan(&cfg.layout, kind, (w, h), &sizes, &meta, &mut rng)?;
    let mut canvas = RgbaImage::from_pixel(w, h, Rgba([r, g, b, 255]));
    for ((path, size), placement) in paths.iter().zip(sizes).zip(rects) {
        let mut src = assets::load(path, size)
            .with_context(|| format!("cannot decode {}", path.display()))?;
        // Filter premultiplied channels so invisible RGB never bleeds into edges.
        for pixel in src.pixels_mut() {
            let alpha = u16::from(pixel[3]);
            for c in &mut pixel.0[..3] {
                *c = ((u16::from(*c) * alpha + 127) / 255) as u8;
            }
        }
        let rect = placement.bounds;
        let (sw, sh) = placement.size;
        let resized = imageops::resize(&src, sw, sh, imageops::FilterType::Triangle);
        let resized = rotate(resized, placement);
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

// Backward mapping samples a transparent one-pixel border at rotated edges.
// The input stays premultiplied until it reaches the opaque canvas.
fn rotate(src: RgbaImage, p: composition::Placement) -> RgbaImage {
    if p.degrees == 0. {
        return src;
    }
    let (w, h) = src.dimensions();
    let mut padded = RgbaImage::new(w + 2, h + 2);
    imageops::replace(&mut padded, &src, 1, 1);
    drop(src);
    let (s, c) = p.degrees.to_radians().sin_cos();
    let (s, c) = (s as f32, c as f32);
    let r = p.bounds;
    RgbaImage::from_fn(r.w, r.h, |x, y| {
        let dx = x as f32 - (r.w - 1) as f32 * 0.5;
        let dy = y as f32 - (r.h - 1) as f32 * 0.5;
        let u = c * dx + s * dy + (w + 1) as f32 * 0.5;
        let v = c * dy - s * dx + (h + 1) as f32 * 0.5;
        imageops::interpolate_bilinear(&padded, u, v).unwrap_or(Rgba([0; 4]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_background_keeps_independent_layouts() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("confecci-colors-{}", rand::random::<u64>()));
        std::fs::create_dir(&dir)?;
        RgbaImage::from_pixel(10, 20, Rgba([255, 255, 255, 255])).save(dir.join("a.png"))?;
        let mut cfg = Config::parse(include_str!("../examples/procedural.toml"))?;
        cfg.assets.directory = dir.clone();
        let a = preview(&cfg, 320, 180, 11)?;
        let b = generate(&cfg, 320, 180, 12, Some(11))?;
        assert_eq!(a.get_pixel(0, 0), b.get_pixel(0, 0));
        assert_ne!(a, b);
        let mask = |img: &RgbaImage| img.pixels().map(|p| p.0 == [255; 4]).collect::<Vec<_>>();
        assert_eq!(mask(&b), mask(&preview(&cfg, 320, 180, 12)?));
        assert_eq!(b, generate(&cfg, 320, 180, 12, Some(11))?);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}

use crate::config::{Anchor, Layout, Mode};
use anyhow::{Result, ensure};
use rand::Rng;

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
impl Rect {
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

pub fn check_size(w: u32, h: u32) -> Result<()> {
    ensure!(
        w > 0 && h > 0 && w <= 16384 && h <= 16384 && u64::from(w) * u64::from(h) <= 40_000_000,
        "invalid dimensions {w}x{h}: maximum 16384 per side and 40 megapixels"
    );
    Ok(())
}

pub fn plan(
    layout: &Layout,
    w: u32,
    h: u32,
    sizes: &[(u32, u32)],
    rng: &mut impl Rng,
) -> Result<Vec<Rect>> {
    check_size(w, h)?;
    let side = w.min(h) as f64;
    let margin = (side * layout.margin).floor() as u32;
    let (width, height) = (w - 2 * margin, h - 2 * margin);
    let count = sizes.len() as u32;
    ensure!((1..=64).contains(&count), "expected 1 to 64 images");
    let scatter = matches!(layout.mode, Mode::Scatter);
    // Use compact square cells for clusters. Scatter partitions the entire
    // inset canvas when overlap is disabled, avoiding random retry loops.
    let cols = if scatter && layout.allow_overlap {
        1
    } else {
        ensure!(
            count.div_ceil(height) <= width,
            "too few pixels for this layout"
        );
        let aspect = if scatter {
            width as f64 / height as f64
        } else {
            1.0
        };
        ((count as f64 * aspect).sqrt().ceil() as u32)
            .clamp(count.div_ceil(height), width.min(count))
    };
    let rows = if scatter && layout.allow_overlap {
        1
    } else {
        count.div_ceil(cols)
    };
    ensure!(rows <= height, "too few pixels for this layout");
    let cell_w = width / cols;
    let cell_h = height / rows;
    let mut result = Vec::new();
    let mut x = 0;
    let mut y = 0;
    let mut row_height = 0;
    for (i, &(sw, sh)) in sizes.iter().enumerate() {
        check_size(sw, sh)?;
        let i = i as u32;
        let scale = rng.random_range(layout.min_scale..=layout.max_scale);
        let length = (side * scale).round().max(1.0);
        let factor = (length / sw.max(sh) as f64)
            .min(cell_w as f64 / sw as f64)
            .min(cell_h as f64 / sh as f64);
        let aw = (sw as f64 * factor).round().clamp(1.0, cell_w as f64) as u32;
        let ah = (sh as f64 * factor).round().clamp(1.0, cell_h as f64) as u32;
        if scatter {
            let row = if layout.allow_overlap { 0 } else { i / cols };
            result.push(Rect {
                x: margin + i % cols * cell_w + rng.random_range(0..=cell_w - aw),
                y: margin + row * cell_h + rng.random_range(0..=cell_h - ah),
                w: aw,
                h: ah,
            });
        } else {
            if i > 0 && i.is_multiple_of(cols) {
                y += row_height;
                row_height = 0;
                x = 0;
            }
            result.push(Rect { x, y, w: aw, h: ah });
            x += aw;
            if layout.allow_overlap {
                x -= aw / 8;
            }
            row_height = row_height.max(ah);
        }
    }
    if scatter {
        return Ok(result);
    }
    let group_w = result.iter().map(|r| r.x + r.w).max().unwrap();
    let group_h = y + row_height;
    for r in &mut result {
        if matches!(layout.mode, Mode::Center) {
            r.x += (width - group_w) / 2;
            r.y += (height - group_h) / 2;
        } else {
            if matches!(layout.anchor, Anchor::TopRight | Anchor::BottomRight) {
                r.x = width - r.x - r.w;
            }
            if matches!(layout.anchor, Anchor::BottomLeft | Anchor::BottomRight) {
                r.y = height - r.y - r.h;
            }
        }
        r.x += margin;
        r.y += margin;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};
    #[test]
    fn repeatable_and_in_bounds() {
        let mut l = crate::config::Config::parse(include_str!("../examples/confecci.toml"))
            .unwrap()
            .layout;
        for mode in [Mode::Scatter, Mode::Corner, Mode::Center] {
            l.mode = mode;
            for overlap in [true, false] {
                l.allow_overlap = overlap;
                for (w, h) in [(1920, 1080), (350, 900), (8, 8)] {
                    let sizes = [(3, 7), (1, 50), (100, 1), (5, 5), (12, 9)];
                    let run = || plan(&l, w, h, &sizes, &mut StdRng::seed_from_u64(12)).unwrap();
                    let rects = run();
                    assert_eq!(rects, run());
                    let m = (w.min(h) as f64 * l.margin) as u32;
                    for (i, a) in rects.iter().enumerate() {
                        assert!(a.x >= m && a.y >= m && a.x + a.w <= w - m && a.y + a.h <= h - m);
                        if !overlap {
                            for b in &rects[..i] {
                                assert!(
                                    a.x + a.w <= b.x
                                        || b.x + b.w <= a.x
                                        || a.y + a.h <= b.y
                                        || b.y + b.h <= a.y
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn dimensions() {
        for (w, h) in [(0, 1), (16385, 2), (8000, 8000)] {
            assert!(check_size(w, h).is_err());
        }
    }
}

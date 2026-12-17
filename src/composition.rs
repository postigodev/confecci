use crate::{
    config::{Anchor, Config, Layout, Metadata, Mode, Overlap},
    layout::{self, Rect},
};
use anyhow::{Result, ensure};
use rand::{
    Rng,
    seq::{IndexedRandom, SliceRandom},
};
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Solo,
    Compact,
    Loose,
    Balanced,
    Legacy,
}

pub fn select(cfg: &Config, paths: &mut Vec<PathBuf>, rng: &mut impl Rng) -> Result<Kind> {
    let a = &cfg.assets;
    let max = a.max_count.min(paths.len());
    let solo = a.min_count == 1 && paths.iter().any(|p| a.policy(p).solo);
    let group = max >= 2;
    ensure!(
        max >= a.min_count,
        "found {} assets, need at least {}",
        paths.len(),
        a.min_count
    );
    ensure!(
        solo || group,
        "no solo-eligible asset and group compositions are unavailable"
    );
    let kind = if matches!(cfg.layout.mode, Mode::Procedural) {
        let w = cfg.layout.weights;
        let choices = [
            (Kind::Solo, if solo { w.solo } else { 0 }),
            (Kind::Compact, if group { w.compact } else { 0 }),
            (Kind::Loose, if group { w.loose } else { 0 }),
            (Kind::Balanced, if group { w.balanced } else { 0 }),
        ];
        choices
            .choose_weighted(rng, |c| u64::from(c.1))
            .map(|c| c.0)
            .unwrap_or(if group { Kind::Compact } else { Kind::Solo })
    } else {
        Kind::Legacy
    };
    let min = a.min_count.max(if solo { 1 } else { 2 });
    let n = match kind {
        Kind::Solo => 1,
        Kind::Legacy => rng.random_range(min..=max),
        _ => rng.random_range(min.max(2)..=max),
    };
    if n == 1 {
        paths.retain(|p| a.policy(p).solo);
    }
    paths.shuffle(rng);
    paths.truncate(n);
    Ok(kind)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub bounds: Rect,
    pub size: (u32, u32),
    pub degrees: f64,
}
impl Placement {
    fn new(r: Rect, degrees: f64) -> Self {
        let (s, c) = degrees.to_radians().sin_cos();
        let extent = |a, b| (a as f64 * c.abs() + b as f64 * s.abs()).ceil() as u32;
        Self {
            bounds: Rect {
                w: extent(r.w, r.h),
                h: extent(r.h, r.w),
                ..r
            },
            size: (r.w, r.h),
            degrees,
        }
    }
}

fn can_overlap(l: &Layout, a: Metadata, b: Metadata) -> bool {
    l.allow_overlap && a.overlap != Overlap::Never && b.overlap != Overlap::Never
}

// A flipped template still relates the two regions, unlike independent x/y draws.
fn balanced(n: usize, rng: &mut impl Rng) -> Vec<(f64, f64)> {
    let mut points = if n == 2 {
        match rng.random_range(0..4) {
            0 => vec![(0.06, 0.48), (0.94, 0.52)],
            1 => vec![(0.16, 0.20), (0.84, 0.80)],
            2 => vec![(0., 0.), (1., 1.)],
            _ => vec![(0.02, 0.65), (0.71, 0.08)],
        }
    } else {
        let cols = (n as f64).sqrt().ceil() as usize;
        let rows = n.div_ceil(cols);
        (0..n)
            .map(|i| {
                let len = cols.min(n - i / cols * cols);
                let x = if len == 1 {
                    0.5
                } else {
                    (i % cols) as f64 / (len - 1) as f64
                };
                (
                    0.08 + 0.84 * x,
                    0.08 + 0.84 * (i / cols) as f64 / (rows - 1) as f64,
                )
            })
            .collect()
    };
    let flip_x = rng.random_bool(0.5);
    let flip_y = rng.random_bool(0.5);
    for (x, y) in &mut points {
        if flip_x {
            *x = 1. - *x;
        }
        if flip_y {
            *y = 1. - *y;
        }
        *x += rng.random_range(-0.045..=0.045);
        *y += rng.random_range(-0.065..=0.065);
    }
    points
}

fn cluster(
    items: &mut [Placement],
    kind: Kind,
    l: &Layout,
    meta: &[Metadata],
    area: Rect,
    rng: &mut impl Rng,
) {
    let loose = kind == Kind::Loose;
    let right = matches!(l.anchor, Anchor::TopRight | Anchor::BottomRight);
    let bottom = matches!(l.anchor, Anchor::BottomLeft | Anchor::BottomRight);
    let cols = (items.len() as f64).sqrt().ceil() as usize;
    let mut row_y = 0;
    for (row, chunk) in items.chunks_mut(cols).enumerate() {
        let mut x = 0;
        let mut prev_w = 0;
        let mut height = 0;
        for (col, item) in chunk.iter_mut().enumerate() {
            let i = row * cols + col;
            let r = &mut item.bounds;
            if col > 0 {
                let unit = r.w.min(prev_w) as f64;
                let gap = if loose {
                    rng.random_range(0.45..0.95)
                } else if can_overlap(l, meta[i - 1], meta[i]) {
                    rng.random_range(-0.28..0.09)
                } else {
                    rng.random_range(0.0..0.09)
                };
                x = (x as f64 + gap * unit).round() as u32;
            }
            let lift = if loose {
                if col % 2 == 0 {
                    rng.random_range(0.0..0.18)
                } else {
                    rng.random_range(0.38..0.85)
                }
            } else {
                rng.random_range(0.0..0.09)
            };
            let dy = (lift * r.h as f64).round() as u32;
            let y = row_y + dy;
            height = height.max(dy + r.h);
            r.x = area.x
                + if right {
                    area.w.saturating_sub(x + r.w)
                } else {
                    x
                };
            r.y = area.y
                + if bottom {
                    area.h.saturating_sub(y + r.h)
                } else {
                    y
                };
            x += r.w;
            prev_w = r.w;
        }
        row_y += height + if loose { height / 3 } else { 0 };
    }
}

// Reject invalid geometry before comparing soft overlap preferences.
fn score(items: &[Placement], area: Rect, l: &Layout, meta: &[Metadata]) -> Option<u32> {
    let mut score = 0;
    for (i, p) in items.iter().enumerate() {
        let r = p.bounds;
        if r.x < area.x
            || r.y < area.y
            || r.x + r.w > area.x + area.w
            || r.y + r.h > area.y + area.h
        {
            return None;
        }
        for (j, q) in items[..i].iter().enumerate() {
            let b = q.bounds;
            if !r.intersects(b) {
                continue;
            }
            if !can_overlap(l, meta[i], meta[j]) {
                return None;
            }
            let dx = (r.x + r.w).min(b.x + b.w) - r.x.max(b.x);
            let dy = (r.y + r.h).min(b.y + b.h) - r.y.max(b.y);
            if dx * dy * 3 > (r.w * r.h).min(b.w * b.h) {
                return None;
            }
            score += u32::from(meta[i].overlap == Overlap::Prefer)
                + u32::from(meta[j].overlap == Overlap::Prefer);
        }
    }
    Some(score)
}

pub fn plan(
    l: &Layout,
    kind: Kind,
    canvas: (u32, u32),
    sizes: &[(u32, u32)],
    meta: &[Metadata],
    rng: &mut impl Rng,
) -> Result<Vec<Placement>> {
    let (w, h) = canvas;
    let margin = (w.min(h) as f64 * l.margin).floor() as u32;
    let area = Rect {
        x: margin,
        y: margin,
        w: w - 2 * margin,
        h: h - 2 * margin,
    };
    let mut base = *l;
    if kind != Kind::Legacy {
        base.mode = Mode::Corner;
        base.allow_overlap = false;
    }
    if meta.iter().any(|m| m.overlap == Overlap::Never) {
        base.allow_overlap = false;
    }
    let slots = layout::plan(&base, w, h, sizes, rng)?;
    let flat = || slots.iter().map(|&r| Placement::new(r, 0.)).collect();
    if kind == Kind::Legacy && l.rotation_degrees == 0. {
        return Ok(flat());
    }
    let mut best = None;
    let mut best_score = None;
    let clustered = matches!(kind, Kind::Compact | Kind::Loose);
    for _ in 0..16 {
        let mut items = Vec::new();
        for &slot in &slots {
            let angle = rng.random_range(-l.rotation_degrees..=l.rotation_degrees);
            items.push(Placement::new(slot, angle));
        }
        if items
            .iter()
            .any(|p| p.bounds.w > area.w || p.bounds.h > area.h)
        {
            continue;
        }
        match kind {
            Kind::Balanced => {
                let points = balanced(items.len(), rng);
                for (p, (x, y)) in items.iter_mut().zip(points) {
                    let r = &mut p.bounds;
                    r.x = area.x + (x.clamp(0., 1.) * (area.w - r.w) as f64).round() as u32;
                    r.y = area.y + (y.clamp(0., 1.) * (area.h - r.h) as f64).round() as u32;
                }
            }
            Kind::Legacy => {
                for p in &mut items {
                    let r = &mut p.bounds;
                    r.x = r.x.min(area.x + area.w - r.w);
                    r.y = r.y.min(area.y + area.h - r.h);
                }
            }
            _ => cluster(&mut items, kind, l, meta, area, rng),
        }
        let value = score(&items, area, l, meta);
        if value > best_score {
            best_score = value;
            best = Some(items);
            if !meta.iter().any(|m| m.overlap == Overlap::Prefer) {
                break;
            }
        }
    }
    let mut items = best.unwrap_or_else(flat);
    // Opposite signs have identical extents. Bias only after jitter and packing.
    if clustered {
        let left = items.iter().map(|p| p.bounds.x).min().unwrap();
        let right = items.iter().map(|p| p.bounds.x + p.bounds.w).max().unwrap();
        for item in &mut items {
            let r = item.bounds;
            if rng.random_bool(0.8) {
                match (2 * r.x + r.w).cmp(&(left + right)) {
                    std::cmp::Ordering::Less => item.degrees = -item.degrees.abs(),
                    std::cmp::Ordering::Greater => item.degrees = item.degrees.abs(),
                    _ => {}
                }
            }
        }
    }
    Ok(items)
}

#[cfg(test)]
mod tests;

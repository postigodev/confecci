use super::*;
use rand::{SeedableRng, rngs::StdRng};

fn config() -> Config {
    Config::parse(include_str!("../../examples/procedural.toml")).unwrap()
}
fn rng(seed: u64) -> StdRng {
    StdRng::seed_from_u64(seed)
}
fn pair(kind: Kind, l: &Layout, meta: &[Metadata], seed: u64) -> Vec<Placement> {
    plan(
        l,
        kind,
        (1600, 1000),
        &[(200, 300); 2],
        meta,
        &mut rng(seed),
    )
    .unwrap()
}
#[test]
fn weights_and_eligibility() {
    let mut cfg = config();
    let paths = vec![PathBuf::from("a.png"), PathBuf::from("b.jpg")];
    cfg.assets.metadata.insert(
        "a.png".into(),
        Metadata {
            solo: false,
            ..Default::default()
        },
    );
    for (i, kind) in [Kind::Solo, Kind::Compact, Kind::Loose, Kind::Balanced]
        .into_iter()
        .enumerate()
    {
        let mut w = [0; 4];
        w[i] = 1;
        let [solo, compact, loose, balanced] = w;
        cfg.layout.weights = crate::config::Weights {
            solo,
            compact,
            loose,
            balanced,
        };
        for seed in 0..16 {
            let mut files = paths.clone();
            assert_eq!(select(&cfg, &mut files, &mut rng(seed)).unwrap(), kind);
            if kind == Kind::Solo {
                assert_eq!(files, [PathBuf::from("b.jpg")]);
            } else {
                assert_eq!(files.len(), 2);
            }
        }
    }
}
#[test]
fn incompatible_weights_fall_back_or_report_impossible_input() {
    let mut cfg = config();
    cfg.layout.weights.solo = 0;
    let mut files = vec![PathBuf::from("a")];
    assert_eq!(select(&cfg, &mut files, &mut rng(42)).unwrap(), Kind::Solo);
    cfg.assets.metadata.insert(
        "a".into(),
        Metadata {
            solo: false,
            ..Default::default()
        },
    );
    assert!(select(&cfg, &mut files, &mut rng(42)).is_err());
    files.push("b".into());
    cfg.assets.metadata.insert(
        "b".into(),
        Metadata {
            solo: false,
            ..Default::default()
        },
    );
    cfg.layout.weights = crate::config::Weights {
        solo: 1,
        compact: 0,
        loose: 0,
        balanced: 0,
    };
    assert_eq!(
        select(&cfg, &mut files, &mut rng(42)).unwrap(),
        Kind::Compact
    );
    assert_eq!(files.len(), 2);
}

#[test]
fn hard_constraints_for_every_mode() {
    let mut l = config().layout;
    let mut meta = [Metadata::default(); 5];
    for mode in [Mode::Corner, Mode::Center, Mode::Scatter, Mode::Procedural] {
        l.mode = mode;
        for allow in [true, false] {
            l.allow_overlap = allow;
            meta[1].overlap = if allow {
                Overlap::Never
            } else {
                Overlap::Prefer
            };
            for kind in [
                Kind::Compact,
                Kind::Loose,
                Kind::Balanced,
                Kind::Solo,
                Kind::Legacy,
            ] {
                if matches!(mode, Mode::Procedural) == (kind == Kind::Legacy) {
                    continue;
                }
                for seed in 0..32 {
                    let n = if kind == Kind::Solo { 1 } else { 5 };
                    let sizes = [(16, 9), (1, 4), (5, 5), (3, 2), (3, 8)];
                    let run = || {
                        plan(
                            &l,
                            kind,
                            (720, 1280),
                            &sizes[..n],
                            &meta[..n],
                            &mut rng(seed),
                        )
                        .unwrap()
                    };
                    let ps = run();
                    assert_eq!(ps, run());
                    for (i, p) in ps.iter().enumerate() {
                        assert!(p.degrees.abs() <= l.rotation_degrees);
                        let r = p.bounds;
                        assert!(r.x >= 32 && r.y >= 32 && r.x + r.w <= 688 && r.y + r.h <= 1248);
                        for (j, q) in ps[..i].iter().enumerate() {
                            if !allow || i == 1 || j == 1 {
                                assert!(!r.intersects(q.bounds));
                            }
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn cluster_spacing_bias_and_balanced_variation() {
    let l = config().layout;
    let meta = [Metadata::default(); 2];
    let mut outward = [0; 3];
    let mut diagonal = 0;
    let mut horizontal = 0;
    for seed in 0..128 {
        for (i, kind) in [Kind::Compact, Kind::Loose, Kind::Balanced]
            .into_iter()
            .enumerate()
        {
            let mut ps = pair(kind, &l, &meta, seed);
            ps.sort_by_key(|p| p.bounds.x);
            let (a, b) = (ps[0].bounds, ps[1].bounds);
            if ps[0].degrees < 0. && ps[1].degrees > 0. {
                outward[i] += 1;
            }
            let gap = b.x as i32 - (a.x + a.w) as i32;
            match kind {
                Kind::Compact => assert!(gap < 35),
                Kind::Loose => assert!(gap > 40),
                Kind::Balanced => {
                    assert!(gap > 450);
                    diagonal += usize::from(a.y.abs_diff(b.y) > 350);
                    horizontal += usize::from(a.y.abs_diff(b.y) < 120);
                }
                _ => unreachable!(),
            }
        }
    }
    assert!(outward[0] > 80 && outward[1] > 80 && outward[2] < 60);
    assert!(diagonal > 0 && horizontal > 0);
}
#[test]
fn prefer_is_soft_and_symmetric() {
    let l = config().layout;
    let prefer = Metadata {
        overlap: Overlap::Prefer,
        solo: true,
    };
    let never = Metadata {
        overlap: Overlap::Never,
        solo: true,
    };
    for seed in 0..32 {
        for meta in [
            [prefer, never],
            [never, prefer],
            [prefer, Metadata::default()],
        ] {
            let p = pair(Kind::Compact, &l, &meta, seed);
            assert_eq!(
                p[0].bounds.intersects(p[1].bounds),
                meta[1].overlap == Overlap::Allow
            );
        }
    }
}
#[test]
fn exhausted_rotation_attempts_use_flat_geometry() {
    let l = config().layout;
    let run = || {
        plan(
            &l,
            Kind::Compact,
            (2, 1),
            &[(1, 1); 2],
            &[Metadata::default(); 2],
            &mut rng(3),
        )
        .unwrap()
    };
    let items = run();
    assert_eq!(items, run());
    assert!(items.iter().all(|p| p.degrees == 0.));
    assert!(!items[0].bounds.intersects(items[1].bounds));
}

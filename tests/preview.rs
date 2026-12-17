use image::{Rgb, RgbImage, Rgba, RgbaImage};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new(count: usize) -> Self {
        let dir = std::env::temp_dir().join(format!("confecci-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("images")).unwrap();
        fs::write(
            dir.join("settings.toml"),
            format!(
                r##"
[background]
palette=["#0000FF"]
[assets]
directory="images"
min_count={count}
max_count={count}
[layout]
mode="corner"
anchor="bottom-right"
margin=0.1
min_scale=0.4
max_scale=0.4
"##
            ),
        )
        .unwrap();
        Self(dir)
    }
    fn run(&self, name: &str, width: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_confecci"))
            .args(["preview", "--config"])
            .arg(self.0.join("settings.toml"))
            .args([
                "--width", width, "--height", "10", "--seed", "777", "--output",
            ])
            .arg(self.0.join(name))
            .output()
            .unwrap()
    }
    fn render(&self, name: &str) -> RgbaImage {
        let output = self.run(name, "20");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        image::open(self.0.join(name)).unwrap().into_rgba8()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn procedural_rotation_replays_and_preserves_alpha() {
    let f = Fixture::new(1);
    let config = include_str!("../examples/procedural.toml")
        .replace("../assets", "images")
        .replace("max_count = 2", "max_count = 1")
        .replace("0.19", "0.75")
        .replace("0.29", "0.75")
        .replace("12.0", "45.0")
        .replace(
            "[layout]",
            "[assets.metadata.\"excluded.png\"]\nsolo = false\n[layout]",
        )
        .replace(
            "[\"#000000\", \"#29283C\", \"#54313C\", \"#173C35\"]",
            "[\"#0000FF\"]",
        );
    fs::write(f.0.join("settings.toml"), config).unwrap();
    fs::write(f.0.join("images/excluded.png"), b"not selected").unwrap();
    RgbaImage::from_pixel(48, 24, Rgba([255, 0, 0, 128]))
        .save(f.0.join("images/a.png"))
        .unwrap();
    let first = f.render("first.png");
    assert_eq!(first, f.render("again.png"));
    assert!(first.pixels().any(|p| p.0 == [128, 0, 127, 255]));
    assert!(first.pixels().any(|p| p[0] > 0 && p[0] < 128));
    assert!(
        first
            .pixels()
            .all(|p| p[1] == 0 && p[3] == 255 && p[0] as u16 + p[2] as u16 == 255)
    );
}

#[test]
fn alpha_aspect_and_anchor() {
    let f = Fixture::new(1);
    let mut input = RgbaImage::from_pixel(4, 2, Rgba([255, 0, 0, 128]));
    input.put_pixel(0, 0, Rgba([0, 255, 0, 0]));
    input.save(f.0.join("images/a.png")).unwrap();
    let result = f.render("a.png");
    assert_eq!(result.dimensions(), (20, 10));
    for (x, y, p) in result.enumerate_pixels() {
        let expected = if (15..19).contains(&x) && (7..9).contains(&y) && (x, y) != (15, 7) {
            [128, 0, 127, 255]
        } else {
            [0, 0, 255, 255]
        };
        assert_eq!(p.0, expected, "{x},{y}");
    }
}

#[test]
fn mixed_formats_and_stable_order() {
    let f = Fixture::new(3);
    let dir = f.0.join("images");
    RgbImage::from_pixel(8, 8, Rgb([250, 10, 0]))
        .save(dir.join("c.JPG"))
        .unwrap();
    RgbaImage::from_pixel(8, 8, Rgba([0, 255, 0, 128]))
        .save(dir.join("b.webp"))
        .unwrap();
    RgbaImage::from_pixel(8, 8, Rgba([255, 255, 255, 255]))
        .save(dir.join("a.png"))
        .unwrap();
    let result = f.render("one.png");
    assert!(result.pixels().any(|p| p.0 == [0, 128, 127, 255]));
    assert!(result.pixels().any(|p| p[0] > 230 && p[1] < 30));
    assert!(result.pixels().any(|p| p.0 == [255; 4]));
    fs::rename(dir.join("c.JPG"), dir.join("temp")).unwrap();
    fs::rename(dir.join("temp"), dir.join("c.JPG")).unwrap();
    assert_eq!(result, f.render("two.png"));
    assert!(!f.run("one.png", "20").status.success());
}

#[test]
fn full_hd_example_replays_generated_seed() {
    let f = Fixture::new(2);
    for (name, color) in [
        ("left.png", [255, 0, 0, 200]),
        ("right.webp", [0, 255, 0, 255]),
    ] {
        RgbaImage::from_pixel(64, 80, Rgba(color))
            .save(f.0.join("images").join(name))
            .unwrap();
    }
    let config = include_str!("../examples/confecci.toml").replace("../assets", "images");
    fs::write(f.0.join("settings.toml"), config).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_confecci"));
    command.current_dir(&f.0).args([
        "preview",
        "--config",
        "settings.toml",
        "--width",
        "1920",
        "--height",
        "1080",
    ]);
    let first = command.output().unwrap();
    assert!(first.status.success(), "{:?}", first);
    let stdout = String::from_utf8(first.stdout).unwrap();
    let seed = stdout
        .lines()
        .next()
        .unwrap()
        .strip_prefix("seed: ")
        .unwrap();
    let second = command
        .args(["--seed", seed, "--output", "replay.png"])
        .output()
        .unwrap();
    assert!(second.status.success(), "{:?}", second);
    let preview = f.0.join("preview.png");
    assert_eq!(image::image_dimensions(&preview).unwrap(), (1920, 1080));
    assert_eq!(
        fs::read(preview).unwrap(),
        fs::read(f.0.join("replay.png")).unwrap()
    );
}

#[test]
fn failures_leave_no_preview() {
    let f = Fixture::new(1);
    let check = |width, needle: &str| {
        let output = f.run("bad.png", width);
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains(needle),
            "{error}"
        );
        assert!(!f.0.join("bad.png").exists());
    };
    check("20000", "invalid dimensions");
    check("10", "no PNG");
    let dir = f.0.join("images");
    fs::write(dir.join("broken.png"), b"invalid").unwrap();
    check("10", "broken.png");
    fs::remove_file(dir.join("broken.png")).unwrap();
    RgbaImage::new(16385, 1).save(dir.join("huge.png")).unwrap();
    check("10", "invalid dimensions");
    fs::rename(dir, f.0.join("elsewhere")).unwrap();
    check("10", "asset directory");
}

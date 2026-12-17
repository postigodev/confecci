# Confecci

Confecci generates static wallpapers from local images and a color palette. The preview CLI renders one PNG on the CPU and exits. It never changes desktop settings.

## Quick start

Use stable Rust (tested with 1.92). From the repository root, put at least two PNG, JPEG or WebP files in `assets/` (create it if needed). Then run:

```sh
cargo run --release --locked -- preview --config examples/confecci.toml --width 1920 --height 1080 --seed 42 --output preview.png
```

Omit `--seed` for a fresh composition. The CLI prints the seed for replay. Keep the same build, dimensions, settings, filenames and file contents for reproducible output. Choose a new output path for each preview. Existing files are protected. Keep outputs outside the input folder.

## Configuration

Edit [examples/confecci.toml](examples/confecci.toml) or pass another TOML file with `--config` (default `confecci.toml`). Unknown fields are rejected.

- **background.palette** contains one or more quoted `#RRGGBB` colors. One entry is drawn per preview.
- **assets.directory** resolves relative to the TOML file. Only regular files in that directory are considered. Names are sorted before sampling without replacement. Counts must satisfy `1 <= min_count <= max_count <= 64`. The maximum is capped at the number available. Too few files or a corrupt selected image stops generation.
- **layout.mode** accepts `corner`, `center` or `scatter`. Corner packs from `top-left`, `top-right`, `bottom-left` or `bottom-right` (default anchor). Center aligns the group's bounding box to the canvas center.
- **layout.margin** is a fraction of the shorter canvas side in [0, 0.5). **min_scale** and **max_scale** specify the target longest asset side as a fraction of that same dimension in (0, 1]. Images shrink further when needed to fit their cells. Aspect ratios are rounded to whole pixels.
- **layout.allow_overlap** defaults to false. When enabled, adjacent images in a cluster overlap by about one eighth of the preceding image's width. Scatter samples the entire inset canvas when enabled and uses separate grid cells otherwise.

Canvas and input images are limited to 16,384 pixels per side and 40 million pixels each. Images are decoded one at a time. Alpha is premultiplied for resizing and composited onto the opaque background. Output defaults to `preview.png`.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The core is platform independent. Monitor discovery, desktop integration, scheduling and a GUI are outside this milestone.

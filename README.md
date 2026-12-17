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

## Procedural compositions

```sh
cargo run --release --locked -- preview --config examples/procedural.toml --width 1920 --height 1080 --seed 42 --output preview-42.png
```

The [procedural example](examples/procedural.toml) uses one or two images. Set relative integer weights in `[layout.weights]`. Defaults are solo 20, compact 35, loose 25 and balanced 20. To isolate a style, set its weight to 1 and all others to 0.

- **Solo** places one eligible image near the anchor.
- **Compact** packs rows near the anchor with slight vertical offsets and optional partial overlap.
- **Loose** opens gaps and staggers the images vertically.
- **Balanced** uses horizontal, diagonal, opposite-corner and asymmetric pairs. Larger groups use a jittered grid across the canvas.

Set `layout.rotation_degrees` to the maximum absolute angle (0-180, default 0). Cluster rotations favor outward tilts. Solo and balanced draw independently. Rotations use bilinear interpolation on premultiplied pixels.

Optional filename rules work across all modes. Match the exact filename and extension:

```toml
[assets.metadata."portrait.png"]
overlap = "never"
solo = false

[assets.metadata."texture.webp"]
overlap = "prefer"
```

Defaults are `overlap = "allow"` and `solo = true`. Global `allow_overlap = false` and either image's `never` take precedence over `prefer`. Bounds include transparent pixels. Legacy layouts disable overlap for the group if any selected image forbids it.

Only feasible archetypes enter the draw. If all feasible weights are zero, Confecci falls back to compact for a group or solo for one eligible image. Impossible count or eligibility constraints return an error. After at most 16 geometry attempts, a group can fall back to an unrotated layout within the margins. Keep the seed and input files fixed to replay the result.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The core is platform independent. Monitor discovery, desktop integration, scheduling and a GUI are outside this milestone.

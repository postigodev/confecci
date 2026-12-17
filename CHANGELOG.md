# Changelog

## [0.1.0](https://github.com/postigodev/confecci/releases/tag/v0.1.0) - 2026-12-17

### Added

- Seeded PNG previews from local PNG, JPEG and WebP images.
- TOML palettes, layered compositions, rotations and per-image rules.
- Per-monitor Windows wallpaper assignment with optional shared background colors.
- Opt-in scheduling with a windowless launcher, bounded logs and a 32-image cache.
- Portable Windows x64 packaging and Windows and Linux checks.

### Fixed during validation

- Empty device IDs no longer interrupt monitor discovery.
- Verified display counts allow safe cache rotation when Windows returns an empty placeholder.
- Scheduled runs use a separate launcher to suppress the console window.

### Verified on Windows

All 18 consecutive shuffles succeeded on two 1920 x 1080 displays. The cache rotated after 32 images, and scheduled changes ran without flashing a console window.

### Upgrading from a development build

Keep your personal configuration and images. Re-register any existing task from the final executable location using the [setup guide](SETUP.md).

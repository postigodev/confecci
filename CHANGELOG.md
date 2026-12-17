# Changelog

## Unreleased � 0.1.0 candidate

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

### Upgrading from a development build

Keep your personal configuration and images. Re-register any existing task from the final executable location using the [setup guide](SETUP.md).

# Contributing to Confecci

Start with a small, reproducible example. For rendering bugs, include the seed, dimensions, sanitized TOML and exact command. For display issues, include Windows version, display resolutions and scaling. Remove local paths and device IDs from logs.

Use synthetic test images or images you can share. Keep private inputs in `assets/`, personal settings in `confecci.toml` and previews in `preview*.png` at the project root. Inspect staged changes before pushing.

## Before opening a pull request

Run these commands from the repository root with stable Rust.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Keep rendering changes platform independent. Add a seeded regression test for layout changes. For desktop or scheduling changes, follow the [manual Windows checks](docs/windows.md#manual-verification-on-windows) in a test account. Report which checks ran and which remain unverified.

When dependencies change, update [third-party notices](THIRD_PARTY_NOTICES.txt) against the locked Windows x64 dependency graph. Run `./scripts/package.ps1` on Windows x64 and check the ZIP before distribution.

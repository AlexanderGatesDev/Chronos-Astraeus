# Chronos - Astraeus

A native Rust desktop widget inspired by the original Chronos clock. The dial, hands, orbital paths, and moving bodies are drawn directly in Rust; the clock uses the Mac's local time.

## Run

```sh
cargo run --release
```

The borderless widget stays above other windows. Drag anywhere on its surface to move it, use **Settings** to open a separate appearance window, and select **Save settings** to keep your choices between launches. Settings include Modern or Original clock face, the independent clock-face ring, orbit-ring visibility, color and width, each planet's size, color and orbit distance, and per-moon size, color, orbit distance, and ring options. Moon motion advances in discrete one-second ticks. The settings file is stored at `~/Library/Application Support/Chronos-Astraeus/settings.json`.

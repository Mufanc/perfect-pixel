# perfect-pixel

A Rust port of [perfectPixel](https://github.com/theamusing/perfectPixel) — auto-detect and refine pixel art images using FFT-based grid detection and edge refinement.

> **Warning**: This project was built entirely through vibe coding. It has not been thoroughly validated or battle-tested. Use at your own risk.

## Structure

This repository is a Cargo workspace with two crates:

- `lib/` — Core library (`perfect-pixel`), zero image-format dependencies
- `cli/` — Command-line tool (`ppcli`), built on top of the `image` crate

## CLI Usage

```bash
cargo run --bin ppcli -- input.png output.png
```

### Options

| Flag | Description | Default |
|------|-------------|---------|
| `-m, --method` | Sampling method: `center`, `median`, `majority` | `center` |
| `-g, --grid-size` | Force grid size, e.g. `64x64` | auto-detect |
| `--min-size` | Minimum pixel size | `4.0` |
| `--peak-width` | Peak detection width | `6` |
| `-r, --refine-intensity` | Grid refinement intensity | `0.25` |
| `--fix-square` | Force square output when grid is off by 1 | `true` |
| `--majority-samples` | Max samples for majority method | `128` |
| `--majority-iters` | K-means iterations for majority method | `6` |

## Library Usage

```rust
use perfect_pixel::{fix_image, Image, Options, SampleMethod};

struct MyImage { /* ... */ }
impl Image for MyImage {
    fn size(&self) -> (usize, usize) { /* ... */ }
    fn at(&self, x: usize, y: usize) -> [u8; 3] { /* ... */ }
}

let opts = Options {
    sample_method: SampleMethod::Center,
    ..Default::default()
};

let result = fix_image(&my_image, &opts).unwrap();
```

The `Image` trait is intentionally minimal so the library has no image-format dependencies:

```rust
pub trait Image {
    fn size(&self) -> (usize, usize);
    fn at(&self, x: usize, y: usize) -> [u8; 3];
}
```

## Sampling Methods

- **Center** — Sample the center pixel of each grid cell
- **Median** — Per-channel median of all pixels in the cell
- **Majority** — K-means (k=2) clustering to find the dominant color

## License

Same as the original project.

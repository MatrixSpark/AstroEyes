# 🔭 astroEyes

[![Build Status](https://img.shields.io/github/actions/workflow/status/user/astroEyes/ci.yml?branch=main&style=flat-square&logo=github&label=build)](https://github.com/user/astroEyes/actions)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Python](https://img.shields.io/badge/python-3.10%2B-blue?style=flat-square&logo=python&logoColor=white)](https://www.python.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.0.3-purple?style=flat-square)]()

Extracts astronomical images from UK Jodrell observatories, then enhances them with local upscaling and atmospheric deblurring.

![Orion Nebula](images/orion_nebula.jpg)

## ✨ Features

- 🌐 **Observatory scraping** — automated cron-based extraction of images from UK observatories (Jodrell Bank and more)
- 🔍 **Lanczos3 upscaling + unsharp mask** — 2× resolution enhancement using the Rust `image` crate
- 🌌 **Galaxy enhancement** — adaptive contrast (CLAHE-style) + asinh stretch for galaxy images
- 🏔️ **Morphological sharpening** — median-filter unsharp mask that preserves hard edges in structured nebulae
- **Wiener deconvolution** — Python-based atmospheric blur removal via `scipy`
- **HTTP server** — health-check endpoint with CORS support (axum)
- **Configurable scheduler** — cron expressions, per-observatory toggles, optional auto-enhance after fetch

## Quick start

```bash
# Build
cargo build

# Run the server + scheduler
cargo run
```

The server starts on port `3000` by default and the scheduler fetches images every 30 minutes.

## Image enhancement

### Upscale (Rust)

2× Lanczos3 upscale with unsharp mask sharpening:

```bash
cargo run --example enhance_orion_sample
```

This reads `images/orion_nebula.jpg` and writes the enhanced result to `enhanced_images/orion_nebula_enhanced.jpg`.

### Galaxy enhancement (Rust)

Adaptive contrast + asinh stretch for galaxy images:

```bash
cargo run --example enhance_galaxy_sample
```

Reads `images/ngc2275_galaxy.jpg` and writes to `enhanced_images/ngc2275_galaxy_enhanced.jpg`.

### Morphological sharpening (Rust)

Median-filter unsharp mask — preserves hard edges (dust columns, pillar boundaries) while sharpening fine detail:

```bash
cargo run --example enhance_pillars_sample
```

Reads `images/pillars_of_creation_2015.jpg` and writes to `enhanced_images/pillars_of_creation_enhanced.jpg`.

| Parameter | Default | Description |
|-----------|---------|-------------|
| `radius` | `3` | Median window half-size (7×7) — larger = smoother base |
| `amount` | `1.2` | Sharpening strength — 0 = none, 2+ = aggressive |

### Atmospheric deblur (Python)

Wiener deconvolution to remove atmospheric seeing blur:

```bash
pip install numpy scipy Pillow

python tools/wiener_deblur.py images/orion_nebula.jpg enhanced_images/orion_nebula_deblurred.jpg
```

Tunable parameters:

| Flag | Default | Description |
|------|---------|-------------|
| `--psf-sigma` | `2.0` | Gaussian PSF sigma — increase for heavier blur |
| `--snr` | `30` | Signal-to-noise ratio — lower = smoother, higher = sharper |

> **Note:** Wiener deconvolution is unsuitable for the Eagle Nebula Pillars image. The complex, high-contrast structure of the Pillars of Creation causes severe ringing artifacts with frequency-domain deconvolution. Use the Lanczos3 upscaler for that image instead.

## Configuration

All settings are read from environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | `3000` | HTTP server port |
| `IMAGE_DIR` | `./images` | Directory for downloaded images |
| `FETCH_CRON` | `0 */30 * * * *` | Cron expression for fetch schedule |
| `ENABLED_OBSERVATORIES` | `jodrell` | Comma-separated list of observatory IDs |
| `REQUEST_TIMEOUT_SECS` | `30` | HTTP request timeout |
| `ENHANCE_AFTER_FETCH` | `true` | Run Lanczos3 enhancement after each fetch |

## Project structure

```
samples/
  enhance_orion_sample.rs
  enhance_galaxy_sample.rs
  enhance_pillars_sample.rs
  start.rs
tests/
  enhance_sample_check.rs
  enhance_galaxy_sample_check.rs
tools/
  wiener_deblur.py
```

## Requirements

- Rust 1.75+
- Python 3.10+ (for deblurring only)

## License

MIT

# 🔭 astroEyes

[![Build Status](https://img.shields.io/github/actions/workflow/status/user/astroEyes/ci.yml?branch=main&style=flat-square&logo=github&label=build)](https://github.com/user/astroEyes/actions)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Python](https://img.shields.io/badge/python-3.10%2B-blue?style=flat-square&logo=python&logoColor=white)](https://www.python.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.0.3-purple?style=flat-square)]()

Extracts astronomical images from UK Jodrell observatories, then enhances them with local upscaling and atmospheric deblurring.

![Orion Nebula](images/orion_nebula.jpg)

![VHDL Waveforms](assets/README_wf1.png)
*GHDL simulation of the ADC12DJ3200 Rx digital backend — JESD204B lane sync, NCO/mixer downconversion and CIC decimation waveforms.*

## ✨ Features

- 🌐 **Observatory scraping** — automated cron-based extraction of images from UK observatories (Jodrell Bank and more)
- 🔍 **Lanczos3 upscaling + unsharp mask** — 2× resolution enhancement using the Rust `image` crate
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
cargo run --example enhance_sample
```

This reads `images/orion_nebula.jpg` and writes the enhanced result to `enhanced_images/orion_nebula_enhanced.jpg`.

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
src/
  main.rs              # Entry point — starts server + scheduler
  config.rs            # Environment-based configuration
  server.rs            # Axum HTTP server
  scheduler.rs         # Cron job for image extraction + enhancement
  storage.rs           # Image persistence
  observatory/         # Observatory scrapers
    jodrell.rs         # Jodrell Bank extractor
  enhancements/        # Image processing pipeline
    upscaler.rs        # Lanczos3 upscale + unsharp mask
tools/
  wiener_deblur.py     # Wiener deconvolution (Python)
samples/
  enhance_sample.rs    # Upscale a single image
images/                # Downloaded astronomical images
```

## Requirements

- Rust 1.75+
- Python 3.10+ (for deblurring only)

## License

MIT

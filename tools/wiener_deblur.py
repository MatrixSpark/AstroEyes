"""Wiener deconvolution for removing atmospheric blur from astronomical images.

Usage:
    python scripts/wiener_deblur.py <input> <output> [--psf-sigma 2.0] [--snr 30]
"""

from __future__ import annotations

import argparse
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.fft import fft2, ifft2, fftshift


def gaussian_psf(size: int, sigma: float) -> np.ndarray:
    """Create a 2-D Gaussian point-spread function (PSF)."""
    ax = np.arange(-size // 2, size // 2 + 1)
    xx, yy = np.meshgrid(ax, ax)
    psf = np.exp(-(xx**2 + yy**2) / (2.0 * sigma**2))
    return psf / psf.sum()


def wiener_deconvolve(
    image: np.ndarray,
    psf: np.ndarray,
    snr: float,
) -> np.ndarray:
    """Apply Wiener deconvolution to a single 2-D channel.

    Parameters
    ----------
    image : 2-D array (float64, range [0, 1])
    psf   : 2-D kernel (same dtype)
    snr   : estimated signal-to-noise ratio (higher = more aggressive)
    """
    h, w = image.shape
    psf_padded = np.zeros((h, w), dtype=np.float64)
    kh, kw = psf.shape
    y0 = h // 2 - kh // 2
    x0 = w // 2 - kw // 2
    psf_padded[y0 : y0 + kh, x0 : x0 + kw] = psf
    psf_padded = fftshift(psf_padded)

    G = fft2(image)
    H = fft2(psf_padded)

    # Wiener filter: H* / (|H|^2 + 1/SNR^2)
    H_conj = np.conj(H)
    wiener = H_conj / (np.abs(H) ** 2 + 1.0 / snr**2)

    result = np.real(ifft2(G * wiener))
    return np.clip(result, 0.0, 1.0)


def deblur_image(
    input_path: Path,
    output_path: Path,
    psf_sigma: float = 2.0,
    snr: float = 30.0,
) -> None:
    """Load an image, apply per-channel Wiener deconvolution, and save."""
    img = Image.open(input_path).convert("RGB")
    arr = np.asarray(img, dtype=np.float64) / 255.0

    psf_size = max(int(6 * psf_sigma) | 1, 3)  # at least 3×3
    psf = gaussian_psf(psf_size, psf_sigma)

    channels = []
    for c in range(3):
        deblurred = wiener_deconvolve(arr[:, :, c], psf, snr)
        channels.append(deblurred)

    result = np.stack(channels, axis=-1)
    result = (result * 255.0).clip(0, 255).astype(np.uint8)

    output_path.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(result).save(output_path, quality=95)
    print(f"Saved deblurred image to {output_path}")


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Wiener deconvolution for atmospheric blur removal"
    )
    parser.add_argument("input", type=Path, help="Input image path")
    parser.add_argument("output", type=Path, help="Output image path")
    parser.add_argument(
        "--psf-sigma",
        type=float,
        default=2.0,
        help="Gaussian PSF sigma (blur radius estimate, default: 2.0)",
    )
    parser.add_argument(
        "--snr",
        type=float,
        default=30.0,
        help="Signal-to-noise ratio estimate (default: 30)",
    )
    args = parser.parse_args()

    if not args.input.exists():
        raise FileNotFoundError(f"Input not found: {args.input}")

    deblur_image(args.input, args.output, args.psf_sigma, args.snr)


if __name__ == "__main__":
    main()

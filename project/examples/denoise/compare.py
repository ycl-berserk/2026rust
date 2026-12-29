"""Compare two filters on the same noisy kingfisher image."""

from pathlib import Path

import numpy as np
from PIL import Image

from v1.denoise import denoise as gaussian
from v2.denoise import denoise as bilateral

ROOT = Path(__file__).resolve().parent
SIGMA = 25
SEED = 42


def pixels(values):
    return np.clip(np.rint(values), 0, 255).astype(np.uint8)


def psnr(reference, sample):
    error = reference.astype(np.float64) - sample.astype(np.float64)
    return 10 * np.log10(255**2 / np.mean(error**2))


def main():
    with Image.open(ROOT / "reference.png") as image:
        reference = np.array(image.convert("RGB"))

    rng = np.random.default_rng(SEED)
    noisy = pixels(reference + rng.normal(0, SIGMA, reference.shape))
    outputs = [
        ("input.png", "Input", noisy),
        ("gaussian.png", "v1 Gaussian", pixels(gaussian(noisy.copy()))),
        ("bilateral.png", "v2 Bilateral", pixels(bilateral(noisy.copy()))),
    ]

    print(f"sigma={SIGMA}  seed={SEED}  RGB")
    for filename, label, result in outputs:
        Image.fromarray(result).save(ROOT / filename)
        print(f"{label:12} {psnr(reference, result):.2f} dB")


if __name__ == "__main__":
    main()

import numpy as np


def denoise(image):
    h, w, _ = image.shape
    pad = ((3, 3), (3, 3), (0, 0))
    src = np.pad(image, pad, "reflect")
    y, x = np.mgrid[-3:4, -3:4]
    k = np.exp(-(x**2 + y**2) / (2 * 1.5**2))
    out = np.zeros_like(image, float)
    for i, j in np.ndindex(7, 7):
        out += k[i, j] * src[i:i+h, j:j+w]
    return out / k.sum()

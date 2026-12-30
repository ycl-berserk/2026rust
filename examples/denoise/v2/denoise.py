import numpy as np


def denoise(image):
    x = image.astype(float)
    out, total = 0, 0
    for dy, dx, patch in neighbors(x):
        space = (dx**2 + dy**2) / 1.5**2
        color = (((patch-x)/50)**2).sum(2)
        w = np.exp(-0.5 * (space + color))
        out += patch * w[:, :, None]
        total += w
    return out / total[:, :, None]


def neighbors(x):
    h, w, _ = x.shape
    src = np.pad(x, ((3, 3), (3, 3), (0, 0)), mode="reflect")
    for i, j in np.ndindex(7, 7):
        yield i - 3, j - 3, src[i:i+h, j:j+w]

# 翠鸟去噪 · Kingfisher denoising

[返回 TCanvas](../../README.md) · [English](#run-it-in-tcanvas)

[高斯滤波](v1/denoise.py)和[双边滤波](v2/denoise.py)使用同一张含噪图。放大翠鸟眼睛上方的羽毛，再看看背景。哪一版保留的细节更多？哪一版的背景更平滑？

![高斯与双边滤波结果放在代码两侧，图钉标出同一簇羽毛](../../docs/assets/flow.png)

## 在画布上运行

在包含本仓库的节点上打开共享终端，从仓库根目录执行以下命令。建议使用独立的 Python 环境。NumPy 和 Pillow 仅用于这个示例。

```sh
cd examples/denoise
python -m pip install numpy pillow
python compare.py
```

1. 把生成的 `gaussian.png` 和 `bilateral.png` 拖到画布上。在两张图的同一处点击放置图钉。
2. 点「文件」挂载 `v2/denoise.py`，把窗口放在两张图之间。点第 9 行的行号，在标题栏打开评论，讨论颜色差异如何影响权重。
3. 试着把这一行的 `50` 改为 `80`。在挂载文件的节点按 `Ctrl+S` 或 `⌘S` 写回文件，在同一终端再次运行 `python compare.py`。把新的 `bilateral.png` 再拖上画布，和上一次并排比较。

## 参考输出 · Expected output

```text
sigma=25  seed=42  RGB
Input        20.69 dB
v1 Gaussian  24.39 dB
v2 Bilateral 27.16 dB
```

[比较脚本](compare.py)给同一张 [768 × 512 的合成参考图](reference.png)加入高斯噪声，再测量各幅图与参考图之间的峰值信噪比（PSNR）。分数越高，像素的均方误差越小。结果只针对这张图和这组参数。每次运行都会覆盖本目录下的 `input.png`、`gaussian.png` 和 `bilateral.png`。

## Run it in TCanvas

![Gaussian and bilateral outputs with the filter code and matching pins](../../docs/assets/flow-en.png)

Open a shared terminal on the node with this checkout. From the repository root, run the [commands above](#在画布上运行) in a Python environment. Only this example needs NumPy and Pillow.

1. Drag `gaussian.png` and `bilateral.png` onto the canvas. Pin the same patch of feathers above the eye in both images. Compare the detail there and the smoothness of the background.
2. Use **Mount** to open [v2/denoise.py](v2/denoise.py) between the images. Pin line 9 and use the comment button to discuss the color term.
3. Change `50` to `80` on that line. On the node that mounted the file, press `Ctrl+S` or `⌘S` to write it to disk. Run `python compare.py` again and drag the new `bilateral.png` next to the previous one.

The [script](compare.py) adds Gaussian noise to a synthetic [768 × 512 reference image](reference.png) and passes the same input to both filters. A higher PSNR means a lower mean squared pixel error on this image. Each run overwrites `input.png`, `gaussian.png` and `bilateral.png` in this directory.

The reference image was generated with OpenAI’s image generation tool for this experiment.

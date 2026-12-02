# hard_algo：用 IOI 级难题和真实测试点压模型

这里不是 A 的正式题目目录，而是**难题实验场**：拿 IOI / 集训队级题目和官方测试点，
让基线模型一次直出，用真实 `.in/.out` 判分，观察它在哪些算法族上翻车。
翻车后，再把题目压缩成 `gotcha/tasks/` 里的 `lib.rs + hidden tests` 形式。

## 目录

```text
experiments/hard_algo/
├── get_ioi_tests.py          # 从 IOI 2025 tests.zip 提取 triples Part I
├── run.py                    # 编译 candidate main.rs，跑全部 .in/.out
├── ask_and_run.py            # 把题面喂给模型，保存代码并判分
├── triples/
│   ├── statement.md          # 改编成标准 stdin/stdout 的题面
│   ├── data/                 # 转换后的测试点（gitignore，体积大）
│   └── candidates/           # 模型作答（gitignore）
└── obstacles/                # 预留：第二道 IOI 题
```

## 数据来源

- IOI 2025 官方题面与测试点：<https://ioinformatics.org/page/ioi-2025/60>
- 测试包：<https://ioinformatics.org/files/ioi2025tests.zip>（约 171 MB）
- IOI 题目按 CC-BY 发布；这里只保留**转换后的**输入输出，不提交原始 secret 字段。

下载后：

```powershell
python experiments/hard_algo/get_ioi_tests.py `
    --zip C:\path\to\ioi2025tests.zip
```

会把 `triples` 的 Part I 测试点转成：

```text
triples/data/<case>.in    # N 换行 H...
triples/data/<case>.out   # T 换行
```

## 跑一个候选

```powershell
python experiments/hard_algo/run.py `
    --problem triples `
    --candidate experiments\hard_algo\triples\candidates\xxx.rs `
    --timeout 5
```

输出：

```text
passed 42/106
  FAIL 1-01: OK got='0' expected='52'
  ...
```

## 让模型做

```powershell
$env:MIMO_API_KEY  = "..."
$env:MIMO_BASE_URL = "http://47.236.131.236/mGtaHKphEw7fkaeC/v1"
$env:MIMO_PROXY    = "http://127.0.0.1:7897"
python experiments\hard_algo\ask_and_run.py `
    --problem triples --runs 1 --timeout 5 --max-tokens 65536
```

注意：IOI 难题的思考经常超过 32k token；如果 `finish_reason = length`、`content = null`，
这本身也是一种“基线失败”（输出预算耗尽），但为了看算法能力，建议至少给 64k。

## 从难题变成 A 题

不要直接把 IOI 题面/测试点搬进 `gotcha/tasks/`（体积大、格式是 stdin/stdout、
而且容易变成“背题”）。建议：

1. 看模型在哪些子任务/算法族上错；
2. 把那个子问题改写成**一个函数/结构体**，题面只写必要规则；
3. 隐藏测试用**小数据暴力对拍 + 大数据 + 反例**，不要直接复制官方 `.in/.out`；
4. 正解先全绿，再跑 baseline 3 次。

## 已知结果

- 平凡候选（永远输出 0）：`passed 9/106`（正好是答案为 0 的测试点）。
- `triples` 全量（thinking 开、65k、HTTP 600s）：**超时，没有产出代码**。
  模型把预算全花在推导上，`finish_reason = length` / 客户端先超时。
- `triples` 小数据子任务（N≤2000、thinking 开、32k、HTTP 180s）：**同样超时**。
  说明这类 IOI 题的思考长度已经超过短超时能承受的范围。
- `triples` 小数据 + thinking 关 + 8k + 120s：**仍然超时**。
  说明当前网关的吞吐/队列也不适合长请求；不一定是模型不会做，而是请求在 120s 内没返回。
- `obstacles`：已转换 76 个测试点（388MB，gitignore），尚未喂模型。

> 结论：
> 1. IOI 级题目对“一次直出”的 baseline 来说，很多时候**不是写错，而是根本想不完/等不到**；
> 2. 当前网关对长请求很不稳定，做 hard-algo 实验时建议**短超时 + 后台 + 多次重试**，
>    或者换一个更快的模型/直连环境；
> 3. 如果 `why.md` 要讲 Rust 概念，更稳的还是把难题的某个子问题压缩成函数题，
>    用 hidden tests 抓具体错误；hard-algo 数据更适合用来**发现算法族弱点**。

#!/usr/bin/env python3
"""从 gotcha/playbook.json 随机组合出高难度题目的草稿。

用法：
    python gotcha/generate_task.py --seed 20261202 --count 3
    python gotcha/generate_task.py --seed 7 --out gotcha/generated

输出：
    gotcha/generated/<seed>-<i>-<archetype>-<concept>/
        brief.md     # 人看的题面草稿 + 测试清单
        meta.json    # 机器可读的组合结果
"""

from __future__ import annotations

import argparse
import json
import random
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent
PLAYBOOK = ROOT / "playbook.json"


def load_playbook() -> dict:
    return json.loads(PLAYBOOK.read_text(encoding="utf-8"))


def pick_many(rng: random.Random, items: list, count: int) -> list:
    if count >= len(items):
        return list(items)
    return rng.sample(items, count)


def render_brief(combo: dict) -> str:
    arch = combo["archetype"]
    concept = combo["concept"]
    constraints = combo["constraints"]
    edges = combo["edges"]
    drift = combo.get("drift")
    algo = combo.get("algo")
    shape = combo["shape"]
    hints = combo["hints"]

    lines: list[str] = []
    lines.append(f"# 题目草稿：{arch['name']} × {concept['name']}")
    lines.append("")
    lines.append("> 由 `gotcha/playbook.json` 随机组合生成。")
    lines.append("> 这是草稿：签名、规则和隐藏测试都需要人工补全，补全后必须让正解先全绿。")
    lines.append("")
    lines.append("## 1. 组合结果")
    lines.append("")
    lines.append(f"- **题型**：{arch['name']}（`{arch['id']}`）")
    lines.append(f"- **失败模式**：{arch['failure']}")
    lines.append(f"- **Rust 概念**：{concept['name']}（`{concept['id']}`）")
    lines.append(f"- **硬约束**：{'；'.join(c['name'] for c in constraints)}")
    lines.append(f"- **边界组**：{'；'.join(e['name'] for e in edges)}")
    if drift:
        lines.append(f"- **版本漂移**：`{drift['api']}`（{drift['version']}）")
        lines.append(f"  - 陷阱：{drift['trap']}")
    if algo:
        lines.append(f"- **算法族**：{algo['name']}（`{algo['id']}`）")
    lines.append(f"- **建议形状**：`{shape}`")
    lines.append("")
    lines.append("## 2. prompt.md 草稿")
    lines.append("")
    lines.append("实现下面这个 API（签名按题意补全，只输出 `lib.rs`）：")
    lines.append("")
    lines.append("```rust")
    lines.append(f"// TODO: 按“{shape}”补全签名")
    lines.append("```")
    lines.append("")
    lines.append("要求（每条都必须可判定，并且写进题面）：")
    lines.append("")
    index = 1
    for hint in hints:
        lines.append(f"{index}. {hint}")
        index += 1
    for constraint in constraints:
        lines.append(f"{index}. {constraint['name']}")
        index += 1
    for edge in edges:
        lines.append(f"{index}. 必须明确并正确处理：{edge['name']}")
        index += 1
    if drift:
        lines.append(f"{index}. 只能使用 Rust 1.91 的 `{drift['api']}`；旧签名/旧返回类型不得使用。")
        index += 1
    lines.append(f"{index}. 不得使用 `unsafe`；只能使用标准库。")
    index += 1
    lines.append(f"{index}. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。")
    lines.append("")
    lines.append("## 3. 隐藏测试清单")
    lines.append("")
    lines.append(f"- [ ] 覆盖题型要求：{arch['tests']}")
    for edge in edges:
        lines.append(f"- [ ] 至少 3 个用例覆盖「{edge['name']}」")
    for constraint in constraints:
        lines.append(f"- [ ] 能验证约束「{constraint['name']}」的测试（分配计数 / 编译期断言 / 多线程 / 精确字节等）")
    if drift:
        lines.append(f"- [ ] 旧签名会在编译期失败（`{drift['trap']}`）")
    if algo:
        lines.append(f"- [ ] 小数据用暴力对拍；大数据卡 {algo['name']} 的复杂度/反例")
    lines.append("- [ ] 正解跑隐藏测试全绿")
    lines.append("- [ ] 每个隐藏测试只测 `prompt.md` 写了的规则，不测没写的")
    lines.append("")
    lines.append("## 4. 难度旋钮")
    lines.append("")
    lines.append("如果基线 3 次全过，按顺序加：")
    lines.append("")
    lines.append("1. 把规则从现在的条数加到 10–12 条，每条都可判定；")
    lines.append("2. 增加边界组（尤其是极端值、Unicode、重入、容量 0）；")
    lines.append("3. 加硬约束（零分配 / O(1) 空间 / Send+Sync / 稳定 / 不得 Clone）；")
    lines.append("4. 改成版本漂移：题面只写行为，签名强制新类型/新签名；")
    lines.append("5. 换更难算法族（贪心 → 反例贪心；DP → 树形/状压/数位；图 → SCC/2-SAT/匹配）。")
    lines.append("")
    lines.append("## 5. 公平性检查")
    lines.append("")
    lines.append("- [ ] 题面没有矛盾，没有故意漏信息；")
    lines.append("- [ ] 没有要求 `unsafe`；")
    lines.append("- [ ] 外部 crate（如果有）在题面里写了版本；")
    lines.append("- [ ] `Cargo.toml` 写清楚 `rust-version`；")
    lines.append("- [ ] 正解先全绿，再跑 baseline。")
    lines.append("")
    lines.append("## 6. 验证")
    lines.append("")
    lines.append("```powershell")
    lines.append("cd final\\rbench")
    lines.append(f"cargo run --release --bin judge -- ..\\..\\gotcha\\tasks\\<task> ..\\..\\gotcha\\tasks\\<task>\\src\\lib.rs")
    lines.append("$env:MIMO_API_KEY = \"...\"")
    lines.append(f"cargo run --release --bin baseline -- ..\\..\\gotcha\\tasks\\<task> --runs 3")
    lines.append("```")
    lines.append("")
    lines.append("3 次里至少 2 次 `COMPILE_ERROR` / `TEST_FAIL` / `TIMEOUT`，才算有效。")
    lines.append("")
    return "\n".join(lines)


def build_combo(rng: random.Random, playbook: dict, prefer: str | None = None) -> dict:
    archetypes = playbook["archetypes"]
    if prefer:
        matching = [item for item in archetypes if item["id"] == prefer]
        archetype = rng.choice(matching or archetypes)
    else:
        archetype = rng.choice(archetypes)

    concept = rng.choice(playbook["concepts"])
    constraints = pick_many(rng, playbook["constraints"], rng.choice([2, 2, 3]))
    edges = pick_many(rng, playbook["edge_groups"], 3)
    shape = rng.choice(playbook["task_shapes"])

    drift = None
    if archetype["id"] == "drift" or rng.random() < 0.3:
        drift = rng.choice(playbook["api_drifts"])

    algo = None
    if archetype["id"] == "livecode":
        algo = rng.choice(playbook["algo_families"])

    hints = playbook.get("concept_hints", {}).get(concept["id"])
    if not hints:
        hints = ["必须把该概念的关键边界写进题面"]

    return {
        "archetype": archetype,
        "concept": concept,
        "constraints": constraints,
        "edges": edges,
        "shape": shape,
        "drift": drift,
        "algo": algo,
        "hints": hints,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="从 playbook 随机组合高难度题")
    parser.add_argument("--seed", type=int, default=None, help="随机种子（默认当前时间）")
    parser.add_argument("--count", type=int, default=1, help="生成几道草稿")
    parser.add_argument("--out", type=str, default=str(ROOT / "generated"), help="输出目录")
    parser.add_argument("--prefer", type=str, default=None, help="优先题型 id（如 evalplus / livecode）")
    args = parser.parse_args()

    seed = args.seed if args.seed is not None else int(time.time())
    rng = random.Random(seed)
    playbook = load_playbook()
    out_root = Path(args.out)
    out_root.mkdir(parents=True, exist_ok=True)

    for index in range(args.count):
        combo = build_combo(rng, playbook, args.prefer)
        slug = f"{seed}-{index:02d}-{combo['archetype']['id']}-{combo['concept']['id']}"
        target = out_root / slug
        target.mkdir(parents=True, exist_ok=True)

        (target / "brief.md").write_text(render_brief(combo), encoding="utf-8")
        meta = {
            "seed": seed,
            "index": index,
            "archetype": combo["archetype"]["id"],
            "concept": combo["concept"]["id"],
            "constraints": [item["id"] for item in combo["constraints"]],
            "edges": [item["id"] for item in combo["edges"]],
            "shape": combo["shape"],
            "drift": combo["drift"]["id"] if combo["drift"] else None,
            "algo": combo["algo"]["id"] if combo["algo"] else None,
        }
        (target / "meta.json").write_text(
            json.dumps(meta, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
        print(f"{combo['archetype']['name']} × {combo['concept']['name']} -> {target}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())

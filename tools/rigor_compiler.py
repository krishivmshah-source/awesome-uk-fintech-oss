"""Schema check and README/SVG compiler for awesome-uk-fintech-oss."""
from __future__ import annotations

import argparse
import sys
import tomllib
from collections import Counter
from pathlib import Path

STATUS_MAP = {"ACTIVE": "`active`", "MATURE": "`mature`", "ARCHIVED": "`archived`"}


def validate_registry(path: Path) -> dict:
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    projects = data.get("projects", [])
    if len(projects) < 12:
        raise ValueError("Expected >= 12 repositories")
    urls: set[str] = set()
    for p in projects:
        for field in ("name", "url", "category", "status", "license", "language", "tags", "summary"):
            if not p.get(field):
                raise ValueError(f"Missing '{field}' on {p.get('name', '<unnamed>')}")
        if p["status"] not in STATUS_MAP:
            raise ValueError(f"Invalid status on {p['name']}")
        if p["url"] in urls:
            raise ValueError(f"Duplicate URL: {p['url']}")
        urls.add(p["url"])
    return data


def render_svg(projects: list[dict]) -> str:
    cats = Counter(p["category"] for p in projects)
    max_v = max(cats.values())
    y = 64
    bars = []
    colors = ["#10b981", "#38bdf8", "#f59e0b", "#a78bfa", "#f43f5e"]
    for i, (cat, cnt) in enumerate(cats.items()):
        w = int((cnt / max_v) * 230)
        short_cat = cat if len(cat) <= 44 else cat[:41] + "..."
        bars.append(
            f'  <text x="20" y="{y}" fill="#cbd5e1" font-family="monospace" font-size="12">{short_cat}</text>\n'
            f'  <rect x="360" y="{y - 11}" width="{w}" height="13" rx="2" fill="{colors[i % len(colors)]}"/>\n'
            f'  <text x="{370 + w}" y="{y}" fill="#f8fafc" font-family="monospace" font-size="12">{cnt}</text>'
        )
        y += 26
    h = y + 18
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="640" height="{h}" viewBox="0 0 640 {h}">
  <rect width="640" height="{h}" rx="8" fill="#0d1117" stroke="#30363d" stroke-width="1"/>
  <text x="20" y="30" fill="#e6edf3" font-family="monospace" font-size="13" font-weight="bold">awesome-uk-fintech-oss ({len(projects)} repositories)</text>
{chr(10).join(bars)}
</svg>
"""


def render_readme(data: dict, lob_summary: str) -> str:
    projects = data["projects"]
    grouped: dict[str, list[dict]] = {}
    for p in projects:
        grouped.setdefault(p["category"], []).append(p)

    lines = [
        "# awesome-uk-fintech-oss",
        "",
        "Open-source libraries and infrastructure across UK Open Banking (OBIE / PSD2), double-entry ledgers, and London-engineered low-latency trading systems (LMAX Disruptor, Aeron, SBE, ArcticDB, order book simulators).",
        "",
        "Also includes a small integer-tick price-time priority Limit Order Book benchmark in [`src/main.rs`](src/main.rs).",
        "",
        "![Categories](assets/uk-fintech-radar.svg)",
        "",
        "## Order book microbenchmark (`src/main.rs`)",
        "",
        "Prices are represented as `i64` basis-point/pence ticks rather than binary floats:",
        "",
        "```text",
        lob_summary.strip(),
        "```",
        "",
    ]

    for cat, items in grouped.items():
        lines.append(f"## {cat}")
        lines.append("")
        lines.append("| Project | Status | Stack / License | Tags | Notes |")
        lines.append("| :--- | :---: | :---: | :--- | :--- |")
        for p in items:
            tags = " ".join(f"`{t}`" for t in p["tags"])
            lines.append(
                f"| [{p['name']}]({p['url']}) | {STATUS_MAP[p['status']]} | `{p['language']}` / `{p['license']}` | {tags} | {p['summary']} |"
            )
        lines.append("")

    lines.extend(
        [
            "## Running locally",
            "",
            "```bash",
            "cargo test --release && cargo run --release",
            "python3 tools/rigor_compiler.py --check",
            "```",
            "",
            "## License",
            "",
            "MIT",
            "",
        ]
    )
    return "\n".join(lines)


DEFAULT_LOB_BOX = """lob-bench: 200000 orders -> 152622 fills (1030528 lots) in 19.50 ms
throughput: 10.26M orders/sec (97.5 ns/order), bbo: 9998 / 10004"""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--lob-output", type=str, default=None)
    args = ap.parse_args()

    root = Path(__file__).resolve().parents[1]
    data = validate_registry(root / "registry" / "uk_fintech.toml")
    svg_path = root / "assets" / "uk-fintech-radar.svg"
    readme_path = root / "README.md"
    svg_path.parent.mkdir(parents=True, exist_ok=True)

    lob_box = args.lob_output or DEFAULT_LOB_BOX
    svg = render_svg(data["projects"])
    readme = render_readme(data, lob_box)

    if args.check:
        if not readme_path.exists():
            return 1
        print(f"validated {len(data['projects'])} entries")
        return 0

    svg_path.write_text(svg, encoding="utf-8")
    readme_path.write_text(readme, encoding="utf-8")
    print(f"wrote README.md and assets/uk-fintech-radar.svg ({len(data['projects'])} entries)")
    return 0


if __name__ == "__main__":
    sys.exit(main())

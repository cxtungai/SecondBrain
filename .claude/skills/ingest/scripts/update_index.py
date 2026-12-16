#!/usr/bin/env python3
"""Regenerate knowledge/INDEX.md and optionally append an entry to knowledge/LOG.md.

Follows the Karpathy LLM Wiki pattern:
- knowledge/INDEX.md: content-oriented 1-line-per-note catalog for fast AI/skill discovery.
- knowledge/LOG.md: chronological append-only log (`## [YYYY-MM-DD] <action> | <title>`).
"""
from __future__ import annotations

import argparse
import datetime as dt
import re
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[4]
KNOWLEDGE_DIR = REPO_ROOT / "knowledge"


def _parse_frontmatter(text: str) -> dict[str, Any]:
    if not text.startswith("---"):
        return {}
    parts = text.split("---", 2)
    if len(parts) < 3:
        return {}
    fm: dict[str, Any] = {}
    in_research = False
    for line in parts[1].splitlines():
        if re.match(r"^[a-zA-Z0-9_-]+:", line):
            in_research = line.startswith("research:")
            k, _, v = line.partition(":")
            v = v.strip().split(" #", 1)[0].strip()
            if k == "research" and v.startswith("{") and v.endswith("}"):
                in_research = False
                for pair in v[1:-1].split(","):
                    if ":" in pair:
                        rk, _, rv = pair.partition(":")
                        fm[f"research.{rk.strip()}"] = rv.strip().strip('"').strip("'")
            elif k != "research":
                fm[k.strip()] = v.strip('"').strip("'")
        elif in_research and re.match(r"^\s+[a-zA-Z0-9_-]+:", line):
            k, _, v = line.strip().partition(":")
            v = v.strip().split(" #", 1)[0].strip().strip('"').strip("'")
            fm[f"research.{k.strip()}"] = v
    return fm


def build_index(knowledge_dir: Path) -> str:
    rows_pub: list[dict[str, str]] = []
    rows_inbox: list[dict[str, str]] = []

    for md in sorted(knowledge_dir.rglob("*.md")):
        rel = md.relative_to(knowledge_dir).as_posix()
        if rel in ("INDEX.md", "LOG.md") or rel.startswith("_templates/") or md.name.startswith("_"):
            continue
        fm = _parse_frontmatter(md.read_text(encoding="utf-8", errors="ignore"))
        if not fm.get("title"):
            continue
        mode = fm.get("research.mode") or "evergreen"
        valid_until = fm.get("research.valid_until") or ""
        if valid_until in ("", "null", "None"):
            valid_until = "all-time" if mode == "evergreen" else "—"
        summary = (fm.get("summary") or "").replace("|", "/").replace("\n", " ").strip()
        if len(summary) > 130:
            summary = summary[:127].rstrip() + "..."
        row = {
            "slug": md.stem,
            "path": f"knowledge/{rel}",
            "title": fm.get("title", md.stem).replace("|", "/"),
            "type": fm.get("type", "concept"),
            "mode": mode,
            "valid_until": valid_until,
            "status": fm.get("status", "draft"),
            "summary": summary,
        }
        if rel.startswith("_inbox/"):
            rows_inbox.append(row)
        elif row["status"] == "verified":
            rows_pub.append(row)

    def render_table(rows: list[dict[str, str]]) -> str:
        if not rows:
            return "_Chưa có ghi chú._\n"
        lines = [
            "| Slug | Tiêu đề | Loại | Chế độ | Hạn dùng | Trạng thái | Tóm tắt 1 dòng |",
            "| :--- | :--- | :--- | :--- | :--- | :--- | :--- |",
        ]
        for r in rows:
            lines.append(
                f"| `{r['slug']}` | {r['title']} | `{r['type']}` | `{r['mode']}` | `{r['valid_until']}` | `{r['status']}` | {r['summary']} |"
            )
        return "\n".join(lines) + "\n"

    today = dt.date.today().isoformat()
    return (
        "# INDEX — Mục lục Kho Tri Thức SecondBrain\n\n"
        f"> Tự động sinh ngày `{today}` ({len(rows_pub)} ghi chú công khai · {len(rows_inbox)} bản nháp trong `_inbox/`). "
        "Mọi skill ngoài (`content-studio-skill`, `/seo-article`, `/write-content`...) nên đọc file này trước để định vị đúng bài cần mở.\n\n"
        "## Ghi chú công khai\n\n"
        f"{render_table(rows_pub)}\n"
        "## Bản nháp chờ duyệt (`knowledge/_inbox/`)\n\n"
        f"{render_table(rows_inbox)}"
    )


def append_log(log_path: Path, entry: str, detail: str = "") -> None:
    today = dt.date.today().isoformat()
    if not log_path.exists():
        log_path.write_text("# LOG — Nhật ký biến động kho tri thức\n\n", encoding="utf-8")
    block = f"## [{today}] {entry.strip()}\n"
    if detail.strip():
        block += f"- {detail.strip()}\n"
    block += "\n"
    with log_path.open("a", encoding="utf-8") as fh:
        fh.write(block)


def main() -> int:
    parser = argparse.ArgumentParser(description="Regenerate knowledge/INDEX.md and append to knowledge/LOG.md.")
    parser.add_argument("--knowledge-dir", default=str(KNOWLEDGE_DIR))
    parser.add_argument("--log", default="", help="Optional log entry, e.g. 'ingest | Price Action (evergreen)'")
    parser.add_argument("--detail", default="", help="Optional bullet detail for the log entry")
    args = parser.parse_args()

    kdir = Path(args.knowledge_dir)
    index_path = kdir / "INDEX.md"
    index_path.write_text(build_index(kdir), encoding="utf-8")
    if args.log.strip():
        append_log(kdir / "LOG.md", args.log, args.detail)
    print(f"OK updated {index_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

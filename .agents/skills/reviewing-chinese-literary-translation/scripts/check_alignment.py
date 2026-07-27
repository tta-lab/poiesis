#!/usr/bin/env python3

import argparse
import re
from pathlib import Path


def paragraphs(path: Path) -> list[str]:
    text = path.read_text(encoding="utf-8-sig")
    return [part.strip() for part in re.split(r"(?:\r?\n){2,}", text) if part.strip()]


def opens_dialogue(text: str) -> bool:
    return text.lstrip().startswith(("“", '"'))


def draft_opens_quote(text: str) -> bool:
    return text.lstrip().startswith(("“", '"'))


def draft_closes_quote(text: str) -> bool:
    if text.count("“") > text.count("”"):
        return False
    return text.count('"') % 2 == 0


def check(source: list[str], draft: list[str]) -> list[str]:
    issues: list[str] = []
    if len(source) != len(draft):
        issues.append(f"paragraph count differs: source={len(source)} draft={len(draft)}")

    for index, (source_paragraph, draft_paragraph) in enumerate(
        zip(source, draft), start=1
    ):
        label = f"P{index:03d}"
        if opens_dialogue(source_paragraph) and not draft_opens_quote(draft_paragraph):
            issues.append(f"{label}: missing opening dialogue quote")
        if opens_dialogue(source_paragraph) and not draft_closes_quote(draft_paragraph):
            issues.append(f"{label}: unbalanced dialogue quotes")

    return issues


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Check paragraph alignment and dialogue quote boundaries."
    )
    parser.add_argument("source", type=Path)
    parser.add_argument("draft", type=Path)
    args = parser.parse_args()

    issues = check(paragraphs(args.source), paragraphs(args.draft))
    if issues:
        print("MECHANICAL CHECK: FAIL")
        for issue in issues:
            print(issue)
        return 1

    print("MECHANICAL CHECK: PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

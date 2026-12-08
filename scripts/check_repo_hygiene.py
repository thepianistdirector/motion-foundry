#!/usr/bin/env python3
"""Validate Motion Foundry repository hygiene and contributor-readiness invariants."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

REQUIRED_FILES = [
    "README.md",
    "ROADMAP.md",
    "AGENTS.md",
    "AGENT-WORK.md",
    "CONTRIBUTING.md",
    "PROGRESS.md",
    "BLOCKERS.md",
    "LICENSE",
    "skills/motion-foundry-contribution/SKILL.md",
    ".github/review-models.json",
]

REQUIRED_REVIEW_MODELS = {
    "claude-opus-5-5": "anthropic",
    "gpt-6.2-astra": "openai",
    "gemini-4-neon": "google",
    "gemini-4-neon-high": "google",
    "gemini-4-neon-medium": "google",
}

LOCAL_PATH_PATTERNS = [
    re.compile(r"/Users/[A-Za-z0-9._-]+/"),
    re.compile(r"C:\\Users\\[A-Za-z0-9._-]+\\"),
]


def check_required_files(errors: list[str]) -> None:
    for rel in REQUIRED_FILES:
        path = ROOT / rel
        if not path.is_file():
            errors.append(f"Missing required file: {rel}")
        elif path.stat().st_size == 0:
            errors.append(f"Required file is empty: {rel}")


def check_license(errors: list[str]) -> None:
    path = ROOT / "LICENSE"
    if not path.is_file():
        return
    text = path.read_text(encoding="utf-8")
    if not text:
        errors.append("LICENSE is empty")
        return
    if text[0].isspace():
        errors.append("LICENSE starts with leading whitespace")
    for expected in (
        "GNU AFFERO GENERAL PUBLIC LICENSE",
        "Version 3, 19 November 2007",
        "Free Software Foundation, Inc.",
    ):
        if expected not in text:
            errors.append(f"LICENSE is missing expected AGPL-3.0 text: {expected!r}")


def check_readme(errors: list[str]) -> None:
    path = ROOT / "README.md"
    if not path.is_file():
        return
    text = path.read_text(encoding="utf-8")
    lower = text.lower()
    if "tanduna.com" not in lower:
        errors.append("README.md must link or reference tanduna.com")
    if "pull request" not in lower and "github pr" not in lower:
        errors.append("README.md must explain how to contribute via a GitHub PR")
    if "cli" not in lower:
        errors.append("README.md must describe the headless CLI engine alongside the desktop studio")


def check_roadmap(errors: list[str]) -> None:
    path = ROOT / "ROADMAP.md"
    if not path.is_file():
        return
    text = path.read_text(encoding="utf-8")
    lower = text.lower()
    checks = [
        ("12-month", "ROADMAP.md must state the 12-month north star"),
        ("webassembly", "ROADMAP.md must reflect sandboxed WebAssembly/JS plugins in scope"),
        ("out of scope", "ROADMAP.md must explicitly state year-1 out-of-scope items"),
        ("engineering teams", "ROADMAP.md must state the primary audience (engineering teams and AI agents)"),
    ]
    for needle, msg in checks:
        if needle not in lower:
            errors.append(msg)


def check_review_models(errors: list[str]) -> None:
    path = ROOT / ".github/review-models.json"
    if not path.is_file():
        return
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        errors.append(f".github/review-models.json is invalid JSON: {exc}")
        return
    models = data.get("models")
    if not isinstance(models, dict):
        errors.append(".github/review-models.json must contain a 'models' object")
        return
    for model_id, family in REQUIRED_REVIEW_MODELS.items():
        if models.get(model_id) != family:
            errors.append(
                f".github/review-models.json must map {model_id!r} to {family!r}"
            )


def check_no_local_paths(errors: list[str]) -> None:
    self_path = Path(__file__).resolve()
    for path in ROOT.rglob("*"):
        if not path.is_file():
            continue
        if ".git" in path.parts:
            continue
        if path.resolve() == self_path:
            continue
        if path.suffix.lower() not in {".md", ".json", ".yml", ".yaml", ".py", ".rs", ".ts", ".tsx", ".toml"}:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        for pat in LOCAL_PATH_PATTERNS:
            if pat.search(text):
                rel = path.relative_to(ROOT)
                errors.append(f"Local machine filesystem path detected in {rel}")
                break


def main() -> int:
    errors: list[str] = []
    check_required_files(errors)
    check_license(errors)
    check_readme(errors)
    check_roadmap(errors)
    check_review_models(errors)
    check_no_local_paths(errors)
    if errors:
        for err in errors:
            print(f"FAIL: {err}", file=sys.stderr)
        return 1
    print("OK: Motion Foundry repository hygiene checks passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

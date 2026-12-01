#!/usr/bin/env python3
"""Copy the installable skill into dist/video-to-skill.

The git checkout also holds tests, eval fixtures, and CI. Those stay in
the repository and are not part of the directory you copy into
~/.claude/skills or ~/.hermes/skills.
"""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / "dist" / "video-to-skill"

FILES = [
    "SKILL.md",
    "README.md",
    "SECURITY.md",
    "LICENSE",
    "Cargo.toml",
    "Cargo.lock",
    "deny.toml",
    "clippy.toml",
    ".cargo/config.toml",
    "crates/extractor/Cargo.toml",
    "scripts/idm-runner.py",
]

TREES = [
    "references",
    "crates/extractor/src",
]


def main() -> int:
    if DEST.exists():
        shutil.rmtree(DEST)
    DEST.mkdir(parents=True)
    for relative in FILES:
        source = ROOT / relative
        target = DEST / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    for relative in TREES:
        source = ROOT / relative
        target = DEST / relative
        shutil.copytree(
            source,
            target,
            ignore=shutil.ignore_patterns("target", "*.rs.bk"),
        )
    shipped = sorted(
        path.relative_to(DEST).as_posix()
        for path in DEST.rglob("*")
        if path.is_file()
    )
    print(f"wrote {DEST} ({len(shipped)} files)")
    for path in shipped:
        print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main())

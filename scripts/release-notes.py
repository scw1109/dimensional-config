#!/usr/bin/env python3
"""Extract one changelog section, failing rather than shipping empty notes."""
import re
import sys
from pathlib import Path

section = sys.argv[1] if len(sys.argv) > 1 else "Unreleased"
text = Path("CHANGELOG.md").read_text(encoding="utf-8")
match = re.search(
    r"^## " + re.escape(section) + r"\s*\n(.*?)(?=^## |\Z)",
    text,
    flags=re.MULTILINE | re.DOTALL,
)
if not match or not match.group(1).strip():
    sys.exit(f"Missing or empty changelog section: {section}")
print(match.group(1).strip())

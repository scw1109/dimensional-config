#!/usr/bin/env python3
"""Create a Shields endpoint and a provenance page from llvm-cov totals."""

import html
import json
import os
from pathlib import Path
import re
import sys


def percentage(total):
    count = total["count"]
    covered = total["covered"]
    if (type(count) is not int or type(covered) is not int
            or count <= 0 or covered < 0 or covered > count):
        raise ValueError("invalid coverage counts")
    return 100 * covered / count


def generate(summary, directory, sha, repository, run_id):
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("invalid commit SHA")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
        raise ValueError("invalid repository")
    if not re.fullmatch(r"[0-9]+", run_id):
        raise ValueError("invalid run ID")
    data = summary["data"]
    if len(data) != 1:
        raise ValueError("expected one coverage data entry")
    totals = data[0]["totals"]
    lines = percentage(totals["lines"])
    regions = percentage(totals["regions"])
    run = f"https://github.com/{repository}/actions/runs/{run_id}"
    badge = {
        "schemaVersion": 1,
        "label": "Rust lines",
        "message": f"{lines:.2f}%",
        "color": "brightgreen" if lines >= 90 else "green" if lines >= 85 else "red",
    }
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "badge.json").write_text(json.dumps(badge) + "\n", encoding="utf-8")
    (directory / "index.html").write_text(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">"
        "<title>Rust coverage</title></head><body><h1>Rust coverage</h1>"
        f"<p>Lines: {lines:.2f}%; regions: {regions:.2f}%.</p>"
        f"<p>Commit: <code>{html.escape(sha)}</code>; "
        f"<a href=\"{html.escape(run, quote=True)}\">workflow run</a>.</p>"
        "<p>This is the latest successfully published default-branch measurement; "
        "it may not represent the current branch head.</p>"
        "<p><a href=\"html/index.html\">Detailed report</a> · "
        "<a href=\"summary.json\">LLVM summary</a> · "
        "<a href=\"badge.json\">Badge data</a></p></body></html>\n",
        encoding="utf-8",
    )


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: coverage_site.py SUMMARY_JSON OUTPUT_DIR")
    with open(sys.argv[1], encoding="utf-8") as stream:
        summary = json.load(stream)
    generate(summary, Path(sys.argv[2]), os.environ["GITHUB_SHA"],
             os.environ["GITHUB_REPOSITORY"], os.environ["GITHUB_RUN_ID"])


if __name__ == "__main__":
    main()

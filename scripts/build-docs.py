#!/usr/bin/env python3
"""Build a site from tracked files while retaining repository paths."""
import subprocess
import tempfile
from pathlib import Path
import shutil

root = Path(__file__).resolve().parent.parent
with tempfile.TemporaryDirectory() as temp:
    staging = Path(temp)
    docs = staging / "docs"
    docs.mkdir()
    files = subprocess.check_output(
        ["git", "ls-files", "-z"], cwd=root
    ).decode().split("\0")
    for name in filter(None, files):
        if name == "README.md" or any(part.startswith(".") for part in Path(name).parts):
            continue
        source = root / name
        if not source.is_file():
            continue
        target = docs / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)
    readme = (root / "README.md").read_text(encoding="utf-8")
    readme = readme.replace(
        "](.github/", "](https://github.com/scw1109/dimensional-config/tree/master/.github/"
    )
    (docs / "index.md").write_text(readme, encoding="utf-8")
    outline = docs / "docs/README-OUTLINE.md"
    if outline.exists():
        outline.write_text(
            outline.read_text(encoding="utf-8").replace("../README.md", "../index.md"),
            encoding="utf-8",
        )
    config = staging / "mkdocs.yml"
    config.write_text(
        "site_name: Dimensional Config\n"
        f"docs_dir: '{docs}'\n"
        f"site_dir: '{root / 'site'}'\n",
        encoding="utf-8",
    )
    subprocess.run(["mkdocs", "build", "--strict", "--config-file", str(config)], check=True)

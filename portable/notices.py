"""Collect local dependency license texts for the Windows bundle."""
import json
from pathlib import Path
import subprocess
import sys

packages = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", "x86_64-pc-windows-msvc",
]))["packages"]
with Path(sys.argv[1]).open("w", encoding="utf8") as out:
    for pkg in packages:
        if not pkg["source"]:
            continue  # first-party and upstream MIT; see LICENSE
        root = Path(pkg["manifest_path"]).parent
        print(pkg["name"], pkg["version"], pkg["license"], file=out)
        texts = sorted(p for p in root.iterdir() if p.is_file() and
                       p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "UNLICENSE")))
        if not texts:
            raise SystemExit(f"Review license files for {pkg['name']}")
        for path in texts:
            print(path.name, path.read_text(encoding="utf8"), sep="\n", file=out)

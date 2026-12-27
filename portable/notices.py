"""List locked Windows dependencies and preserve local license texts, including git roots."""
import json
from pathlib import Path
import subprocess
import sys

packages = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--format-version", "1",
    "--filter-platform", "x86_64-pc-windows-msvc",
]))["packages"]
seen = {}
with Path(sys.argv[1]).open("w", encoding="utf8") as out:
    for pkg in packages:
        root = Path(pkg["manifest_path"]).parent
        if not pkg["source"] and "vendor" not in root.parts:
            continue
        print(pkg["name"], pkg["version"], pkg["license"], pkg["repository"] or "", file=out)
        dirs = [root]
        if (pkg["source"] or "").startswith("git+"):
            for parent in root.parents:
                if (parent / ".git").exists():
                    dirs.append(parent)
                    break
        texts = {p for d in dirs for p in d.iterdir() if p.is_file() and
                 p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "UNLICENSE"))}
        if pkg["license_file"]:
            texts.add(root / pkg["license_file"])
        if not texts:
            print("REVIEW: no license text in crate; see source:", pkg["source"], file=out)
        for path in sorted(texts):
            if path in seen:
                print(path.name, "see", seen[path], file=out)
            else:
                seen[path] = pkg["name"]
                print(path.name, path.read_text(encoding="utf8", errors="replace"), sep="\n", file=out)

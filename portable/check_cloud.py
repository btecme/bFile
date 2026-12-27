"""Offline review guard, not an installer. Run before packaging."""
import json
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent


def check(manifest):
    (addon,) = [a for a in manifest["addons"] if a["id"] == "hyperdrive"]
    v = addon["version"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", v) or tuple(map(int, v.split("."))) < (1, 76, 0):
        raise ValueError("Require stable rclone >= 1.76.0 for SharePoint")
    targets = {"x64": "amd64", "arm64": "arm64"}
    if set(addon["files"]) != set(targets):
        raise ValueError("Review new Hyperdrive targets")
    for arch, cpu in targets.items():
        item = addon["files"][arch]
        url = f"https://downloads.rclone.org/v{v}/rclone-v{v}-windows-{cpu}.zip"
        if item["url"] != url or not re.fullmatch(r"[0-9a-f]{64}", item["sha256"]):
            raise ValueError(f"Review rclone URL or digest for {arch}")
    return v


if __name__ == "__main__":
    version = check(json.loads((HERE.parent / "addons.json").read_text(encoding="utf-8")))
    print(f"Source manifest only: rclone {version}; no download")

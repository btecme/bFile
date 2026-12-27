"""Offline notice assembly after Cargo fetch. Run from the staged workspace."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tomllib

LICENSES = Path(__file__).resolve().parent / "licenses"


def pinned(item):
    data = (LICENSES / item["file"]).read_bytes()
    if hashlib.sha256(data).hexdigest() != item["sha256"]:
        raise ValueError(f"Changed license text: {item['file']}")
    return data.decode("utf8")


def supplement(key, pkg, record, checksum, out):
    if pkg["license"] != record["license"] or checksum != record["crate_sha256"]:
        raise ValueError(f"Review license or package checksum: {key}")
    base = record["repository"] + "/"
    base += ("-/blob/" if "gitlab." in base else "blob/") + record["revision"] + "/"
    print("Repository:", base + record.get("subdir", ""), file=out)
    if "evidence" in record:
        print(record["evidence"], file=out)
    for line, path in record.get("source_headers", {}).items():
        print(path + ":", line, file=out)
    for item in record["texts"]:
        print(base + item["path"], "SHA256:", item["sha256"], file=out)
        print(pinned(item), file=out)
    if not record["texts"]:
        # Only the explicitly documented exception may produce a preview.
        if key != "seahash 4.1.0" or not record["evidence"].startswith("REVIEW:"):
            raise ValueError("Missing license: " + key)
        item = record["reference"]
        print("MIT template only:", item["url"], pinned(item), sep="\n", file=out)
        print("REVIEW: SeaHash project notice unavailable; hold distribution.", file=sys.stderr)


def local_texts(pkg, root):
    dirs = [root]
    if (pkg["source"] or "").startswith("git+"):
        for parent in root.parents:
            if (parent / ".git").exists():
                dirs.append(parent)
                break
    texts = {p for d in dirs for p in d.iterdir() if p.is_file() and
             p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE"))}
    if pkg["license_file"]:
        texts.add(root / pkg["license_file"])
    return sorted(texts)


def assemble(packages, lock, out):
    records = json.loads((LICENSES / "sources.json").read_text(encoding="utf8"))
    checksums = {(p["name"], p["version"], p.get("source")): p.get("checksum")
                 for p in lock["package"]}
    seen = {}
    print("Windows Cargo metadata, including build and test dependencies.\n", file=out)
    for pkg in packages:
        root = Path(pkg["manifest_path"]).parent
        if not pkg["source"] and "vendor" not in root.parts:
            continue
        name, version = pkg["name"], pkg["version"]
        key = f"{name} {version}"
        print("\n==", key, pkg["license"], pkg["repository"] or "", "==", file=out)
        if pkg["license"] == "MPL-2.0":
            print(f"MPL-2.0 source code: https://static.crates.io/crates/{name}/{key.replace(' ', '-')}.crate", file=out)
        if key in records:
            supplement(key, pkg, records.pop(key), checksums[name, version, pkg["source"]], out)
            continue
        paths = local_texts(pkg, root)
        if not paths:
            raise ValueError("Missing license: " + key)
        for path in paths:
            if path in seen:
                print(path.name, "see", seen[path], file=out)
            else:
                seen[path] = key
                print(path.name, path.read_text(encoding="utf8"), sep="\n", file=out)
    if records:
        raise ValueError("Review obsolete license records: " + ", ".join(records))


if __name__ == "__main__":
    packages = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "x86_64-pc-windows-msvc",
    ]))["packages"]
    with Path(sys.argv[1]).open("w", encoding="utf8", newline="\n") as out:
        assemble(packages, tomllib.loads(Path("Cargo.lock").read_text(encoding="utf8")), out)

"""Reproduce the two source-only GPUI forks from an existing pinned checkout."""
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
REV = "53f1ec86814bedabd8a926401a0db8a3b95e85cd"
REPO = "https://github.com/gelenmedya/rf-gpui"


def value(item):
    if isinstance(item, str):
        return json.dumps(item, ensure_ascii=False)
    if isinstance(item, bool):
        return str(item).lower()
    if isinstance(item, dict):
        return "{ " + ", ".join(value(k) + " = " + value(v) for k, v in item.items()) + " }"
    if isinstance(item, list):
        return "[" + ", ".join(value(v) for v in item) + "]"
    return str(item)


def table(data, path=()):
    lines = []
    if path:
        lines.append("[" + ".".join(value(k) for k in path) + "]")
    for key, item in data.items():
        if not isinstance(item, dict):
            lines.append(value(key) + " = " + value(item))
    for key, item in data.items():
        if isinstance(item, dict):
            lines.extend(("", *table(item, path + (key,))))
    return lines


def prepare(up):
    if subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=up, text=True).strip() != REV:
        raise ValueError("Unexpected GPUI revision")
    def original(name):
        return subprocess.check_output(["git", "show", REV + ":" + name], cwd=up)
    workspace = tomllib.loads(original("Cargo.toml").decode())["workspace"]
    for crate in ("gpui", "gpui_platform_windows"):
        dest = ROOT / "vendor" / crate
        if dest.exists():
            raise ValueError("Refuse to overwrite an existing vendor tree")
        names = subprocess.check_output(["git", "ls-tree", "-r", "--name-only", "-z", REV, "--", "crates/" + crate], cwd=up).decode().split("\0")
        for name in filter(None, names):
            rel = Path(name).relative_to("crates/" + crate)
            p = dest / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(original(name))
        data = tomllib.loads((dest / "Cargo.toml").read_text(encoding="utf8"))
        for key, item in list(data["package"].items()):
            if isinstance(item, dict) and item.get("workspace") is True:
                data["package"][key] = workspace["package"][key]

        def resolve(section):
            for key, item in list(section.items()):
                if not isinstance(item, dict) or item.get("workspace") is not True:
                    continue
                base = copy.deepcopy(workspace["dependencies"][key])
                base = {"version": base} if isinstance(base, str) else base
                if "path" in base:
                    base.pop("path")
                    base.update(git=REPO, rev=REV)
                extra = {k: v for k, v in item.items() if k != "workspace"}
                if "features" in extra:
                    extra["features"] = list(dict.fromkeys(base.get("features", []) + extra["features"]))
                base.update(extra)
                section[key] = base

        sections = [data, *data.get("target", {}).values()]
        for section in sections:
            for key in ("dependencies", "dev-dependencies", "build-dependencies"):
                if key in section:
                    resolve(section[key])
        data["lints"] = workspace["lints"]
        if crate == "gpui":
            data["workspace"] = {}
            data["dependencies"].pop("seahash")
        (dest / "Cargo.toml").write_text("# Modified for bFile: explicit pinned manifest; see VENDORED.md.\n" + "\n".join(table(data)) + "\n", encoding="utf8")
        (dest / "LICENSE-APACHE").write_bytes(original("LICENSE-APACHE"))
        (dest / "VENDORED.md").write_text(
            f"# Vendored {crate}\n\nSource: {REPO}, commit `{REV}`, `crates/{crate}`.\n"
            "Licence: Apache-2.0; unchanged full text in LICENSE-APACHE.\n\n"
            "Workspace inheritance is expanded by portable/prepare_gpui_vendor.py. Sibling crates stay pinned to that revision; no dependency upgrade is intended.\n\n"
            "Source-only test/example fonts in assets/fonts are pinned in portable/gpui-test-assets.json with their original OFL notices. They are not copied into the portable runtime bundle.\n\n"
            + ("bFile changes: std DefaultHasher replaces SeaHash in clipboard change detection. See src/bfile_clipboard_hash.rs.\n"
               if crate == "gpui" else
               "bFile changes: private Windows clipboard text-hash and metadata formats use a bFile/std-v1 namespace, isolating upstream SeaHash metadata. Standard text/image/file formats are unchanged.\n"),
            encoding="utf8")
    fixtures = json.loads((Path(__file__).parent / "gpui-test-assets.json").read_text(encoding="utf8"))
    if fixtures["revision"] != REV:
        raise ValueError("Unexpected font-fixture source revision")
    for name, digest in fixtures["files"].items():
        if not name.startswith("assets/fonts/") or ".." in Path(name).parts:
            raise ValueError("Unexpected fixture path")
        data = original(name)
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError("Font fixture differs from pinned source")
        dest = ROOT / name
        if dest.exists():
            raise ValueError("Refuse to overwrite an existing fixture")
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
    patch = ROOT / "portable/gpui-clipboard.patch"
    subprocess.run(["git", "apply", "--unidiff-zero", "--check", str(patch)], cwd=ROOT, check=True)
    subprocess.run(["git", "apply", "--unidiff-zero", str(patch)], cwd=ROOT, check=True)


if __name__ == "__main__":
    prepare(Path(sys.argv[1]).resolve())

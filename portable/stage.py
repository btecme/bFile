"""Generate a disposable Windows source tree; never edit the checkout in place."""
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HERE = ROOT / "portable"
brand = dict(line.split("=", 1) for line in (HERE / "identity.txt").read_text(encoding="utf8").splitlines())
name, look = brand["NAME"], brand["LOOK"]
for stem in (name, look):
    if not re.fullmatch("[A-Za-z][A-Za-z0-9_-]+", stem):
        raise ValueError(stem)
home = brand["SOURCE"]
raw = home.replace("github.com/", "raw.githubusercontent.com/")
legacy = re.compile(r"rusty[ _-]?files|direct[ -]?look|gelen ?medya", re.I)
tokens = {"BFILE_HOME": home, "BFILE_UPSTREAM": brand["UPSTREAM"], "BFILE_CREDIT": brand["CREDIT"],
          "BFILE_DATA": brand["DATA"], "BFILE_NAME": name, "BFILE_ABOUT": brand["ABOUT"]}


def replace(text):
    # Do not rewrite the upstream credit itself, or internal object names in Rust.
    text = (text.replace("velopack.rustyfiles.portable", brand["ID"])
            .replace("velopack.rustyfiles", brand["ID"])
            .replace(brand["UPSTREAM"], home)
            .replace("https://raw.githubusercontent.com/gelenmedya/rustyfiles", raw)
            .replace("https://api.github.com/repos/gelenmedya/rustyfiles", home.replace("github.com/", "api.github.com/repos/"))
            .replace("https://rustyfiles.com", home).replace("rustyfiles.com", name)
            .replace("https://discord.gg/rustyfiles", home)
            .replace("https://www.buymeacoffee.com/ozerguzel", home))

    def sub(m):
        old = m[0]
        # GPUI action namespaces and serde fields must still match Rust identifiers.
        if text[m.end():].startswith(("::", "_desktop::")) or (old == "directlook" and text[m.end():].startswith("_enabled")):
            return old
        if old.lower().startswith("gelen"):
            return brand["PUBLISHER"]
        new = look if old.lower().startswith("direct") else name
        if old.isupper():
            return new.upper()
        # Lower-case switches, settings selectors and service names stay lower-case.
        if old == "directlook" and not text[m.end():].startswith(".exe"):
            return new.lower()
        return new

    text = legacy.sub(sub, text.replace("bFile", name))
    for key, value in tokens.items():
        text = text.replace(key, value)
    return text


# Rust literal tokens only. Skip comments, escaped character constants and lifetimes.
lexer = re.compile(r"""//[^\n]*|/\*.*?\*/|'(?:\\.|[^'\\\n])'|(?P<lit>(?:br|cr|r)(?P<h>#+)".*?"(?P=h)|(?:br|cr|r)".*?"|(?:b|c)?"(?:\\.|[^"\\])*")""", re.S)


def rust(path, source):
    def edit(m):
        s = m[0]
        if not m["lit"]:
            return s
        # Keep source asset paths and Cargo target names. PE descriptions and
        # on-disk filenames are branded separately from the internal build targets.
        if path.name == "build.rs" and ("cargo:rustc-link-arg-bin" in s or
                s.strip('"') in ("rustyfiles", "directlook", "rustyfiles-launcher", "rustyfiles-open",
                                 "rustyfiles-elevated", "rustyfiles-shellguard")):
            return s
        if s.endswith(('.ico"', '.rc"', '.rs"')) or ('/assets/' in s and s.endswith(('.svg"', '.png"'))):
            return s
        return replace(s)

    return lexer.sub(edit, source)


def fnv(key):
    value = 0x811c9dc5
    for byte in key.encode():
        value = (value ^ byte) * 0x01000193 & 0xffffffff
    return f"{value:08x}"


def stage():
    (ROOT / "target").mkdir(exist_ok=True)
    dest = Path(tempfile.mkdtemp(prefix="bf-", dir=ROOT / "target"))
    files = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")
    changed = {}
    for rel in files:
        if not rel or ("/" in rel and not rel.startswith(("crates/", "vendor/", "tools/", ".cargo/"))):
            continue
        path = dest / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / rel, path)
        if rel.startswith("crates/") and not rel.startswith("crates/rf-nearby/") and path.suffix in (".rs", ".rc"):
            original = path.read_text(encoding="utf8")
            s = rust(path, original) if path.suffix == ".rs" else "".join(
                replace(line) if "VALUE " in line else line for line in original.splitlines(True))
            if s != original:
                path.write_text(s, encoding="utf8", newline="\n")
                changed[rel] = "runtime literals / PE resources"

    app = dest / "crates/rf-app"
    locales = app / "locales"
    source = locales / "_source.json"
    rows = json.loads(source.read_text(encoding="utf8"))
    ids = {}
    for row in rows:
        before = row["id"]
        for key in ("key", "tr", "en"):
            if isinstance(row.get(key), str):
                row[key] = replace(row[key])
        row["id"] = ids[before] = fnv(row["key"])
    if len(set(ids.values())) != len(ids):
        raise ValueError("Branded translation ID collision")
    source.write_text(json.dumps(rows, ensure_ascii=False), encoding="utf8")
    for path in locales.glob("*.json"):
        changed[path.relative_to(dest).as_posix()] = "translated branding / FNV keys"
        if path == source:
            continue
        data = json.loads(path.read_text(encoding="utf8"))
        new = {ids.get(k, k): replace(v) for k, v in data.items()}
        if len(data) != len(new) or any(legacy.search(v) for v in new.values()):
            raise ValueError(path.name)
        path.write_text(json.dumps(new, ensure_ascii=False), encoding="utf8")
    for old, new in {
        "rustyfiles.ico": brand["ICON"], "directlook.ico": brand["LOOK_ICON"],
        "rustyfiles-small.svg": brand["MARK"], "rustyfiles.svg": brand["MARK"],
        "rustyfiles-wordmark.svg": brand["WORDMARK"], "rustyfiles.png": "folder.png",
        "directlook.svg": "look.svg", "directlook-small.svg": "look.svg",
        "splash.webp": "splash.webp", "splash.gif": "splash.gif",
    }.items():
        path = app / "assets" / old
        shutil.copyfile(HERE / new, path)
        changed[path.relative_to(dest).as_posix()] = "placeholder artwork"
    # Fail on missing hooks even if a later upstream change still compiles.
    for rel, checks in {
        "rf-app/src/actions.rs": ["rustyfiles::{action}"],
        "rf-app/src/keymap_editor.rs": ['strip_prefix("rustyfiles::")'],
        "rf-app/src/settings_reset.rs": ['"directlook_enabled"'],
        "rf-app/src/installer.rs": [brand["ID"], "SELF_UPDATES_ENABLED: bool = false"],
        "rf-app/src/settings_view.rs": [brand["CREDIT"], brand["UPSTREAM"], home],
        "rf-app/src/addons.rs": ["ENABLED: bool = false"],
        "rf-win/src/lib.rs": ["BFILE_SHELL_INTEGRATION: bool = false"],
        "rf-win/src/portable.rs": [brand["DATA"]],
        "rf-launcher/src/main.rs": [f'join("{name}.exe")'],
        "rf-launcher/src/directlook.rs": [f'with_file_name("{name}.exe")'],
        "rf-app/rustyfiles.rc": [name, brand["PUBLISHER"]],
    }.items():
        s = (dest / "crates" / rel).read_text(encoding="utf8")
        if not all(check in s for check in checks):
            raise ValueError(f"Review portable identity or gates: {rel}")
    (dest / "branding.json").write_text(json.dumps(changed, indent=2), encoding="utf8")
    return dest


if __name__ == "__main__":
    print(stage())

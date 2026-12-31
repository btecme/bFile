"""Generate a disposable Windows source tree; never edit the checkout in place."""
import json
import re
import shutil
import subprocess
import tempfile
import sys

sys.dont_write_bytecode = True  # keep repeated clean-tree builds clean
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

about_keys = "ABOUT BUILT_LINE BUILT WEB_LABEL WEB PRINCIPLES_LABEL PRINCIPLES PROJECT_LABEL ISSUES_LABEL ISSUES".split()
tokens.update({"BFILE_" + key: brand[key] for key in about_keys})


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
    for key in sorted(tokens, key=len, reverse=True):
        text = text.replace(key, tokens[key])
    return text


# Rust literal tokens only. Skip comments, escaped character constants and lifetimes.
lexer = re.compile(r"""//[^\n]*|/\*.*?\*/|'(?:\\.|[^'\\\n])'|(?P<lit>(?:br|cr|r)(?P<h>#+)".*?"(?P=h)|(?:br|cr|r)".*?"|(?:b|c)?"(?:\\.|[^"\\])*")""", re.S)


# bFile: a backslash in a cooked Rust literal owns the entire escape.
# In particular, the r in \rustyfiles is a carriage return, not a path segment.
escape = re.compile(r"""\\(?:[nrt0\\'"]|x[0-9a-fA-F]{2}|u\{[0-9a-fA-F][0-9a-fA-F_]*\}|\r?\n[ \t\r\n]*)""")


def escapes(body, prefix):
    result = []
    pos = 0
    while (start := body.find("\\", pos)) != -1:
        match = escape.match(body, start)
        if not match:
            raise ValueError(f"invalid Rust escape near {body[start:start+14]!r}")
        code = match[0]
        if code.startswith("\\u"):
            digits = code[3:-1].replace("_", "")
            if prefix == "b" or len(digits) > 6 or not valid_scalar(int(digits, 16), prefix):
                raise ValueError(f"invalid Rust Unicode escape {code}")
        elif code.startswith("\\x"):
            value = int(code[2:], 16)
            if (value > 127 and not prefix) or (not value and prefix == "c"):
                raise ValueError(f"invalid Rust hex escape {code}")
        elif prefix == "c" and code == "\\0":
            raise ValueError("NUL escape in C string")
        result.append((start, code))
        pos = match.end()
    return result


def valid_scalar(value, prefix):
    return value <= 0x10ffff and not 0xd800 <= value <= 0xdfff and (value != 0 or prefix != "c")


def rename_literal(s):
    prefix, _, rest = s.partition('"')
    if "r" in prefix:  # raw literals have no escape sequences
        result = replace(s)
    else:
        body = rest[:-1]
        original = escapes(body, prefix)
        pieces = []
        pos = 0
        for start, code in original:
            pieces.extend((replace(body[pos:start]), code))
            pos = start + len(code)
        pieces.append(replace(body[pos:]))
        new_body = "".join(pieces)
        if [e for _, e in escapes(new_body, prefix)] != [e for _, e in original]:
            raise ValueError("renaming changed a Rust escape")
        if original and new_body != replace(body):
            raise ValueError("product name overlaps a Rust escape; use a raw string or double the backslash")
        result = prefix + '"' + new_body + '"'
    if not lexer.fullmatch(result):
        raise ValueError("renaming broke Rust string delimiters")
    return result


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
        if not legacy.search(s) and not any(k in s for k in ("bFile", "BFILE_", "buymeacoffee.com")):
            return s
        try:
            return rename_literal(s)
        except ValueError as exc:
            line = source.count("\n", 0, m.start()) + 1
            raise ValueError(f"{path}:{line}: {exc}: {s[:90]!r}") from exc

    return lexer.sub(edit, source)


def source_file(rel):
    return bool(rel) and ("/" not in rel or rel.startswith(("crates/", "vendor/", "tools/", ".cargo/", "assets/fonts/")))


def stage():
    (ROOT / "target").mkdir(exist_ok=True)
    dest = Path(tempfile.mkdtemp(prefix="bf-", dir=ROOT / "target"))
    files = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT).decode().split("\0")
    changed = {}
    for rel in files:
        if not source_file(rel):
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
    # No edits to upstream language catalogs. Only English is included in release builds.
    from check_english import verify
    verify(dest, lexer, legacy, brand)
    for old, new in {
        "rustyfiles.ico": brand["ICON"], "directlook.ico": brand["LOOK_ICON"],
        "rustyfiles-small.svg": brand["SMALL_MARK"], "rustyfiles.svg": brand["MARK"],
        "rustyfiles-wordmark.svg": brand["WORDMARK"], "rustyfiles.png": brand["PNG"],
        "directlook.svg": brand["LOOK_MARK"], "directlook-small.svg": brand["LOOK_SMALL"],
        "splash.webp": "splash.webp", "splash.gif": "splash.gif",
    }.items():
        path = app / "assets" / old
        shutil.copyfile(HERE / new, path)
        changed[path.relative_to(dest).as_posix()] = "b-tec artwork"
    # Fail on missing hooks even if a later upstream change still compiles.
    for rel, checks in {
        "rf-app/src/actions.rs": ["rustyfiles::{action}"],
        "rf-app/src/keymap_editor.rs": ['strip_prefix("rustyfiles::")'],
        "rf-app/src/settings_reset.rs": ['"directlook_enabled"'],
        "rf-app/src/installer.rs": [brand["ID"], "SELF_UPDATES_ENABLED: bool = false"],
        "rf-app/src/branding.rs": [f'const {key}: &str = "{brand[field]}";'
                                    for key, field in (("NAME", "NAME"), ("BUILT", "BUILT"), ("SITE", "WEB"))],
        "rf-app/src/settings_view.rs": [brand["CREDIT"], brand["UPSTREAM"], home, *(brand[k] for k in about_keys)],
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

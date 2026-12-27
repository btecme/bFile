"""Check the actual staged English table, paired translations and static UI keys."""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import i18n_source as parser

CALL = re.compile(r"\b(?:t!|T!|tr|tx|t_tip|i18n::t|cmd!)\s*\(\s*$")
PAIR = re.compile(r'\(\s*"([^"]+)",\s*"([^"]+)"\s*\)')
TURKISH = re.compile("[ıİğĞşŞ]")


def verify(root, lexer, legacy, brand):
    parser.SRC = root / "crates/rf-app/src"
    table = dict(parser.table())
    more = (root / "crates/rf-i18n/src/english_only.rs").read_text(encoding="utf8")
    extra = dict(PAIR.findall(more))
    errors = []
    for key, value in [*table.items(), *extra.items(), *parser.inline_pairs()]:
        if not value.strip() or legacy.search(value) or TURKISH.search(value):
            errors.append(f"invalid English: {key!r} -> {value!r}")
    table.update(extra)
    inputs = 0
    for path in sorted((root / "crates").glob("*/src/**/*.rs")):
        if path.relative_to(root / "crates").parts[0] in ("rf-mac", "rf-linux") or path.name == "i18n_en.rs":
            continue
        text = path.read_text(encoding="utf8")
        for token in lexer.finditer(text):
            if not token["lit"]:
                continue
            literal = token[0]
            before = text[max(0, token.start()-90):token.start()]
            # Only internal schema, protocol, action and asset names may keep legacy tokens.
            if legacy.search(literal):
                internal = (path.name in ("actions.rs", "keymap_editor.rs", "themes.rs", "lib.rs", "host.rs")
                            and re.search(r"rustyfiles(?:_desktop)?::", literal)
                            or path.name in ("bench.rs", "settings_reset.rs") and "directlook_enabled" in literal
                            or path.name == "brand.rs" and before.endswith("include_str!(")
                            or path.name == "quick_jump.rs" and "picker.rs" in literal
                            or path.name == "settings_view.rs" and literal[1:-1] in (brand["CREDIT"], brand["UPSTREAM"])
                            or "rf-nearby" in path.parts and literal.lstrip("b").strip('"') in
                            ("_rustyfiles._udp.local.", "rustyfiles-nearby/1", "rustyfiles nearby pairing", "rustyfiles"))
                if not internal:
                    errors.append(f"{path.name}: legacy name: {literal[:100]}")
            line = text[text.rfind(chr(10), 0, token.start())+1:token.start()].lstrip()
            if re.search(r"\.(?:child|label|tooltip|title|placeholder|text|message)\(\s*$", before) and TURKISH.search(literal):
                if "hyperdrive" not in path.parts and path.name != "hyperdrive.rs":
                    errors.append(f"{path.name}: untranslated direct UI text: {literal[:90]}")
            nav = path.name == "settings_nav.rs" and line.startswith(("s(Sub::", "(Cat::"))
            if (CALL.search(before) or nav) and literal.startswith('"'):
                key = parser.string_at(text, token.start())[0]
                if before.rstrip().endswith("tx(") and re.match(r'\s*,\s*"', text[token.end():]):
                    continue
                inputs += 1
                if key not in table and key.split("  (")[0] not in table:
                    errors.append(f"{path.name}:{text.count(chr(10),0,token.start())+1}: missing {key!r}")
    settings = (parser.SRC / "settings_view.rs").read_text(encoding="utf8")
    # bFile: new UI strings are English literals, not translation table entries.
    nc = parser.SRC / "workspace" / "commander"
    ui = "\n".join(p.read_text(encoding="utf8") for p in
                   (nc.with_suffix(".rs"), nc / "model.rs", nc / "view.rs"))
    for token in lexer.finditer(ui):
        if token["lit"] and (TURKISH.search(token[0]) or legacy.search(token[0])
                             or "norton" in token[0].lower()):
            errors.append("Commander identity or language: " + token[0][:80])
    for label in ("Commander mode", "1 Help", "3 View", "4 Edit", "5 Copy", "6 RenMov",
                  "7 MkDir", "8 Delete", "10 Quit", "Name", "Size", "Date", "Time"):
        if '"' + label + '"' not in ui:
            errors.append("Missing Commander label: " + label)
    for label in ("BUILT", "BUILT_LINE", "WEB_LABEL", "PRINCIPLES_LABEL", "ISSUES_LABEL", "PROJECT_LABEL", "ABOUT"):
        if brand[label] not in settings or TURKISH.search(brand[label]) or legacy.search(brand[label]):
            errors.append("Invalid About text: " + label)
    if "Lang::all()" in settings or "s.language =" in settings:
        errors.append("language switch restored")
    if not inputs or not table:
        raise ValueError("English audit found no inputs")
    if errors:
        raise ValueError("\n".join(errors[:30]) + f"\n{len(errors)} English errors")
    print(f"English: {len(table)} keys, {inputs} translation calls checked", file=sys.stderr)

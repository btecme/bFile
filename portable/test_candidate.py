"""Candidate provenance and non-destructive source/asset gates."""
from pathlib import Path
import hashlib
import importlib.util
import json
import re
import tomllib
import unittest
import xml.etree.ElementTree as ET
import window_icons

ROOT = Path(__file__).resolve().parents[1]


class Candidate(unittest.TestCase):
    def test_lock_excludes_seahash(self):
        lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf8"))
        self.assertNotIn("seahash", {p["name"].lower() for p in lock["package"]})

    def test_two_gpui_patches_are_local(self):
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf8"))
        self.assertIn("vendor/gpui_platform_windows", manifest["workspace"]["members"])
        self.assertNotIn("vendor/gpui_platform_windows", manifest["workspace"]["exclude"])
        for name in ("gpui", "gpui_platform_windows"):
            expected = {"path": "vendor/" + name}
            self.assertEqual(manifest["patch"]["crates-io"][name], expected)
            self.assertEqual(manifest["patch"]["https://github.com/gelenmedya/rf-gpui"][name], expected)

    def test_original_icons_have_no_external_content(self):
        for name, expected in window_icons.icons().items():
            path = ROOT / "crates/rf-ui/assets/icons" / name
            self.assertEqual(path.read_text(encoding="utf8"), expected)
            svg = ET.fromstring(expected)
            self.assertEqual(svg.attrib["viewBox"], "0 0 24 24")
            for el in svg.iter():
                self.assertIn(el.tag.rsplit("}", 1)[-1], ("svg", "path", "rect"))
                self.assertFalse(any("href" in k or k.startswith("on") for k in el.attrib))

    def test_notice_pins_and_no_incomplete_exception(self):
        spec = importlib.util.spec_from_file_location("notices", ROOT / "portable/notices.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        records = json.loads((ROOT / "portable/licenses/sources.json").read_text(encoding="utf8"))
        self.assertFalse(any("seahash" in k.lower() for k in records))
        for record in records.values():
            self.assertTrue(record["texts"])
            for item in record["texts"]:
                module.pinned(item)
        with self.assertRaisesRegex(ValueError, "Missing license"):
            module.supplement("missing 1", {"license": "MIT"},
                              {"license": "MIT", "crate_sha256": "abc", "repository": "https://example.invalid",
                               "revision": "abc", "texts": []}, "abc", __import__("io").StringIO())

    def test_private_formats_and_unchanged_text_normalization(self):
        source = (ROOT / "vendor/gpui_platform_windows/src/clipboard.rs").read_text(encoding="utf8")
        self.assertIn('w!("bFile internal text hash std-v1")', source)
        self.assertIn('w!("bFile internal metadata std-v1")', source)
        self.assertNotIn('w!("GPUI internal text hash")', source)
        self.assertIn('to_ne_bytes()', source)
        self.assertIn('from_ne_bytes(hash_bytes)', source)
        self.assertIn("item.text.replace('\\0', \" \").replace(\"\\r\\n\", \"\\n\")", source)
        self.assertIn('let metadata = read_clipboard_metadata(&text);', source)
        self.assertIn('ClipboardString { text, metadata }', source)

    def test_hash_uses_std_and_preserves_action_macro_scope(self):
        source = (ROOT / "vendor/gpui/src/bfile_clipboard_hash.rs").read_text(encoding="utf8")
        self.assertIn("DefaultHasher::new()", source)
        self.assertNotIn("RandomState", source)
        self.assertIn("text.hash(&mut hasher)", source)
        root = (ROOT / "vendor/gpui/src/gpui.rs").read_text(encoding="utf8")
        self.assertIn("#[macro_use]\nmod action;", root)

    def test_pinned_gpui_test_font_fixtures(self):
        manifest = json.loads((ROOT / "portable/gpui-test-assets.json").read_text(encoding="utf8"))
        self.assertEqual(manifest["revision"], "53f1ec86814bedabd8a926401a0db8a3b95e85cd")
        for rel, digest in manifest["files"].items():
            self.assertTrue(rel.startswith("assets/fonts/"))
            self.assertEqual(hashlib.sha256((ROOT / rel).read_bytes()).hexdigest(), digest, rel)
        for rel in ("assets/fonts/lilex/OFL.txt", "assets/fonts/ibm-plex-sans/license.txt"):
            self.assertIn("SIL OPEN FONT LICENSE", (ROOT / rel).read_text(encoding="utf8"))

    def test_vendored_literal_include_paths_exist(self):
        for crate in ("gpui", "gpui_platform_windows"):
            for path in (ROOT / "vendor" / crate).rglob("*.rs"):
                for match in re.finditer(r'include_(?:bytes|str)!\s*\(\s*"([^"\n]+)"', path.read_text(encoding="utf8")):
                    target = (path.parent / match.group(1)).resolve()
                    self.assertTrue(target.is_file(), str(path.relative_to(ROOT)) + ": " + match.group(1))

    def test_readme_uses_package_provenance(self):
        readme = (ROOT / "README.md").read_text(encoding="utf8")
        self.assertIn("build.json", readme)
        self.assertNotIn("52108457667", readme)
        self.assertIn("not a public release", readme)


if __name__ == "__main__":
    unittest.main()

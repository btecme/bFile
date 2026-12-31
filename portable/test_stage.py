"""Offline staging regression tests; no Cargo build required."""
from pathlib import Path
import unittest
from unittest.mock import patch

import stage


class RustLiterals(unittest.TestCase):
    def rename(self, value):
        return stage.rust(Path("test.rs"), value)

    def test_source_font_fixtures_are_staged_narrowly(self):
        self.assertTrue(stage.source_file("assets/fonts/lilex/Lilex-Regular.ttf"))
        self.assertTrue(stage.source_file("assets/fonts/ibm-plex-sans/license.txt"))
        self.assertFalse(stage.source_file("assets/unrelated/private.txt"))
        self.assertFalse(stage.source_file("notes/private.txt"))

    def test_event_paths(self):
        for prefix in ("r", "br", "cr", "r##"):
            suffix = "#" * prefix.count("#")
            literal = prefix + r'"Local\rustyfiles-test-event-{}-{}"' + suffix
            self.assertEqual(self.rename(literal), literal.replace("rustyfiles", stage.name))
        self.assertEqual(self.rename(r'"Local\\rustyfiles"'), r'"Local\\' + stage.name + '"')

    def test_original_bug_reports_source_line(self):
        with self.assertRaisesRegex(ValueError, "test.rs:2: .*overlaps"):
            self.rename("\n" + r'"Local\rustyfiles-test-event-{}-{}"')

    def test_preserve_escapes(self):
        for s in (r'"a\r\n\t\0\x41\u{1_f600}\"Rusty Files\""', r'b"\xffRusty Files"',
                  r'c"\x80Rusty Files"', '"a\\\n   Rusty Files"'):
            self.assertEqual(self.rename(s), s.replace("Rusty Files", stage.name))

    def test_bad_source(self):
        for code in (r"\b", r"\xF", r"\xFF", r"\u{D800}", r"\u{110000}"):
            with self.subTest(code=code), self.assertRaises(ValueError):
                self.rename('"rustyfiles' + code + '"')

    def test_bad_rename_even_when_new_escape_is_valid(self):
        for bad in (r"Local\bFile", r"Local\nFile"):
            with patch.dict(stage.tokens, BFILE_NAME=bad), self.assertRaises(ValueError):
                self.rename('"BFILE_NAME"')


if __name__ == "__main__":
    unittest.main()

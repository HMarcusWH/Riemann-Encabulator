"""Negative controls for the authored documentation verifier."""
import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch

import check_docs as d

RUST = "use riemann_encabulator::Error;\nfn main() -> Result<(), Error> { assert!(true); println!(\"ok\"); Ok(()) }"
F = d.FENCE


def sample(ident="sample", output="ok"):
    return f"### Sample\n\n<!-- recipe: {ident} -->\n{F}rust\n{RUST}\n{F}\n\nExpected output:\n\n{F}text\n{output}\n{F}\n"


class DocsControls(unittest.TestCase):
    def test_recipe_format_and_output(self):
        r = d.parse_recipes(sample(), "sample.md")["sample"]
        self.assertEqual(d.record(r, "ok\n")["id"], "sample")
        with self.assertRaises(ValueError):
            d.record(r, "wrong\n")
        for text in (sample() + sample(), sample().replace(F + "text", F + "toml"),
                     sample().replace("Expected output:", "Output:"),
                     sample().replace("assert!(true); ", "")):
            with self.subTest(text=text), self.assertRaises(ValueError):
                d.parse_recipes(text, "sample.md")

    def test_package_list(self):
        expected = {"Cargo.toml", "README.md", "src/lib.rs"}
        valid = sorted(expected | {"Cargo.toml.orig", ".cargo_vcs_info.json"})
        d.check_package_list(valid, expected)
        for actual in (valid + ["verification/internal.py"], valid + [valid[0]], [x for x in valid if x != "README.md"],
                       [x for x in valid if x != "Cargo.toml.orig"]):
            with self.assertRaises(ValueError):
                d.check_package_list(actual, expected)

    def test_local_link_and_anchor(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "page.md").write_text("# Heading\n\n[ok](other.md#some-heading)\n", encoding="utf-8")
            (root / "other.md").write_text("# Some heading\n", encoding="utf-8")
            paths = {"page.md", "other.md"}
            self.assertEqual(d.check_links(root, paths, {"page.md"}), 1)
            for href in ("other.md#missing", "absent.md", "../outside.md"):
                (root / "page.md").write_text(f"[bad]({href})\n", encoding="utf-8")
                with self.assertRaises(ValueError):
                    d.check_links(root, paths, {"page.md"})

    def test_live_index_negative_controls(self):
        # Exercise the actual candidate documents with one mutated input at
        # a time. Never modify the tracked checkout.
        original = d.read
        for path, old, new in (
            ("docs/API.md", "| " + d.TICK + "function" + d.TICK + " |", "| " + d.TICK + "missing" + d.TICK + " |"),
            ("docs/MATHEMATICAL_FOUNDATIONS.md", "(primary)", "(consumer)"),
            ("docs/MATHEMATICAL_FOUNDATIONS.md", d.RH_PIN + "/papers/2026-11-29", "0" * 40 + "/papers/2026-11-29"),
        ):
            def mutated(root, name):
                text = original(root, name)
                return text.replace(old, new, 1) if name == path else text
            with patch.object(d, "read", side_effect=mutated), self.assertRaises(ValueError):
                d.verify_indexes(d.ROOT)

    def test_real_recipe_inventory(self):
        found = d.recipes(d.ROOT)
        self.assertEqual(len(found), 18)
        d.check_cookbook(d.ROOT, found)
        original = d.read
        def missing(root, path):
            return original(root, path).replace("<!-- recipe: first-calculation -->", "<!-- removed -->") if path == "README.md" else original(root, path)
        with patch.object(d, "read", side_effect=missing), self.assertRaises(ValueError):
            d.recipes(d.ROOT)


if __name__ == "__main__":
    unittest.main(verbosity=2)

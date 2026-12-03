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

    def test_recipe_main_signatures(self):
        # Hosted adapters can propagate allocation errors without pretending
        # that a host failure is a mathematical Error. The exception is exact.
        core = "fn main() -> Result<(), Error>"
        hosted = "fn main() -> Result<(), Box<dyn std::error::Error>>"
        hosted_ids = ("rational-matrix", "interpolate-and-check")
        self.assertEqual(d.HOSTED_RECIPE_IDS, frozenset(hosted_ids))
        for ident in hosted_ids:
            valid = sample(ident).replace(core, hosted)
            with self.subTest(ident=ident):
                recipe = d.parse_recipes(valid, "sample.md")[ident]
                self.assertEqual(d.record(recipe, "ok\n")["id"], ident)
                with self.assertRaises(ValueError):
                    d.record(recipe, "wrong\n")
            for bad in (sample(ident),
                        valid.replace(hosted, "fn main() -> Result<(), Box<dyn core::fmt::Debug>>"),
                        valid.replace(hosted, "// " + hosted),
                        valid.replace("assert!(true); ", "")):
                with self.subTest(ident=ident, bad=bad), self.assertRaisesRegex(
                        ValueError, "recipe is not a checked standalone program: " + ident):
                    d.parse_recipes(bad, "sample.md")

        for bad in (sample().replace(core, hosted),
                    sample().replace(core, "// " + core),
                    sample("first-calculation").replace(core, hosted)):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                d.parse_recipes(bad, "sample.md")

    def test_package_list(self):
        expected = {"Cargo.toml", "README.md", "src/lib.rs"}
        valid = sorted(expected | {"Cargo.toml.orig", ".cargo_vcs_info.json"})
        self.assertEqual(d.check_package_list(valid, expected), valid)
        without_vcs = [p for p in valid if p != ".cargo_vcs_info.json"]
        self.assertEqual(d.check_package_list(without_vcs, expected), without_vcs)
        for actual in (valid + ["verification/internal.py"], valid + [valid[0]], [x for x in valid if x != "README.md"],
                       [x for x in valid if x != "Cargo.toml.orig"]):
            with self.assertRaises(ValueError):
                d.check_package_list(actual, expected)

    def test_windows_package_list(self):
        # Exercise the entire current package, not just a one-path example.
        expected = d.package_paths(d.ROOT, d.inventory(d.ROOT))
        canonical = sorted(expected | {"Cargo.toml.orig", ".cargo_vcs_info.json"})
        native = [p.replace("/", "\\") for p in canonical]
        self.assertEqual(d.check_package_list(native, expected, windows_listing=True), canonical)
        self.assertEqual(d.check_package_list(canonical, expected, windows_listing=True), canonical)
        with self.assertRaisesRegex(ValueError, "duplicate Cargo package path"):
            d.check_package_list(native + ["src/lib.rs"], expected, windows_listing=True)
        # Native listing spellings are not accepted as canonical archive/evidence paths.
        with self.assertRaises(ValueError):
            d.check_package_list(native, expected)
        with self.assertRaisesRegex(ValueError, "missing=.*src/lib.rs.*unexpected=.*src/Lib.rs"):
            d.check_package_list([p.replace("src\\lib.rs", "src\\Lib.rs") for p in native],
                                 expected, windows_listing=True)

    def test_unsafe_package_paths(self):
        expected = {"src/lib.rs"}
        for path in ("", ".", "..", "/src/lib.rs", "\\src\\lib.rs", "\\\\server\\share\\lib.rs",
                     "C:src\\lib.rs", "C:\\src\\lib.rs", "src\\lib.rs:stream",
                     "\\\\?\\C:\\src\\lib.rs", "../src/lib.rs", "src/../lib.rs",
                     "src\\..\\lib.rs", "src/./lib.rs", "src\\.\\lib.rs",
                     "src//lib.rs", "src\\\\lib.rs", "src/lib.rs/", "src/lib.rs.",
                     "src/lib.rs ", "src/lib.rs\n", "src/lib.rs\0"):
            for windows in (False, True):
                with self.subTest(path=path, windows=windows), self.assertRaisesRegex(
                        ValueError, "invalid package path|unsafe or noncanonical package path"):
                    d.check_package_list(["Cargo.toml.orig", path], expected, windows_listing=windows)

    def test_archive_member_paths(self):
        crate = "riemann-encabulator-1.0.0-rc.1"
        self.assertEqual(d.archive_member_path(crate, crate, directory=True), "")
        self.assertEqual(d.archive_member_path(crate + "/src/", crate, directory=True), "src")
        self.assertEqual(d.archive_member_path(crate + "/src/lib.rs", crate), "src/lib.rs")
        for path in (crate, crate + "/src\\lib.rs", crate + "/src//lib.rs", crate + "/src/./lib.rs",
                     crate + "/src/../lib.rs", crate + "/src/lib.rs:stream",
                     crate + "/src/lib.rs/", "/" + crate + "/src/lib.rs",
                     "other/src/lib.rs", crate + "-other/src/lib.rs", "C:/" + crate + "/src/lib.rs"):
            with self.subTest(path=path), self.assertRaises(ValueError):
                d.archive_member_path(path, crate)
        with self.assertRaises(ValueError):
            d.archive_member_path(crate + "/src//", crate, directory=True)

    def test_review_navigation(self):
        tracked = d.inventory(d.ROOT)
        self.assertGreater(d.check_review_navigation(d.ROOT, tracked), 0)
        original = d.read
        for path, heading in (("docs/COMPLETE_QUALIFICATION.md", "## Consumer package and docs"),
                              ("docs/INDEPENDENT_REVIEW.md", "## Cold-start usability review")):
            def joined(root, name):
                text = original(root, name)
                return text.replace("\n\n" + heading, " " + heading, 1) if name == path else text
            with self.subTest(path=path), patch.object(d, "read", side_effect=joined), self.assertRaises(ValueError):
                d.check_review_navigation(d.ROOT, tracked)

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

    def test_onboarding_controls(self):
        d.check_onboarding(d.ROOT)
        original = d.read
        for path, old, new in (
            ("README.md", "checkout --detach " + d.ONBOARDING_PIN,
             "checkout --detach " + "0" * 40),
            ("docs/GETTING_STARTED.md", 'rev = "' + d.ONBOARDING_PIN + '"',
             'rev = "' + "0" * 40 + '"'),
            ("README.md", 'version = "=1.0.0-rc.1"', 'version = "=1.0.0"'),
            ("docs/GETTING_STARTED.md", 'version = "=1.0.0-rc.1"', 'version = "=1.0.0"'),
            ("README.md", "rustup toolchain install 1.85.1 --profile minimal\n", ""),
            ("README.md", "cargo +1.85.1 generate-lockfile --offline\n", ""),
            ("docs/GETTING_STARTED.md", "cargo +1.85.1 fetch --locked\n", ""),
            ("docs/GETTING_STARTED.md", "cargo +1.85.1 generate-lockfile\n",
             "cargo +1.85.1 generate-lockfile --offline\n"),
            ("README.md", "First acquisition of the repository/toolchain requires network access",
             "No network is needed"),
            ("docs/GETTING_STARTED.md", "The initial lockfile generation and fetch require network access",
             "The initial acquisition is offline"),
            ("Cargo.toml", 'publish = ["crates-io"]', 'publish = ["other"]'),
            ("Cargo.toml", 'publish = ["crates-io"]', ""),
            ("README.md", 'riemann-encabulator = "=1.0.0-rc.1"', 'riemann-encabulator = "1.0.0"'),
            ("README.md", "independent review is pending", "independent review is complete"),
            ("docs/GETTING_STARTED.md", "https://crates.io/crates/riemann-encabulator/1.0.0-rc.1",
             "https://crates.io/crates/riemann-encabulator/1.0.0"),
            ("README.md", "## Release status and evidence",
             "cargo +1.85.1 install riemann-encabulator\n\n## Release status and evidence"),
            ("docs/README.md", "actions/runs/" + d.ONBOARDING_RUN, "actions/runs/0"),
            ("README.md", "/blob/" + d.ONBOARDING_PIN + "/docs/INDEPENDENT_REVIEW.md",
             "/blob/main/docs/INDEPENDENT_REVIEW.md"),
        ):
            def mutated(root, name):
                text = original(root, name)
                if name == path:
                    self.assertIn(old, text)
                    return text.replace(old, new, 1)
                return text
            with self.subTest(path=path, old=old), patch.object(d, "read", side_effect=mutated), self.assertRaises(ValueError):
                d.check_onboarding(d.ROOT)

    def test_real_recipe_inventory(self):
        found = d.recipes(d.ROOT)
        self.assertEqual(len(found), 18)
        self.assertEqual({ident for ident, recipe in found.items()
                          if "fn main() -> Result<(), Box<dyn std::error::Error>>" in recipe["source"]},
                         {"rational-matrix", "interpolate-and-check"})
        d.check_cookbook(d.ROOT, found)
        original = d.read
        def missing(root, path):
            return original(root, path).replace("<!-- recipe: first-calculation -->", "<!-- removed -->") if path == "README.md" else original(root, path)
        with patch.object(d, "read", side_effect=missing), self.assertRaises(ValueError):
            d.recipes(d.ROOT)


if __name__ == "__main__":
    unittest.main(verbosity=2)

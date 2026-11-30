"""Adversarial controls for the pinned Rustdoc JSON adapter."""
import copy
import unittest

import check_compiler_api as api
import qualification_support as q


class CompilerControls(unittest.TestCase):
    def setUp(self):
        def row(name, kind, value):
            return {"name": name, "visibility": "public", "inner": {kind: value}}
        self.doc = {"root": 0, "format_version": 42, "includes_private": False,
                    "paths": {}, "index": {
                        "0": row("riemann_encabulator", "module", {"is_stripped": False, "items": [1]}),
                        "1": row("f", "function", {"header": {"is_unsafe": False, "is_async": False,
                                                              "is_const": False, "abi": "Rust"},
                            "sig": {"inputs": [["x", {"primitive": "i64"}]],
                                    "output": {"primitive": "i64"}, "is_c_variadic": False},
                            "has_body": True, "generics": {"where_predicates": [], "params": []}})}}
        self.inventory = {"items": [{"kind": "function", "symbol": "riemann_encabulator::f"}]}
        self.spec = {"rustdoc_format_version": 42, "nightly": "nightly-2025-03-20",
                     "compiler_commit": "1aeb99d248e1b0069110cb03c6f1dcc7b36fd7f3",
                     "compiler_release": "1.87.0-nightly", "compiler_commit_date": "2025-03-19",
                     "compiler_hosts": ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"],
                     "functions": {"riemann_encabulator::f":
                     {"inputs": ["i64"], "output": "i64", "is_const": False}},
                     "fields": {}, "constants": {}, "variants": {}}
        self.identity = {k: self.spec[k] for k in ("nightly", "compiler_commit", "compiler_release", "compiler_commit_date")}
        for binary, key in (("rustc", "toolchain"), ("rustdoc", "rustdoc_toolchain")):
            self.identity[key] = (f"{binary} 1.87.0-nightly (1aeb99d24 2025-03-19)\n"
                                  f"binary: {binary}\ncommit-hash: {self.spec['compiler_commit']}\n"
                                  "commit-date: 2025-03-19\nhost: x86_64-unknown-linux-gnu\nrelease: 1.87.0-nightly\n")

    def test_exact(self):
        self.assertEqual(len(api.audit(self.doc, self.inventory, self.spec)["entries"]), 1)

    def test_reject_schema_visibility_and_signatures(self):
        for mutate in (
            lambda d: d.update(format_version=41),
            lambda d: d.update(format_version=43),
            lambda d: d.update(format_version="42"),
            lambda d: d.update(includes_private=True),
            lambda d: d["index"]["0"]["inner"]["module"].update(items=[]),
            lambda d: d["index"]["1"].update(visibility="crate"),
            lambda d: d["index"]["1"]["inner"]["function"]["sig"].update(output={"primitive": "i128"}),
            lambda d: d["index"]["1"]["inner"]["function"]["header"].update(is_const=True),
            lambda d: d["index"]["1"]["inner"]["function"]["header"].update(is_unsafe=True),
        ):
            with self.subTest(mutation=mutate):
                d = copy.deepcopy(self.doc)
                mutate(d)
                with self.assertRaises(ValueError):
                    api.audit(d, self.inventory, self.spec)

    def test_extra_or_duplicate_public_function(self):
        d = copy.deepcopy(self.doc)
        d["index"]["2"] = copy.deepcopy(d["index"]["1"])
        d["index"]["2"]["name"] = "unreviewed"
        d["index"]["0"]["inner"]["module"]["items"].append(2)
        with self.assertRaises(ValueError):
            api.audit(d, self.inventory, self.spec)
        d["index"]["2"]["name"] = "f"
        with self.assertRaisesRegex(ValueError, "duplicate exported item"):
            api.audit(d, self.inventory, self.spec)

    def test_return_type_notation_rejected(self):
        d = copy.deepcopy(self.doc)
        d["paths"]["2"] = {"path": ["core", "option", "Option"]}
        d["index"]["1"]["inner"]["function"]["sig"]["output"] = {
            "resolved_path": {"id": 2, "path": "Option", "args": "return_type_notation"}}
        with self.assertRaisesRegex(ValueError, "unsupported generic arguments"):
            api.audit(d, self.inventory, self.spec)

    def test_exact_inspection_toolchains(self):
        for binary, key in (("rustc", "toolchain"), ("rustdoc", "rustdoc_toolchain")):
            good = self.identity[key]
            self.assertEqual(api.validate_toolchain(good, binary, self.spec), "x86_64-unknown-linux-gnu")
            for bad in (good.replace(self.spec["compiler_commit"], "0" * 40),
                        good.replace("release: 1.87.0-nightly", "release: 1.88.0-nightly"),
                        good + "commit-hash: " + self.spec["compiler_commit"] + "\n",
                        good.replace("host: x86_64-unknown-linux-gnu", "host: x86_64-pc-windows-msvc"),
                        good.replace("binary: " + binary, "binary: unknown")):
                with self.subTest(binary=binary, bad=bad), self.assertRaises(ValueError):
                    api.validate_toolchain(bad, binary, self.spec)

    def test_raw_evidence_roundtrip_and_rejection(self):
        record = api.build_evidence(q.canonical(self.doc), self.inventory, self.spec, self.identity)
        self.assertEqual(api.verify_raw_evidence(record, self.inventory, self.spec)["entries"], record["entries"])
        for change in ({"compiler_commit": "0" * 40}, {"format_version": 41},
                       {"rustdoc_sha256": "0" * 64}, {"rustdoc_json": "{}"},
                       {"entries": []}, {"signature_metadata": {}}, {"includes_private": True},
                       {"rustdoc_toolchain": self.identity["rustdoc_toolchain"].replace(
                           "host: x86_64-unknown-linux-gnu", "host: aarch64-unknown-linux-gnu")}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                api.verify_raw_evidence({**record, **change}, self.inventory, self.spec)
        bad = dict(record)
        bad.pop("rustdoc_json")
        with self.assertRaisesRegex(ValueError, "missing raw Rustdoc"):
            api.verify_raw_evidence(bad, self.inventory, self.spec)
        # Recomputed digest alone cannot turn a changed compiler output into a
        # valid matching public interface.
        bad_doc = copy.deepcopy(self.doc)
        bad_doc["index"]["1"]["inner"]["function"]["sig"]["output"] = {"primitive": "i128"}
        raw = q.canonical(bad_doc)
        with self.assertRaises(ValueError):
            api.verify_raw_evidence({**record, "rustdoc_json": raw.decode(), "rustdoc_sha256": q.sha256(raw)},
                                    self.inventory, self.spec)


if __name__ == "__main__":
    unittest.main(verbosity=2)

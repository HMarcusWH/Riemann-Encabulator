"""Adversarial controls for the pinned Rustdoc JSON adapter."""
import copy
import unittest

import check_compiler_api as api


class CompilerControls(unittest.TestCase):
    def setUp(self):
        def row(name, kind, value):
            return {"name": name, "visibility": "public", "inner": {kind: value}}
        self.doc = {"root": 0, "format_version": 41, "includes_private": False,
                    "paths": {}, "index": {
                        "0": row("riemann_encabulator", "module", {"is_stripped": False, "items": [1]}),
                        "1": row("f", "function", {"header": {"is_unsafe": False, "is_async": False,
                                                              "is_const": False, "abi": "Rust"},
                            "sig": {"inputs": [["x", {"primitive": "i64"}]],
                                    "output": {"primitive": "i64"}, "is_c_variadic": False},
                            "has_body": True, "generics": {"where_predicates": [], "params": []}})}}
        self.inventory = {"items": [{"kind": "function", "symbol": "riemann_encabulator::f"}]}
        self.spec = {"rustdoc_format_version": 41, "functions": {"riemann_encabulator::f":
                     {"inputs": ["i64"], "output": "i64", "is_const": False}},
                     "fields": {}, "constants": {}, "variants": {}}

    def test_exact(self):
        self.assertEqual(len(api.audit(self.doc, self.inventory, self.spec)["entries"]), 1)

    def test_reject_schema_visibility_and_signatures(self):
        for mutate in (
            lambda d: d.update(format_version=42),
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

    def test_extra_public_function(self):
        d = copy.deepcopy(self.doc)
        d["index"]["2"] = copy.deepcopy(d["index"]["1"])
        d["index"]["2"]["name"] = "unreviewed"
        d["index"]["0"]["inner"]["module"]["items"].append(2)
        with self.assertRaises(ValueError):
            api.audit(d, self.inventory, self.spec)


if __name__ == "__main__":
    unittest.main(verbosity=2)

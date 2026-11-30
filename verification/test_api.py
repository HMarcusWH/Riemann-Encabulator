"""Source-census and stale/missing mapping controls on isolated fixtures."""
import copy
import unittest

from check_api import blob_sha, scan, validate


class ApiInventoryTests(unittest.TestCase):
    def setUp(self):
        self.sources = {
            "src/lib.rs": b"pub mod sample;\n",
            "src/sample.rs": b"#[derive(Clone, Copy)]\npub enum Sample {\n    Leaf(i64),\n    Fork {\n        left: usize,\n        right: usize,\n    },\n}\nimpl Sample {\n    pub const ZERO: Self = Self::Leaf(0);\n    pub fn value(self) -> i64 { 0 }\n}\n",
        }
        modules = [{"id": "mod:LIB", "path": "src/lib.rs", "state": "implemented"},
                   {"id": "mod:SAMPLE", "path": "src/sample.rs", "state": "implemented"}]
        contracts = [{"id": "ctr:SAMPLE", "module_id": "mod:SAMPLE", "state": "implemented",
                      "rust_symbol": "riemann_encabulator::sample::Sample", "aliases": []}]
        self.registry = {"modules": modules, "contracts": contracts}
        files = {m["path"]: {"blob_sha1": blob_sha(self.sources[m["path"]]), "module_id": m["id"]} for m in modules}
        items = []
        for path, raw in self.sources.items():
            for k in sorted(scan(path, raw)):
                kind, symbol = k.split("|", 1)
                items.append({"path": path, "kind": kind, "symbol": symbol, "module_id": "mod:SAMPLE",
                              "contract_id": None if kind == "module" else "ctr:SAMPLE"})
        self.inventory = {"schema_version": 1, "review_basis": "1"*40,
                          "authority": "isolated fixture only", "files": files, "items": items}

    def test_census(self):
        self.assertEqual(validate(self.inventory, self.registry, self.sources), (10, 1))
        found = scan("src/sample.rs", self.sources["src/sample.rs"])
        self.assertIn("field|riemann_encabulator::sample::Sample::Fork::left", found)
        self.assertIn("trait|riemann_encabulator::sample::Sample [Clone]", found)
        self.assertIn("constant|riemann_encabulator::sample::Sample::ZERO", found)

    def test_invalid(self):
        for kind in ("stale", "missing", "duplicate", "unmapped", "unowned", "unsupported"):
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                inv = copy.deepcopy(self.inventory)
                src = dict(self.sources)
                if kind == "stale":
                    src["src/sample.rs"] += b"\n"
                elif kind == "missing":
                    inv["items"].pop()
                elif kind == "duplicate":
                    inv["items"].append(inv["items"][-1])
                elif kind == "unmapped":
                    inv["items"][-1]["contract_id"] = "ctr:MISSING"
                elif kind == "unowned":
                    inv["items"][-1]["module_id"] = "mod:LIB"
                else:
                    src["src/sample.rs"] += b"pub type Missing = i64;\n"
                    inv["files"]["src/sample.rs"]["blob_sha1"] = blob_sha(src["src/sample.rs"])
                validate(inv, self.registry, src)


if __name__ == "__main__":
    unittest.main()

"""Exercise the pinned adapter on real compiler output before the full CI join.

The temporary crate tests compiler representation, not the mathematics of the
production library. No extra manifest or dependency is added to the checkout.
"""
import copy
from pathlib import Path
import sys
import tempfile

import check_compiler_api as api
import qualification_support as q
import review_bundle as bundle

FIXTURE = r"""
#![no_std]
mod error {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Error { Overflow }
    impl core::fmt::Display for Error {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str("fixture overflow")
        }
    }
    impl core::error::Error for Error {}
}
pub use error::Error;
pub mod rational {
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
    pub struct Rational { numerator: i64, denominator: i64 }
    impl Rational {
        pub const ZERO: Self = Self { numerator: 0, denominator: 1 };
        pub const fn from_integer(n: i64) -> Self {
            Self { numerator: n, denominator: 1 }
        }
        pub fn checked_add(self, rhs: Self) -> Result<Self, crate::Error> {
            self.numerator.checked_add(rhs.numerator)
                .map(Self::from_integer).ok_or(crate::Error::Overflow)
        }
        fn private_method(self) -> i64 { self.denominator }
    }
    pub(crate) fn not_exported() {}
}
pub mod matrix {
    #[derive(Clone, Copy, Debug)]
    pub struct Matrix<'a> { entries: &'a [i64] }
    impl<'a> Matrix<'a> {
        pub const fn new(entries: &'a [i64]) -> Self { Self { entries } }
        pub fn row(self, index: usize) -> Option<&'a [i64]> {
            self.entries.get(index..)
        }
    }
}
pub mod gram {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Gram2 { pub aa: i128, ab: i128 }
}
pub mod tree {
    use crate::{rational::Rational, Error};
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Node {
        Leaf(Rational),
        Fork { cost: Rational, left: usize, right: usize },
        Empty,
    }
    pub fn value(nodes: &[Node], scratch: &mut [Rational]) -> Result<Rational, Error> {
        if nodes.len() == scratch.len() { Ok(Rational::ZERO) }
        else { Err(Error::Overflow) }
    }
}
"""


def expected_fixture(spec):
    """Independently authored public inventory of the temporary source above."""
    prefix = api.PREFIX + "::"
    rows = []
    def add(kind, path):
        rows.append({"kind": kind, "symbol": prefix + path})
    for module in ("rational", "matrix", "gram", "tree"):
        add("module", module)
    add("reexport", "Error")
    common = ("Clone", "Copy", "Debug", "Eq", "PartialEq")
    for kind, path, traits in (
        ("enum", "Error", (*common, "core::fmt::Display", "core::error::Error")),
        ("struct", "rational::Rational", (*common, "Hash", "Ord", "PartialOrd")),
        ("struct", "matrix::Matrix", ("Clone", "Copy", "Debug")),
        ("struct", "gram::Gram2", common),
        ("enum", "tree::Node", common),
    ):
        add(kind, path)
        for trait in traits:
            add("trait", path + " [" + trait + "]")
    for path in ("Error::Overflow", "tree::Node::Leaf", "tree::Node::Fork", "tree::Node::Empty"):
        add("variant", path)
    fields = {"gram::Gram2::aa": "i128", "tree::Node::Fork::cost": "Rational",
              "tree::Node::Fork::left": "usize", "tree::Node::Fork::right": "usize"}
    for path in fields:
        add("field", path)
    constants = {"rational::Rational::ZERO": "Rational"}
    for path in constants:
        add("constant", path)
    functions = {}
    for kind, path, inputs, output, is_const in (
        ("method", "rational::Rational::from_integer", ["i64"], "Rational", True),
        ("method", "rational::Rational::checked_add", ["Rational", "Rational"], "Result<Rational,Error>", False),
        ("method", "matrix::Matrix::new", ["&[i64]"], "Matrix", True),
        ("method", "matrix::Matrix::row", ["Matrix", "usize"], "Option<&[i64]>", False),
        ("function", "tree::value", ["&[Node]", "&mut[Rational]"], "Result<Rational,Error>", False),
    ):
        add(kind, path)
        functions[prefix + path] = {"inputs": inputs, "output": output, "is_const": is_const}
    variants = {"Error::Overflow": "unit", "tree::Node::Leaf": ["Rational"],
                "tree::Node::Fork": "named", "tree::Node::Empty": "unit"}
    scoped = {**spec, "functions": functions,
              "fields": {prefix + k: v for k, v in fields.items()},
              "constants": {prefix + k: v for k, v in constants.items()},
              "variants": {prefix + k: v for k, v in variants.items()}}
    return {"items": rows}, scoped


def one(rows, label):
    q.require(len(rows) == 1, "unexpected fixture representation: " + label)
    return rows[0]


def named(doc, name, kind):
    return one([row for row in doc["index"].values()
                if row["name"] == name and kind in row["inner"]], name + "/" + kind)


def reject(doc, inventory, spec, label, mutate):
    changed = copy.deepcopy(doc)
    mutate(changed)
    try:
        api.audit(changed, inventory, spec)
    except ValueError:
        print("COMPILER_PREFLIGHT_REJECT_OK:", label)
        return
    raise ValueError("compiler preflight admitted mutated output: " + label)


def fixture_controls(doc, inventory, spec):
    def reexport(d):
        return one([r["inner"]["use"] for r in d["index"].values()
                    if "use" in r["inner"] and r["inner"]["use"]["name"] == "Error"], "Error reexport")
    def function(d):
        return named(d, "value", "function")["inner"]["function"]
    def change_tuple(d):
        variant = named(d, "Leaf", "variant")["inner"]["variant"]["kind"]["tuple"]
        field = d["index"][str(variant[0])]
        field["inner"]["struct_field"] = {"primitive": "i64"}
    def hide_authored_trait(d):
        node = named(d, "Node", "enum")
        impls = [d["index"][str(i)]["inner"]["impl"] for i in node["inner"]["enum"]["impls"]]
        clone = one([i for i in impls if i["trait"] is not None and
                     d["paths"][str(i["trait"]["id"])]["path"] == ["core", "clone", "Clone"]
                     and not i["is_synthetic"] and i["blanket_impl"] is None], "authored Clone")
        clone["is_synthetic"] = True
    def unclassify_generated_trait(d):
        node = named(d, "Node", "enum")
        impls = [d["index"][str(i)]["inner"]["impl"] for i in node["inner"]["enum"]["impls"]]
        candidates = [i for i in impls if i["trait"] is not None and
                      (i["is_synthetic"] or i["blanket_impl"] is not None) and
                      "::".join(d["paths"][str(i["trait"]["id"])]["path"]) not in
                      set(api.TRAITS) | {"core::marker::StructuralPartialEq"}]
        q.require(bool(candidates), "fixture lacks generated trait control")
        candidates[0]["is_synthetic"] = False
        candidates[0]["blanket_impl"] = None
    for label, mutate in (
        ("schema-41", lambda d: d.update(format_version=41)),
        ("schema-43", lambda d: d.update(format_version=43)),
        ("private-inventory", lambda d: d.update(includes_private=True)),
        ("reexport-target", lambda d: reexport(d).update(id=named(d, "Rational", "struct")["id"])),
        ("wrong-argument", lambda d: function(d)["sig"]["inputs"][0].__setitem__(1, {"primitive": "i64"})),
        ("wrong-return", lambda d: function(d)["sig"].update(output={"primitive": "i64"})),
        ("return-type-notation", lambda d: function(d)["sig"]["output"]["resolved_path"].update(args="return_type_notation")),
        ("public-field", lambda d: named(d, "aa", "struct_field")["inner"].update(struct_field={"primitive": "i64"})),
        ("named-variant-field", lambda d: named(d, "cost", "struct_field")["inner"].update(struct_field={"primitive": "i64"})),
        ("tuple-variant-field", change_tuple),
        ("authored-trait-hidden", hide_authored_trait),
        ("generated-trait-unclassified", unclassify_generated_trait),
    ):
        reject(doc, inventory, spec, label, mutate)


def preserve_diagnostic(raw, label):
    q.require(0 < len(raw) <= api.MAX_RUSTDOC_BYTES, "invalid diagnostic Rustdoc size")
    # These are ignored build outputs, uploaded only on a failed preflight.
    mode = "optimized" if sys.flags.optimize else "normal"
    path = q.ROOT / "target/compiler-diagnostics" / f"{label}-{mode}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    q.require(not path.is_symlink() and path.resolve().is_relative_to(q.ROOT / "target"), "unsafe diagnostic path")
    path.write_bytes(raw)


def main():
    spec = bundle.parse((q.ROOT / "verification/compiler_api_contract.json").read_bytes())
    inventory = bundle.parse((q.ROOT / "verification/api_inventory.json").read_bytes())
    env = api.inspection_env()
    identity = api.inspection_identity(spec, env)
    print("INSPECTION_TOOLCHAIN_OK:", identity["compiler_release"], identity["compiler_commit"])
    with tempfile.TemporaryDirectory(prefix="encabulator-compiler-preflight-") as directory:
        root = Path(directory).resolve()
        q.require(not root.is_relative_to(q.ROOT), "preflight directory inside checkout")
        fixture = root / "fixture.rs"
        fixture.write_text(FIXTURE, encoding="utf-8")
        q.command(["rustdoc", "+" + spec["nightly"], "--edition=2021", "--crate-name", api.PREFIX,
                   "--crate-type", "lib", "-Z", "unstable-options", "--output-format", "json",
                   "--out-dir", str(root), str(fixture)], cwd=root, env=env)
        raw = (root / (api.PREFIX + ".json")).read_bytes()
        preserve_diagnostic(raw, "fixture")
        # Materialize both real outputs before interpreting the fixture.
        # Keep the actual library output available even if a fixture check fails.
        env["CARGO_TARGET_DIR"] = str(root / "target")
        q.command(["cargo", "+" + spec["nightly"], "rustdoc", "--offline", "--locked", "--lib",
                   "--", "-Z", "unstable-options", "--output-format", "json"], env=env)
        actual = (root / "target/doc/riemann_encabulator.json").read_bytes()
        preserve_diagnostic(actual, "library")
        expected, fixture_spec = expected_fixture(spec)
        record = api.build_evidence(raw, expected, fixture_spec, identity)
        api.verify_raw_evidence(record, expected, fixture_spec)
        q.require(bool(record["compiler_generated_traits"]), "fixture lacks generated trait evidence")
        fixture_controls(bundle.parse(raw), expected, fixture_spec)
        print(f"COMPILER_FIXTURE_OK: {len(record['entries'])} authored entries; 12 real-output rejection controls")
        # Also test the actual library before the downstream archive/consumer
        # qualification barrier. A real failure here is not a successful audit.
        result = api.build_evidence(actual, inventory, spec, identity)
        api.verify_raw_evidence(result, inventory, spec)
        q.require(len(result["entries"]) == 161 and len(result["function_shapes"]) == 73
                  and sum(row["kind"] == "trait" for row in result["entries"]) == 47,
                  "preflight candidate API coverage")
        print("COMPILER_PREFLIGHT_OK: actual library; schema 42; 161 entries; 73 callables; 47 traits")


if __name__ == "__main__":
    main()

"""Rustdoc JSON cross-check of the frozen, source-authored API.

Schema 41 is deliberately pinned. The compiler-generated auto/blanket traits
are reported separately; the checked signature types are nominal type shapes,
with the original lifetime metadata retained for review. The external
consumer separately compiles typed function and trait probes.
"""
import argparse
import json
from pathlib import Path
import re
import sys

import qualification_support as q
import review_bundle as bundle

PREFIX = "riemann_encabulator"
TRAITS = {
    "core::clone::Clone": "Clone", "core::marker::Copy": "Copy",
    "core::fmt::Debug": "Debug", "core::cmp::Eq": "Eq",
    "core::cmp::PartialEq": "PartialEq", "core::hash::Hash": "Hash",
    "core::cmp::Ord": "Ord", "core::cmp::PartialOrd": "PartialOrd",
    "core::fmt::Display": "core::fmt::Display", "core::error::Error": "core::error::Error",
}
LOCAL_TYPES = {"Rational", "Interval", "Matrix", "RationalMatrix", "Gram2",
               "RationalGram2", "Verdict", "Node", "Error"}


def require(ok, message):
    q.require(ok, message)


def singleton(obj):
    require(isinstance(obj, dict) and len(obj) == 1, "unsupported rustdoc tagged value")
    return next(iter(obj.items()))


def audit(doc, inventory, spec):
    require(type(spec["rustdoc_format_version"]) is int and spec["rustdoc_format_version"] == 41,
            "unsupported authored schema")
    require(doc["format_version"] == spec["rustdoc_format_version"] and doc["includes_private"] is False,
            "unsupported rustdoc schema or private inventory")
    index, paths = doc["index"], doc["paths"]
    found, actual_functions, actual_fields, actual_constants, actual_variants = {}, {}, {}, {}, {}
    compiler_generated = []
    signatures = {}

    def item(ident):
        require(str(ident) in index, "missing rustdoc item")
        return index[str(ident)]

    def inner(ident):
        return singleton(item(ident)["inner"])

    def path_name(path):
        summary = paths.get(str(path["id"]))
        require(summary is not None, "unresolved compiler type or trait path")
        return "::".join(summary["path"])

    def shape(ty, owner=None):
        kind, data = singleton(ty)
        if kind == "primitive":
            return data
        if kind == "generic":
            require(data == "Self" and owner is not None, "unreviewed generic type")
            return owner.rsplit("::", 1)[-1]
        if kind == "tuple":
            return "(" + ",".join(shape(x, owner) for x in data) + ")"
        if kind == "slice":
            return "[" + shape(data, owner) + "]"
        if kind == "borrowed_ref":
            return "&" + ("mut" if data["is_mutable"] else "") + shape(data["type"], owner)
        if kind == "resolved_path":
            full = path_name(data)
            name = full.rsplit("::", 1)[-1]
            require((name in LOCAL_TYPES and full.startswith(PREFIX + "::"))
                    or full in {"core::result::Result", "core::option::Option"}, "unreviewed type path: " + full)
            args = []
            if data["args"] is not None:
                arg_kind, arg_data = singleton(data["args"])
                require(arg_kind == "angle_bracketed" and not arg_data["constraints"], "unsupported generic arguments")
                for arg in arg_data["args"]:
                    k, v = singleton(arg)
                    if k == "lifetime":
                        continue
                    require(k == "type", "unsupported generic argument")
                    args.append(shape(v, owner))
            return name + ("<" + ",".join(args) + ">" if args else "")
        raise ValueError("unreviewed signature type: " + kind)

    def add(kind, symbol, ident):
        key = (kind, symbol)
        require(key not in found, "duplicate exported item: " + symbol)
        found[key] = str(ident)

    def public(ident, implicit=False):
        visibility = item(ident)["visibility"]
        return visibility == "public" or (implicit and visibility == "default")

    def function(ident, symbol, kind, owner=None):
        k, f = inner(ident)
        require(k == "function" and public(ident), "not a public function: " + symbol)
        header, sig = f["header"], f["sig"]
        require(header["is_unsafe"] is False and header["is_async"] is False
                and header["abi"] == "Rust" and sig["is_c_variadic"] is False
                and f["has_body"] is True, "unexpected function header: " + symbol)
        require(not f["generics"]["where_predicates"] and
                all("lifetime" in p["kind"] for p in f["generics"]["params"]), "unexpected function generics")
        actual_functions[symbol] = {"inputs": [shape(t, owner) for _, t in sig["inputs"]],
                                    "output": shape(sig["output"], owner) if sig["output"] is not None else "()",
                                    "is_const": header["is_const"]}
        signatures[symbol] = {"sig": sig, "header": header, "generics": f["generics"]}
        add(kind, symbol, ident)

    def field(ident, owner, implicit=False):
        k, data = inner(ident)
        require(k == "struct_field" and public(ident, implicit), "nonpublic field")
        symbol = owner + "::" + item(ident)["name"]
        actual_fields[symbol] = shape(data, owner)
        add("field", symbol, ident)

    def type_item(ident, symbol):
        kind, data = inner(ident)
        require(kind in {"struct", "enum"} and public(ident), "unexpected type export")
        add(kind, symbol, ident)
        if kind == "struct":
            k, v = singleton(data["kind"])
            require(k == "plain", "unreviewed struct shape")
            for f in v["fields"]:
                field(f, symbol)
        else:
            require(not data["has_stripped_variants"], "stripped public enum variants")
            for vid in data["variants"]:
                k, variant = inner(vid)
                require(k == "variant" and public(vid, True), "nonpublic variant")
                name = symbol + "::" + item(vid)["name"]
                add("variant", name, vid)
                v = variant["kind"]
                if v == "plain":
                    actual_variants[name] = "unit"
                else:
                    vk, vd = singleton(v)
                    if vk == "tuple":
                        require(all(x is not None for x in vd), "stripped tuple field")
                        payload = []
                        for x in vd:
                            fk, ty = inner(x)
                            require(fk == "struct_field", "wrong tuple field kind")
                            payload.append(shape(ty, symbol))
                        actual_variants[name] = payload
                    elif vk == "struct":
                        require(not vd["has_stripped_fields"], "stripped variant field")
                        actual_variants[name] = "named"
                        for f in vd["fields"]:
                            field(f, name, True)
                    else:
                        raise ValueError("unreviewed enum variant kind")
        for iid in data["impls"]:
            k, impl = inner(iid)
            require(k == "impl", "unresolved impl")
            trait = impl["trait"]
            if trait is None:
                for aid in impl["items"]:
                    if not public(aid):
                        continue
                    ak, av = inner(aid)
                    name = symbol + "::" + item(aid)["name"]
                    if ak == "function":
                        function(aid, name, "method", symbol)
                    elif ak == "assoc_const":
                        actual_constants[name] = shape(av["type"], symbol)
                        add("constant", name, aid)
                    else:
                        raise ValueError("unexpected inherent item: " + name)
            else:
                full = path_name(trait)
                if impl["is_synthetic"] or impl["blanket_impl"] is not None or full == "core::marker::StructuralPartialEq":
                    compiler_generated.append({"type": symbol, "trait": full,
                                               "synthetic": impl["is_synthetic"],
                                               "blanket": impl["blanket_impl"] is not None,
                                               "negative": impl["is_negative"]})
                    continue
                require(not impl["is_negative"] and full in TRAITS, "unexpected explicit trait: " + full)
                add("trait", symbol + " [" + TRAITS[full] + "]", iid)

    def module(ident, symbol):
        k, data = inner(ident)
        require(k == "module" and not data["is_stripped"], "unreviewed module")
        for cid in data["items"]:
            kind, value = inner(cid)
            if kind == "module" and value["is_stripped"]:
                continue
            if not public(cid):
                continue
            if kind == "use":
                require(not value["is_glob"] and value["id"] is not None, "unresolved reexport")
                name = symbol + "::" + value["name"]
                add("reexport", name, cid)
                type_item(value["id"], name)
                continue
            name = symbol + "::" + item(cid)["name"]
            if kind == "module":
                add(kind, name, cid)
                module(cid, name)
            elif kind in {"struct", "enum"}:
                # Rustdoc may inline a re-export of an item in a stripped
                # module. Preserve both the type and the public alias entry.
                if name == PREFIX + "::Error" and item(cid)["span"] is not None and item(cid)["span"]["filename"].replace("\\", "/").endswith("src/error.rs"):
                    add("reexport", name, cid)
                type_item(cid, name)
            elif kind == "function":
                function(cid, name, "function")
            else:
                raise ValueError("unexpected public item kind: " + kind)

    require(item(doc["root"])["name"] == PREFIX, "wrong crate root")
    module(doc["root"], PREFIX)
    expected = {(x["kind"], x["symbol"]) for x in inventory["items"]}
    require(len(expected) == len(inventory["items"]), "duplicate source inventory entry")
    require(set(found) == expected, "compiler API mismatch; missing=" + repr(sorted(expected - set(found))) +
            "; extra=" + repr(sorted(set(found) - expected)))
    require(actual_functions == spec["functions"], "compiler function signature mismatch: " +
            repr(sorted(k for k in set(actual_functions) | set(spec["functions"])
                        if actual_functions.get(k) != spec["functions"].get(k))))
    require(actual_fields == spec["fields"] and actual_constants == spec["constants"]
            and actual_variants == spec["variants"], "compiler field/constant/variant type mismatch")
    return {"entries": [{"kind": k, "symbol": s} for k, s in sorted(found)],
            "function_shapes": actual_functions, "signature_metadata": signatures,
            "field_types": actual_fields, "constant_types": actual_constants,
            "variant_shapes": actual_variants, "compiler_generated_traits": sorted(compiler_generated,
                key=lambda row: (row["type"], row["trait"], row["synthetic"], row["blanket"], row["negative"])),
            "format_version": doc["format_version"],
            "scope": "Nominal signature shapes and actual exports; lifetime metadata retained, external typed probes complement this inspection."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rustdoc", type=Path, required=True)
    args = parser.parse_args()
    co, reg, _, ctx = q.context()
    inventory = bundle.parse((q.ROOT / "verification/api_inventory.json").read_bytes())
    spec = bundle.parse((q.ROOT / "verification/compiler_api_contract.json").read_bytes())
    raw = args.rustdoc.read_bytes()
    result = audit(bundle.parse(raw), inventory, spec)
    require(len(result["entries"]) == 161 and len(result["function_shapes"]) == 73,
            "candidate API scope changed")
    rustc = q.command(["rustc", "+" + spec["nightly"], "-vV"], env=q.local_env()).stdout
    require("-nightly" in rustc, "wrong inspection compiler")
    result.update(rustdoc_sha256=q.sha256(raw), toolchain=rustc, nightly=spec["nightly"])
    print("COMPILER_API_OK: 161 authored entries; 73 function/method type shapes; compiler traits classified")
    q.save(co, ctx, "compiler-api", result)


if __name__ == "__main__":
    main()

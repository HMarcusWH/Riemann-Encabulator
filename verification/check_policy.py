"""Small host-only source/package policy. Requires Python 3.12+ and Cargo.

This is an inventory and execution guard, not a compiler proof of allocation,
API completeness, mathematics or release qualification.
"""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def command(*args, cwd=ROOT, env=None):
    p = subprocess.run(args, cwd=cwd, env=env, check=False, capture_output=True, text=True, encoding="utf-8")
    if p.returncode:
        raise ValueError(f"{args[0]} {args[1]} failed: {p.stderr}")
    return p.stdout


def inventory():
    paths = command("git", "ls-files", "-z").split("\0")
    return {p for p in paths if p}


def empty_dependencies(obj, location="Cargo.toml"):
    if isinstance(obj, dict):
        for k, v in obj.items():
            if k.endswith("dependencies"):
                require(isinstance(v, dict) and not v, f"external dependency declaration: {location}.{k}")
            empty_dependencies(v, location + "." + k)
    elif isinstance(obj, list):
        for v in obj:
            empty_dependencies(v, location)


def source_policy():
    files = inventory()
    require({p for p in files if p.endswith("Cargo.toml")} == {"Cargo.toml"}, "not a single manifest")
    require(not any(Path(p).name == "build.rs" for p in files), "unexpected build.rs")
    m = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    empty_dependencies(m)
    require("workspace" not in m and "patch" not in m and "replace" not in m, "unexpected Cargo workspace/override")
    pkg = m["package"]
    require(pkg["name"] == "riemann-encabulator" and pkg["version"] == "1.0.0-rc.1", "unexpected package identity")
    require(pkg["publish"] is False and pkg["license"] == "Apache-2.0", "publication/license policy changed")
    require(pkg.get("rust-version") == "1.85", "MSRV changed")
    require(pkg.get("build", False) is False and m.get("lib", {}).get("proc-macro", False) is False, "build script or proc macro")
    require(not m.get("features", {}), "unexpected feature configuration; review explicitly")
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    require(lock.get("package") == [{"name": pkg["name"], "version": pkg["version"]}], "lockfile contains other package/source/dependency")
    metadata = json.loads(command("cargo", "metadata", "--offline", "--locked", "--all-features", "--format-version", "1"))
    packages = metadata["packages"]
    require(len(packages) == 1 and not packages[0]["dependencies"] and packages[0]["source"] is None, "external resolved package")
    require(len(metadata["workspace_members"]) == 1 and len(metadata["resolve"]["nodes"]) == 1 and not metadata["resolve"]["nodes"][0]["deps"], "resolved dependency graph not empty")
    require(all(not ({"custom-build", "proc-macro"} & set(t["kind"])) for t in packages[0]["targets"]), "unexpected Cargo target")
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    require("#![no_std]" in lib and "#![forbid(unsafe_code)]" in lib, "core crate attributes missing")
    # A conservative review aid, not a parser or allocation proof. Bare-metal compilation
    # and the authored resource review are separate mandatory checks.
    for path in sorted(p for p in files if p.startswith("src/") and p.endswith(".rs")):
        content = (ROOT / path).read_text(encoding="utf-8")
        require(not re.search(r"\b(?:extern\s+crate\s+(?:std|alloc)|(?:std|alloc)::|global_allocator)\b", content), "core host/allocator reference: " + path)
    print("POLICY_OK: one package; no external declarations/resolved dependencies; no build/proc-macro targets; publication disabled")


def links():
    files = inventory()
    count = 0
    for p in sorted(f for f in files if f.endswith(".md") and f != "docs/BUILD_PLAN.md"):
        # The preserved design document has prospective file paths and its own pinned bibliography.
        text = (ROOT / p).read_text(encoding="utf-8")
        text = re.sub(r"```[\s\S]*?```", "", text)
        for raw in re.findall(r"\[[^\]\n]+\]\(([^)\n]+)\)", text):
            u = urlsplit(raw.strip())
            if u.scheme or u.netloc or not u.path:
                continue
            destination = (ROOT / p).parent / unquote(u.path)
            require(destination.resolve().is_relative_to(ROOT), f"link escapes repository: {p} -> {raw}")
            rel = destination.resolve().relative_to(ROOT).as_posix()
            require(rel in files or any(f.startswith(rel + "/") for f in files), f"missing local link: {p} -> {raw}")
            count += 1
    print(f"LINKS_OK: {count} local inline links; preserved design-plan prospective paths excluded")


def package():
    source_policy()
    files = inventory()
    listed = set(command("cargo", "package", "--list", "--offline", "--locked").splitlines())
    required = {p for p in files if p.startswith(("src/", "examples/"))} | {
        "Cargo.toml", "Cargo.lock", "LICENSE", "NOTICE", "README.md",
        "tests/fixtures/benchmark.tsv", "verification/api_inventory.json",
        "docs/API.md", "docs/PERFORMANCE.md", "docs/RELEASE_QUALIFICATION.md",
        "docs/RELEASE_CHECKLIST.md", "docs/DEFERRED_OPERATIONS.md",
        "docs/INDEPENDENT_REVIEW.md", "verification/release_scope.json",
        "verification/reconcile_evidence.py", "verification/test_evidence.py",
        "verification/review_bundle.py", "docs/ADVERSARIAL_AUDIT.md",
        "verification/qualification_support.py", "verification/fetch_review_bundle.py",
        "verification/check_compiler_api.py", "verification/compiler_api_contract.json",
        "verification/compiler_preflight.py",
        "verification/test_compiler_api.py", "verification/test_qualification_support.py",
        "verification/test_provider_diagnostics.py",
        "verification/run_consumer.py", "verification/consumer/api_probe.rs",
        "verification/reproduce.py", "verification/final_qualification.py",
        "docs/COMPLETE_QUALIFICATION.md",
    }
    require(required <= listed, "package list omitted required source/notice")
    require(not any(p.startswith("target/") or p.startswith(".git/") for p in listed), "generated/internal package path")
    # Check a separate staging tree made from the reviewed listed, tracked bytes.
    # cargo package --list is not publication or a claim about the final registry archive.
    with tempfile.TemporaryDirectory(prefix="encabulator-package-") as d:
        dst = Path(d)
        for p in sorted(listed & files):
            source = ROOT / p
            require(source.is_file() and not source.is_symlink() and source.resolve().is_relative_to(ROOT), "unsafe package input: " + p)
            target = dst / p
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)
        env = dict(os.environ, CARGO_TARGET_DIR=str(dst / "target"))
        command("cargo", "check", "--lib", "--offline", "--locked", cwd=dst, env=env)
    print(f"PACKAGE_STAGE_OK: {len(listed)} listed paths; clean staged library check; no publication")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["source", "links", "package"])
    args = parser.parse_args()
    try:
        {"source": source_policy, "links": links, "package": package}[args.command]()
    except (ValueError, OSError, KeyError) as exc:
        print(f"POLICY_ERROR: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

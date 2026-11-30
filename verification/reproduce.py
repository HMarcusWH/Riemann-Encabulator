"""Fresh hosted runner, independent target directory; deterministic technical replay."""
import os
from pathlib import Path
import sys
import tempfile

import check_graph as g
import qualification_support as q
import reconcile_evidence as replay


def main():
    co, reg, plan, ctx = q.context()
    cases, controls, targets = plan
    env = q.local_env()
    q.require(os.environ["RUNNER_OS"] == "Linux", "wrong reproduction host")
    rustc = q.command(["rustc", "+1.85.1", "-vV"], env=env).stdout
    replay.validate_toolchain(rustc, "linux-debug")
    steps = []
    with tempfile.TemporaryDirectory(prefix="encabulator-reproduce-") as directory:
        root = Path(directory)
        q.require(not root.is_relative_to(q.ROOT), "reproduction inside source tree")
        env.update(CARGO_TARGET_DIR=str(root / "target"), CARGO_HOME=str(root / "cargo-home"))
        for profile in ("debug", "release"):
            flags = ["--release"] if profile == "release" else []
            q.command(["cargo", "+1.85.1", "test", "--offline", "--locked", *flags, "--all-targets"], env=env)
            tests = set()
            for path, names in sorted(targets.items()):
                p = q.command(["cargo", "+1.85.1", "test", "--offline", "--locked", *flags, "--test",
                               Path(path).stem, "--", "--nocapture", "--test-threads=1"], env=env)
                tests.update((path, name) for name in replay.parse_rust(p.stdout, names))
            q.require(set(controls.values()) <= tests, "missing reproduced control tests")
            steps.append({"profile": profile, "cases": sorted(cases), "controls": sorted(controls),
                          "tests": [list(x) for x in sorted(tests)]})
        for flags in ([], ["-O"]):
            p = q.command([sys.executable, "-B", "-E", *flags, "verification/reference.py"], env=env)
            replay.parse_reference(p.stdout, cases)
            q.command([sys.executable, "-B", "-E", *flags, "verification/check_api.py"], env=env)
            q.command([sys.executable, "-B", "-E", *flags, "verification/check_graph.py", "validate"], env=env)
        q.command([sys.executable, "-B", "verification/check_policy.py", "source"], env=env)
        q.command([sys.executable, "-B", "verification/check_policy.py", "package"], env=env)
        q.command(["cargo", "+1.85.1", "check", "--offline", "--locked", "--lib"], env=env)
        q.command(["cargo", "+1.85.1", "test", "--offline", "--locked", "--doc"], env=env)
        # Reconstruct the canonical graph again from the exact clean checkout.
        current = g.digest(g.canonical(g.Registry(co).graph))
        q.require(current == ctx["graph_sha256"] == os.environ["REKG_EXPECTED_GRAPH"], "reproduction graph mismatch")
    q.save(co, ctx, "reproduction", {"rustc": rustc, "profiles": steps,
           "reference_modes": ["normal", "optimized"], "graph_sha256": current,
           "checks": ["api", "graph", "source", "package", "library", "doctests"]})


if __name__ == "__main__":
    main()

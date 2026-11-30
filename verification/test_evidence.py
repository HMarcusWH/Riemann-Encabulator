"""Synthetic controls only; no test fixture authenticates a real run."""
import copy
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

import reconcile_evidence as e


class EvidenceControls(unittest.TestCase):
    def setUp(self):
        self.plan = e.expected_plan(
            [{"state": "implemented", "release_scope": True,
              "reference_cases": [{"id": "REF-A", "state": "implemented", "rust_test_path": "tests/a.rs", "rust_test_name": "shared"}]}],
            [{"id": "ev:C", "state": "implemented", "test_path": "tests/a.rs", "test_name": "control"}])
        self.source = {"repo": "fixture/fixture", "checked_commit": "a" * 40, "checked_tree": "b" * 40, "dirty": False}
        self.identity = (self.source, "c" * 64)
        self.outcomes = {"source": self.source, "graph_sha256_expected": self.identity[1],
                         "graph_sha256_reconstructed": self.identity[1], "run_id": 10, "run_attempt": 2,
                         "problems": [], "pr_head": None,
                         "prerequisite_results": {"test": "success", "reference-and-portability": "success", "traceability": "success"},
                         "jobs": [{"name": name, "id": i+1, "status": "completed", "conclusion": "success", "run_id": 10,
                                   "run_attempt": 2, "head_sha": self.source["checked_commit"]}
                                  for i, name in enumerate([*e.JOBS.values(), "reference-and-portability", "traceability"])]}
        self.rust = ("\nrunning 2 tests\ntest control ... ok\n"
                     "test shared ... RUST_REFERENCE_CASE REF-A: PASS\nok\n\n"
                     "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n")
        self.records = {lane: self.record(lane) for lane in e.LANES}

    def record(self, lane):
        raw = "REFERENCE_CASE REF-A: PASS\n" if lane in e.PY_LANES else self.rust
        target, argv = e.commands_for(lane, self.plan)[0]
        return {"schema_version": 1, "source": self.source, "graph_sha256": self.identity[1],
                "run_id": 10, "run_attempt": 2, "lane": lane, "job_name": e.lane_job(lane),
                "toolchain": "Python 3.12.0" if lane in e.PY_LANES else "rustc 1.85.1 (fixture)",
                "commands": [{"target": target, "argv": argv, "exit_code": 0, "stdout": raw, "stderr": "",
                              "stdout_sha256": e.sha256(raw.encode()), "stderr_sha256": e.sha256(b"")}]}

    def evaluate(self, records=None, outcomes=None):
        return e.reconcile(self.records if records is None else records, self.identity, 10, 2, self.plan,
                           self.outcomes if outcomes is None else outcomes)

    def test_complete_never_authenticates(self):
        out = self.evaluate()
        self.assertEqual(out["coverage"], "STRUCTURALLY_RECONCILED")
        self.assertEqual(out["authentication"], "NOT_AUTHENTICATED")
        self.assertEqual(out["release_state"], "BLOCKED")
        self.assertIs(out["publication_authorized"], False)
        self.assertEqual(len(out["lanes"]), 8)
        self.assertEqual(sum(len(x["control_ids"]) for x in out["lanes"]), 6)

    def test_missing_or_duplicate_lane_and_stale_identity(self):
        for mutate in (lambda d: d.pop("linux-debug"),
                       lambda d: d.update(extra=d["linux-debug"]),
                       lambda d: d["linux-debug"].update(run_attempt=1),
                       lambda d: d["linux-debug"].update(graph_sha256="d" * 64),
                       lambda d: d["linux-debug"].update(source={**self.source, "checked_tree": "e" * 40}),
                       lambda d: d.update({"windows-debug": d["linux-debug"]})):
            records = copy.deepcopy(self.records)
            mutate(records)
            with self.assertRaises(ValueError):
                self.evaluate(records)

    def test_command_failure_and_log_digest(self):
        for mutate in (lambda d: d.update(exit_code=1), lambda d: d.update(exit_code=False),
                       lambda d: d.update(stdout=d["stdout"]+"\n"),
                       lambda d: d.update(argv=["cargo", "test"]),
                       lambda d: d.update(target="tests/b.rs")):
            records = copy.deepcopy(self.records)
            mutate(records["linux-debug"]["commands"][0])
            with self.assertRaises(ValueError):
                self.evaluate(records)

    def test_exact_reference_inventory(self):
        for raw in ("", "REFERENCE_CASE REF-A: PASS\nREFERENCE_CASE REF-A: PASS\n",
                    "REFERENCE_CASE REF-B: PASS\n", "RUST_REFERENCE_CASE REF-A: PASS\n", "REFERENCE_CASE REF-A: FAIL\n"):
            with self.assertRaises(ValueError):
                e.parse_reference(raw, self.plan[0])
        self.assertEqual(e.parse_reference("REFERENCE_CASE REF-A: PASS\n", self.plan[0]), {"REF-A"})

    def test_rust_marker_ownership_and_completion(self):
        for raw in (self.rust.replace("REF-A: PASS", "REF-B: PASS"),
                    self.rust.replace("REF-A: PASS", "REF-A: PASS\nRUST_REFERENCE_CASE REF-A: PASS"),
                    self.rust.replace("test control ... ok\n", ""),
                    self.rust.replace("test shared ...", "test control ..."),
                    self.rust.replace("\nok\n", "\nFAILED\n"),
                    self.rust.replace("0 ignored", "1 ignored"),
                    self.rust.replace("0 filtered out", "1 filtered out"),
                    self.rust.split("test result:")[0],
                    self.rust.replace("test control ... ok", "test control ... RUST_REFERENCE_CASE REF-A: PASS\nok")):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                e.parse_rust(raw, self.plan[2]["tests/a.rs"])
        self.assertEqual(e.parse_rust(self.rust, self.plan[2]["tests/a.rs"]), {"shared", "control"})

    def test_outcome_failure_duplicate_stale(self):
        for mutate in (lambda d: d.update(run_id=11), lambda d: d.update(run_attempt=1),
                       lambda d: d.update(problems=["BROKEN"]),
                       lambda d: d["jobs"][0].update(conclusion="failure"),
                       lambda d: d["jobs"][0].update(run_attempt=1),
                       lambda d: d["jobs"][0].update(head_sha="f"*40),
                       lambda d: d["jobs"].append(d["jobs"][0]),
                       lambda d: d["jobs"][1].update(id=d["jobs"][0]["id"]),
                       lambda d: d["jobs"].pop()):
            outcomes = copy.deepcopy(self.outcomes)
            mutate(outcomes)
            with self.assertRaises(ValueError):
                self.evaluate(outcomes=outcomes)

    def test_plan_rejects_ambiguous_or_unselected_rows(self):
        case = {"id": "REF-A", "state": "implemented", "rust_test_path": "tests/a.rs", "rust_test_name": "shared"}
        control = {"id": "ev:C", "state": "implemented", "test_path": "tests/a.rs", "test_name": "control"}
        for row in ({"state": "planned", "release_scope": True, "reference_cases": [case]},
                    {"state": "implemented", "release_scope": False, "reference_cases": [case]},
                    {"state": "implemented", "release_scope": True, "reference_cases": [case, case]},
                    {"state": "implemented", "release_scope": True, "reference_cases": [{**case, "rust_test_path": "../a.rs"}]}):
            with self.assertRaises(ValueError):
                e.expected_plan([row], [control])


class FrozenCheckoutControls(unittest.TestCase):
    def test_frozen_bytes_survive_autocrlf_checkout(self):
        """Exercise the actual frozen inventory under Windows-style Git checkout."""
        scope = json.loads((e.ROOT / "verification/release_scope.json").read_text(encoding="utf-8"))
        frozen = scope["frozen_files"]
        self.assertTrue(frozen)
        self.assertIn("LICENSE", frozen)
        self.assertIn("NOTICE", frozen)
        with tempfile.TemporaryDirectory(prefix="encabulator-eol-") as directory:
            sandbox = Path(directory)
            root = sandbox / "checkout"
            root.mkdir()
            global_config = sandbox / "gitconfig"
            global_config.touch()
            env = dict(os.environ, GIT_CONFIG_NOSYSTEM="1",
                       GIT_CONFIG_GLOBAL=str(global_config), GIT_ATTR_NOSYSTEM="1")

            def git(*args):
                return subprocess.run(["git", "-c", "core.autocrlf=true", *args],
                                      cwd=root, env=env, check=True, capture_output=True)

            git("init", "--quiet", "--template=")
            (root / ".gitattributes").write_bytes((e.ROOT / ".gitattributes").read_bytes())
            for path, blob in sorted(frozen.items()):
                data = (e.ROOT / path).read_bytes()
                self.assertEqual(e.blob_sha(data), blob, path)
                fixture = root / path
                fixture.parent.mkdir(parents=True, exist_ok=True)
                fixture.write_bytes(data)
            git("add", "--", ".gitattributes", *sorted(frozen))
            # Force Git to materialize the indexed bytes again; simply adding
            # files would not exercise checkout-time end-of-line conversion.
            for path in frozen:
                (root / path).unlink()
            git("checkout-index", "--force", "--all")
            for path, blob in sorted(frozen.items()):
                with self.subTest(path=path):
                    self.assertEqual(e.blob_sha((root / path).read_bytes()), blob)


if __name__ == "__main__":
    unittest.main(verbosity=2)

"""Download actual primary evidence and run the complete archive verifier."""
import copy
import json
from pathlib import Path
import sys
import tempfile

import qualification_support as q
import review_bundle as bundle


def reject(fn):
    try:
        fn()
    except (ValueError, OSError):
        return
    raise ValueError("adversarial archive unexpectedly admitted")


def main():
    co, _, plan, ctx = q.context()
    run, attempt = ctx["run_id"], ctx["run_attempt"]
    expected = bundle.expected_members(run, attempt)
    metadata = q.metadata(ctx, expected)
    with tempfile.TemporaryDirectory(prefix="encabulator-actual-archives-") as directory:
        root = Path(directory)
        archives = root / "archives"
        archives.mkdir()
        for row in metadata["artifacts"]:
            (archives / f"github-actions-artifact-{row['id']}.zip").write_bytes(q.download(row))
        meta = root / "artifacts.json"
        meta.write_bytes(q.canonical(metadata))
        args = [str(q.ROOT / "verification/review_bundle.py"), "--metadata", str(meta),
                "--archives", str(archives), "--checkout", str(q.ROOT),
                "--run-id", str(run), "--attempt", str(attempt)]
        outputs = []
        for flags in ([], ["-O"]):
            p = q.command([sys.executable, "-B", "-E", *flags, *args], env=q.local_env())
            outputs.append(bundle.parse(p.stdout))
        q.require(outputs[0] == outputs[1], "normal/optimized review mismatch")
        result = outputs[0]
        r = result["reconciliation"]
        q.require(r["source"] == ctx["source"] and r["graph_sha256"] == ctx["graph_sha256"]
                  and r["run_id"] == run and r["run_attempt"] == attempt
                  and r["reference_case_count"] == len(plan[0]) and r["negative_control_count"] == len(plan[1])
                  and len(r["lanes"]) == 8 and result["benchmark_batches"] == 30, "review coverage")
        q.require(result["authentication"] == "NOT_AUTHENTICATED" and result["release_state"] == "BLOCKED"
                  and result["publication_authorized"] is False, "review authority")
        # Negative controls use copies of the actual provider data.
        bad = copy.deepcopy(metadata)
        bad["artifacts"][0]["digest"] = "sha256:" + "0" * 64
        reject(lambda: bundle.read_archives(bad, archives, run, attempt))
        bad = copy.deepcopy(metadata)
        bad["artifacts"].pop()
        reject(lambda: bundle.read_archives(bad, archives, run, attempt))
        reject(lambda: bundle.read_archives(metadata, archives, run, attempt + 1))
        first = archives / f"github-actions-artifact-{metadata['artifacts'][0]['id']}.zip"
        raw = first.read_bytes()
        first.write_bytes(raw + b"corrupted")
        reject(lambda: bundle.read_archives(metadata, archives, run, attempt))
        first.write_bytes(raw)
        print("ARCHIVE_RECONCILIATION_OK: seven actual ZIPs; both Python modes; four negative controls")
    q.save(co, ctx, "archive", {"review": result, "python_modes": ["normal", "optimized"],
                               "negative_controls": ["digest", "missing", "attempt", "corrupt-bytes"]})


if __name__ == "__main__":
    main()

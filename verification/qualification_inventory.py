"""Current-run review inventory, not a receipt or an authentication authority."""
from pathlib import Path
import os
import tempfile

import check_api
import check_graph as g
import qualification_support as qualification

ROOT = Path(__file__).resolve().parents[1]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def main():
    co = g.Checkout(ROOT)
    require(not co.source["dirty"], "dirty qualification checkout")
    reg = g.Registry(co)
    inv, registry, sources = check_api.load(ROOT)
    api_count, contract_count = check_api.validate(inv, registry, sources)
    directory = co.output_dir("target/traceability/evidence-report", "target/traceability")
    source = directory / "run-outcomes.json"
    require(source.is_file() and not source.is_symlink(), "missing outcome inventory")
    report = g.parse(source.read_bytes(), "current run outcomes")
    graph_sha = g.digest(g.canonical(reg.graph))
    require(report["source"] == co.source and not report["problems"], "source/report mismatch")
    require(report["graph_sha256_expected"] == graph_sha == report["graph_sha256_reconstructed"], "graph digest mismatch")
    require(report["run_id"] == int(os.environ["GITHUB_RUN_ID"]) and
            report["run_attempt"] == int(os.environ["GITHUB_RUN_ATTEMPT"]), "wrong run/attempt")
    jobs = {job["name"]: job for job in report["jobs"]}
    require(len(jobs) == len(report["jobs"]), "duplicate job name")
    platforms = ["test (ubuntu-latest)", "test (windows-latest)", "test (macos-latest)"]
    reference = ["reference-and-portability"]
    traceability = ["traceability"]
    require(set(jobs) == set(platforms + reference + traceability), "unexpected preceding job inventory")
    lane = {"LINUX-TEST": platforms[0:1], "WINDOWS-TEST": platforms[1:2], "MACOS-TEST": platforms[2:3],
            "RUST-FIXTURES": platforms, "RUST-NEGATIVE-CONTROLS": platforms,
            "DOCS": platforms + reference, "GRAPH-VALIDATION": traceability,
            "GRAPH-REPRODUCIBILITY": traceability,
            "EXECUTION-REPLAY": platforms + reference}
    for cid in ("REFERENCE-NORMAL", "REFERENCE-OPTIMIZED", "BARE-METAL-CHECK", "MSRV-CHECK",
                "DEPENDENCY-POLICY", "FORMAT", "CLIPPY", "PACKAGE-CHECK", "API-INVENTORY", "BENCHMARK-RECORD"):
        lane[cid] = reference
    require(not (set(lane) & set(qualification.CHECK_JOBS)) and
            set(lane) | set(qualification.CHECK_JOBS) == {cid for cid, check in reg.checks.items() if check["kind"] == "automated"}, "unmapped check lane")
    def gate_row(gid):
        gate = reg.gates[gid]
        checks = []
        for cid in gate["check_ids"]:
            check = reg.checks[cid]
            checks.append({"check_id": cid, "procedure_path": check["procedure_path"],
                           "procedure_locator": check["procedure_locator"],
                           "state": ("REVIEW_PENDING" if check["kind"] == "review" else
                                     "DOWNSTREAM_PENDING" if cid in qualification.CHECK_JOBS else "UNAUTHENTICATED_JOB_CONTEXT"),
                           "job_context": [jobs[n] for n in lane.get(cid, [])]})
        return {"gate_id": gid, "level": gate["level"], "checks": checks}
    rows = []
    for cid, c in sorted(reg.contracts.items()):
        rows.append({"contract_id": cid, "module_id": c["module_id"], "state": c["state"],
                     "release_scope": c["release_scope"], "rust_symbol": c["rust_symbol"],
                     "api_items": [v for v in inv["items"] if v["contract_id"] == cid],
                     "spec_path": c["spec_path"], "spec_locator": c["spec_locator"],
                     "binding": reg.bindings[cid], "reference_cases": c["reference_cases"],
                     "negative_controls": [v for v in reg.controls.values() if v["contract_id"] == cid],
                     "gates": [gate_row(gid) for gid in c["required_gates"]]})
    result = {"schema_version": 1, "source": co.source, "run_id": report["run_id"],
              "run_attempt": report["run_attempt"], "graph_sha256": graph_sha,
              "api_entry_count": api_count, "implemented_contract_count": contract_count,
              "contracts": rows, "global_gates": [gate_row(gid) for gid in sorted(reg.release_gates)],
              "release_state": "BLOCKED", "authentication": "NOT_AUTHENTICATED",
              "prerequisite_results": report["prerequisite_results"], "publication_authorized": False,
              "authority": "Job conclusions and check locators are review context only. Individual case execution and gate coverage still require independent current-source authentication. No PASS receipt is generated."}
    target = directory / "qualification-inventory.json"
    require(not target.is_symlink(), "unsafe qualification output")
    require(co.identity() == co.source, "checkout changed during qualification inventory")
    with tempfile.NamedTemporaryFile(dir=directory, delete=False) as f:
        f.write(g.canonical(result))
        tmp = Path(f.name)
    tmp.replace(target)
    print(f"QUALIFICATION_INVENTORY: {len(rows)} contracts; BLOCKED / NOT_AUTHENTICATED")


if __name__ == "__main__":
    main()

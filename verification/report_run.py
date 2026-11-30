"""Report current GitHub job outcomes separately from REKG-Lite's graph.

This CI-only reporter reads the exact current run/attempt through GitHub's
read-only Actions API. The graph itself stays offline. The report is not a gate
receipt or an independent admission decision and does not attest its own job.
"""
import json
import os
from pathlib import Path
import sys
from urllib.request import Request, urlopen

import check_graph as g
import qualification_support as qualification


def main():
    co = g.Checkout(Path.cwd())
    env = os.environ
    run_id = int(env["GITHUB_RUN_ID"])
    attempt = int(env["GITHUB_RUN_ATTEMPT"])
    if env["GITHUB_REPOSITORY"] != g.REPO or co.source["checked_commit"] != env["GITHUB_SHA"]:
        raise RuntimeError("Reporter checked-source identity mismatch")
    need_results = json.loads(env["REKG_NEEDS"])
    event = json.loads(Path(env["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    pr = event.get("pull_request")
    expected = need_results["traceability"]["outputs"].get("graph_sha256", "")
    actual = None
    problems = []
    try:
        reg = g.Registry(co)
        if co.source["dirty"]:
            raise g.Invalid("reporter dirty checkout")
        actual = g.digest(g.canonical(reg.graph))
        if expected != actual:
            problems.append("MISSING_OR_MISMATCHED_GRAPH_DIGEST")
    except (g.Invalid, g.EnvironmentErrorREKG, OSError, ValueError, KeyError, TypeError) as exc:
        problems.append("GRAPH_RECONSTRUCTION_FAILED")
        print(f"Graph reconstruction: {exc}", file=sys.stderr)
    jobs = []
    try:
        url = f"https://api.github.com/repos/{g.REPO}/actions/runs/{run_id}/attempts/{attempt}/jobs?per_page=100"
        req = Request(url, headers={"Authorization": "Bearer " + env["REKG_READ_TOKEN"], "Accept":"application/vnd.github+json", "X-GitHub-Api-Version":"2022-11-28", "User-Agent":"REKG-Lite CI reporter"})
        with urlopen(req, timeout=20) as response:
            inventory = json.load(response)
        if inventory["total_count"] != len(inventory["jobs"]):
            raise ValueError("incomplete job inventory")
        # Keep the primary evidence bundle independent of downstream jobs.
        # They may already be visible as queued/waiting jobs in the Actions API.
        for job in inventory["jobs"]:
            name = job["name"]
            if name in {qualification.REPORT_JOB, qualification.FINAL_JOB, *qualification.DOWNSTREAM, "consumer"}:
                continue
            if name not in qualification.PRIMARY and name != "test":
                raise ValueError("unexpected job in primary report")
            if job["run_id"] != run_id or job["head_sha"] not in {env["GITHUB_SHA"], pr["head"]["sha"] if pr else env["GITHUB_SHA"]}:
                raise ValueError("job source/run mismatch")
            if "run_attempt" in job and job["run_attempt"] != attempt:
                raise ValueError("wrong run attempt")
            jobs.append({k: job.get(k) for k in ("id","name","status","conclusion","head_sha","html_url","run_id","run_attempt")})
            observed = qualification.job_observation(job)
            if observed["classification"] != "SUCCESS":
                print("PRIMARY_JOB_BLOCKED:", json.dumps(observed, sort_keys=True))
        diff = qualification.name_differences([job["name"] for job in jobs], qualification.PRIMARY)
        if any(diff.values()):
            problems.append("PRIMARY_JOB_INVENTORY_MISMATCH")
            print("PRIMARY_JOB_INVENTORY_BLOCKED:", json.dumps({
                **diff, "collapsed_matrices": {"test": qualification.COLLAPSED_MATRICES["test"]}
                if "test" in diff["unexpected"] else {},
            }, sort_keys=True))
    except (OSError, ValueError, KeyError, TypeError) as exc:
        # Never print authentication headers or exception bodies containing credentials.
        problems.append("JOB_INVENTORY_UNAVAILABLE")
        print(f"Job inventory unavailable: {type(exc).__name__}", file=sys.stderr)
    report = {"schema_version":1, "source":co.source, "run_id":run_id, "run_attempt":attempt,
              "pr_head":pr["head"]["sha"] if pr else None, "pr_base":pr["base"]["sha"] if pr else None,
              "workflow_commit":env.get("GITHUB_WORKFLOW_SHA"), "graph_sha256_expected":expected or None,
              "graph_sha256_reconstructed":actual,
              "prerequisite_results":{k:v["result"] for k,v in sorted(need_results.items())},
              "jobs":sorted(jobs,key=lambda j:j["id"]), "problems":problems,
              "authority":"CI outcome inventory only; not a gate receipt, mathematical proof, or authenticated qualification. Individual case/check scopes require independent reconciliation."}
    d=co.output_dir("target/traceability/evidence-report","target/traceability")
    d.mkdir(parents=True,exist_ok=True)
    out=d/"run-outcomes.json"
    if out.is_symlink():
        raise RuntimeError("unsafe report output")
    out.write_bytes(g.canonical(report))
    for name, result in report["prerequisite_results"].items():
        if result != "success":
            print("PRIMARY_PREREQUISITE_BLOCKED:", name, result,
                  "(provider status only; inspect actual job/runner logs)")
    print("EVIDENCE_REPORT:", report["prerequisite_results"], problems)
    return 1 if problems else 0


if __name__=="__main__":
    sys.exit(main())

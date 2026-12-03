"""Bind this one crates.io release candidate to its successful integrated CI run."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import tomllib
from urllib.error import HTTPError
from urllib.request import Request, urlopen

import check_docs
import qualification_support as q
import reconcile_evidence as replay
import review_bundle as bundle

NAME = "riemann-encabulator"
VERSION = "1.0.0-rc.1"
ARCHIVE = f"{NAME}-{VERSION}.crate"


def qualification():
    run = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_bytes())["workflow_run"]
    _, _, (source, graph), _ = replay.load_context()
    q.require(run["path"] == ".github/workflows/ci.yml" and run["head_branch"] == "main"
              and run["head_sha"] == source["checked_commit"] == os.environ["CANDIDATE_SHA"],
              "unexpected workflow, branch or source commit")
    ctx = {"run_id": run["id"], "run_attempt": run["run_attempt"], "head_sha": run["head_sha"],
           "source": source, "graph_sha256": graph}
    suffix = f"-{ctx['run_id']}-{ctx['run_attempt']}"
    expected_jobs = q.PRIMARY | {q.REPORT_JOB} | set(q.DOWNSTREAM)
    raw = bundle.parse(q.api_request(
        f"/actions/runs/{ctx['run_id']}/attempts/{ctx['run_attempt']}/jobs?per_page=100"))
    jobs = q.validate_provider_jobs(ctx, expected_jobs, raw)
    reporter = next(row for row in raw["jobs"] if row["name"] == q.FINAL_JOB)
    q.require(reporter["status"] == "completed" and reporter["conclusion"] == "success", "final job failed")

    primary = set(bundle.expected_members(ctx["run_id"], ctx["run_attempt"]))
    final_name = "qualification-final" + suffix
    rows = q.metadata(ctx, primary | set(q.artifact_names(ctx)) | {final_name})["artifacts"]
    artifacts = {row["name"]: row for row in rows}
    final = q.validate_record(q.read_single(artifacts[final_name], "final.json"), ctx, "final")
    inputs = {name: {"id": row["id"], "digest": row["digest"]}
              for name, row in artifacts.items() if name != final_name}
    q.require(final["technical_status"] == "TECHNICALLY_QUALIFIED"
              and final["artifacts"] == inputs and final["preceding_jobs"] == jobs, "final evidence mismatch")
    linux = q.read_single(artifacts["qualification-consumer-linux" + suffix], "consumer-linux.json")
    package = q.validate_record(linux, ctx, "consumer-linux")["package_archive"]
    with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as env:
        print("QUALIFIED_CHECKSUM=" + package["sha256"], file=env)
    print(f"Qualified {source['checked_commit']} in {len(jobs) + 1} jobs with {len(rows)} artifacts.")


def registry_checksum():
    request = Request(f"https://index.crates.io/ri/em/{NAME}",
                      headers={"User-Agent": "Riemann-Encabulator release verification (github.com/HMarcusWH/Riemann-Encabulator)"})
    try:
        with urlopen(request, timeout=30) as response:
            versions = [json.loads(line) for line in response if line.strip()]
    except HTTPError as exc:
        if exc.code == 404:
            return None
        raise
    for row in versions:
        if row["name"] == NAME and row["vers"] == VERSION:
            q.require(row["yanked"] is False, "release candidate is yanked")
            return row["cksum"]
    return None


def archive_checksum():
    digest = q.sha256((q.ROOT / "target" / "package" / ARCHIVE).read_bytes())
    q.require(digest == os.environ["QUALIFIED_CHECKSUM"], "archive differs from qualified Linux package")
    return digest


def preflight():
    checksum = archive_checksum()
    current = registry_checksum()
    q.require(current is None or current == checksum, "registry version already contains different bytes")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        print("published=" + ("false" if current is None else "true"), file=output)
    print("Release candidate SHA-256:", checksum)


def verify():
    checksum = archive_checksum()
    for attempt in range(24):
        current = registry_checksum()
        if current is not None:
            break
        if attempt < 23:
            time.sleep(5)
    q.require(current == checksum, "registry checksum does not match the qualified archive")
    recipe = check_docs.recipes()["first-calculation"]
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        cache = root / "cargo-home"
        app = root / "app"
        (app / "src").mkdir(parents=True)
        (app / "Cargo.toml").write_text(
            f'[package]\nname = "registry-smoke"\nversion = "0.0.0"\nedition = "2021"\n'
            f'\n[dependencies]\n{NAME} = "={VERSION}"\n', encoding="utf-8")
        (app / "src/main.rs").write_text(recipe["source"], encoding="utf-8")
        env = dict(os.environ, CARGO_HOME=str(cache))
        cargo = ["cargo", "+1.85.1"]
        subprocess.run(cargo + ["generate-lockfile"], cwd=app, env=env, check=True)
        subprocess.run(cargo + ["fetch", "--locked"], cwd=app, env=env, check=True)
        packages = tomllib.loads((app / "Cargo.lock").read_text(encoding="utf-8"))["package"]
        lib = next(p for p in packages if p["name"] == NAME)
        q.require(lib["version"] == VERSION and lib["checksum"] == checksum
                  and lib["source"] == "registry+https://github.com/rust-lang/crates.io-index",
                  "consumer did not lock the authorized crates.io version")
        archives = list((cache / "registry" / "cache").glob("*/" + ARCHIVE))
        q.require(len(archives) == 1 and q.sha256(archives[0].read_bytes()) == checksum,
                  "downloaded bytes differ from the qualified archive")
        result = subprocess.run(cargo + ["run", "--release", "--offline", "--locked", "--quiet"],
                                cwd=app, env=env, capture_output=True, text=True, check=True)
        check_docs.record(recipe, result.stdout)
    print(f"Verified {NAME} {VERSION} from crates.io, sha256={checksum}, consumer output={result.stdout.strip()}")


if __name__ == "__main__":
    {"qualification": qualification, "preflight": preflight, "verify": verify}[sys.argv[1]]()

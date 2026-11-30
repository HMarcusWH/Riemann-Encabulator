"""Shared exact-run context and read-only Actions artifact transport.

The caller supplies a trusted checked-out revision. CI metadata and local records
are technical evidence, not independent review or release authorization.
"""
import hashlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener
import zipfile

import reconcile_evidence as replay
import review_bundle as bundle

ROOT = Path(__file__).resolve().parents[1]
PRIMARY = {*replay.JOBS.values(), "reference-and-portability", "traceability"}
CONSUMERS = {"consumer (ubuntu-latest)": "consumer-linux",
             "consumer (windows-latest)": "consumer-windows",
             "consumer (macos-latest)": "consumer-macos"}
DOWNSTREAM = {"Archive reconciliation": "archive", "Compiler API audit": "compiler-api",
              **CONSUMERS, "Clean reproduction": "reproduction"}
FINAL_JOB = "Final technical qualification"
REPORT_JOB = "Evidence report"
CHECK_JOBS = {"ARCHIVE-RECONCILIATION": ["Archive reconciliation"],
              "COMPILER-API-AUDIT": ["Compiler API audit"],
              "EXTERNAL-CONSUMER": sorted(CONSUMERS),
              "CLEAN-REPRODUCTION": ["Clean reproduction"]}
LIMIT = 16 * 1024 * 1024


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def canonical(obj):
    return (json.dumps(obj, sort_keys=True, indent=2, ensure_ascii=True, allow_nan=False) + "\n").encode()


def command(argv, cwd=ROOT, env=None, check=True):
    p = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8")
    if check and p.returncode:
        # Never pass an Actions token to subprocesses that do not need it.
        print(p.stdout, end="")
        print(p.stderr, end="", file=sys.stderr)
        raise ValueError("failed command: " + " ".join(argv))
    return p


def local_env():
    env = dict(os.environ)
    env.pop("REKG_READ_TOKEN", None)
    env.pop("GITHUB_TOKEN", None)
    env.pop("GH_TOKEN", None)
    env.update(CARGO_NET_OFFLINE="true", CARGO_TERM_COLOR="never", PYTHONDONTWRITEBYTECODE="1")
    return env


def context():
    co, reg, identity, plan = replay.load_context()
    source, graph = identity
    run, attempt = int(os.environ["GITHUB_RUN_ID"]), int(os.environ["GITHUB_RUN_ATTEMPT"])
    require(run > 0 and attempt > 0 and os.environ["GITHUB_REPOSITORY"] == source["repo"]
            and os.environ["GITHUB_SHA"] == source["checked_commit"], "wrong checkout/run identity")
    event = bundle.parse(Path(os.environ["GITHUB_EVENT_PATH"]).read_bytes())
    pr = event.get("pull_request")
    head = pr["head"]["sha"] if pr else source["checked_commit"]
    require(re.fullmatch(r"[0-9a-f]{40}", head) is not None, "invalid PR head")
    return co, reg, plan, {"source": source, "graph_sha256": graph, "run_id": run,
                           "run_attempt": attempt, "head_sha": head}


def record(ctx, kind, details):
    return {"schema_version": 1, **ctx, "kind": kind, "details": details,
            "authentication": "NOT_AUTHENTICATED", "release_state": "BLOCKED",
            "publication_authorized": False}


def save(co, ctx, kind, details):
    require(co.identity() == co.source, "checkout changed during qualification")
    directory = co.output_dir(f"target/complete-qualification/{ctx['run_id']}-{ctx['run_attempt']}",
                              "target/complete-qualification")
    data = canonical(record(ctx, kind, details))
    replay.atomic_write(directory / (kind + ".json"), data)
    print(f"QUALIFICATION_RECORD_OK: {kind}; sha256={sha256(data)}")


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def read_limited(response):
    data = response.read(LIMIT + 1)
    require(len(data) <= LIMIT, "oversized provider response")
    return data


def api_request(path, archive=False):
    """Only authenticated API requests; signed blob redirects never receive token."""
    require(path.startswith("/actions/"), "unsupported API scope")
    repo = os.environ["GITHUB_REPOSITORY"]
    require(repo == "HMarcusWH/Riemann-Encabulator", "unexpected repository")
    url = f"https://api.github.com/repos/{repo}{path}"
    request = Request(url, headers={"Authorization": "Bearer " + os.environ["REKG_READ_TOKEN"],
                                    "Accept": "application/vnd.github+json",
                                    "X-GitHub-Api-Version": "2022-11-28",
                                    "User-Agent": "Encabulator release qualification"})
    opener = build_opener(NoRedirect())
    try:
        try:
            with opener.open(request, timeout=60) as response:
                return read_limited(response)
        except HTTPError as exc:
            with exc:
                if not archive or exc.code not in {301, 302, 303, 307, 308}:
                    raise ValueError(f"Actions API HTTP {exc.code}") from None
                location = exc.headers.get("Location", "")
            parsed = urlsplit(location)
            require(parsed.scheme == "https" and parsed.hostname and not parsed.username and not parsed.password,
                    "unsafe signed archive URL")
            # No credentials on redirected request, no further redirects. Do
            # not print signed URLs or HTTP exception representations.
            with opener.open(Request(location, headers={"User-Agent": "Encabulator archive download"}), timeout=60) as response:
                return read_limited(response)
    except (HTTPError, URLError, OSError) as exc:
        raise ValueError("Actions transport failed: " + type(exc).__name__) from None


def artifact_names(ctx):
    suffix = f"-{ctx['run_id']}-{ctx['run_attempt']}"
    return {f"qualification-{kind}{suffix}": kind + ".json" for kind in DOWNSTREAM.values()}


def metadata(ctx, expected):
    run = ctx["run_id"]
    result = bundle.parse(api_request(f"/actions/runs/{run}/artifacts?per_page=100"))
    rows = result["artifacts"]
    require(result["total_count"] == len(rows) == len(expected), "incomplete or mixed-attempt artifact inventory")
    require({r["name"] for r in rows} == set(expected), "unexpected artifact names")
    require(len({r["id"] for r in rows}) == len(rows), "duplicate artifact id")
    for row in rows:
        wr = row["workflow_run"]
        require(type(row["id"]) is int and row["id"] > 0 and row["expired"] is False
                and wr["id"] == run and wr["head_sha"] == ctx["head_sha"]
                and re.fullmatch(r"sha256:[0-9a-f]{64}", row["digest"]) is not None, "artifact identity mismatch")
    return result


def download(row):
    raw = api_request(f"/actions/artifacts/{row['id']}/zip", archive=True)
    require("sha256:" + sha256(raw) == row["digest"], "provider ZIP digest mismatch: " + row["name"])
    return raw


def read_single(row, member):
    raw = download(row)
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        entries = archive.infolist()
        require(len(entries) == 1 and entries[0].filename == member
                and not entries[0].is_dir() and entries[0].file_size <= LIMIT, "qualification ZIP scope")
        return bundle.parse(archive.read(entries[0]))


def validate_record(obj, ctx, kind):
    require(set(obj) == {"schema_version", *ctx.keys(), "kind", "details",
                        "authentication", "release_state", "publication_authorized"}, "qualification record schema")
    require(type(obj["schema_version"]) is int and obj["schema_version"] == 1
            and all(obj[k] == v for k, v in ctx.items()) and obj["kind"] == kind, "qualification identity")
    require(obj["authentication"] == "NOT_AUTHENTICATED" and obj["release_state"] == "BLOCKED"
            and obj["publication_authorized"] is False and isinstance(obj["details"], dict), "qualification authority")
    return obj["details"]


def provider_jobs(ctx, expected):
    raw = bundle.parse(api_request(f"/actions/runs/{ctx['run_id']}/attempts/{ctx['run_attempt']}/jobs?per_page=100"))
    rows = raw["jobs"]
    require(raw["total_count"] == len(rows), "incomplete jobs page")
    require({j["name"] for j in rows} == set(expected) | {FINAL_JOB} and len(rows) == len(expected) + 1,
            "unexpected final job inventory")
    require(len({j["id"] for j in rows}) == len(rows), "duplicate job id")
    result = {}
    for j in rows:
        require(j["run_id"] == ctx["run_id"] and j["run_attempt"] == ctx["run_attempt"]
                and j["head_sha"] in {ctx["head_sha"], ctx["source"]["checked_commit"]}, "stale job")
        if j["name"] == FINAL_JOB:
            continue
        require(j["status"] == "completed" and j["conclusion"] == "success", "failed prerequisite: " + j["name"])
        result[j["name"]] = {k: j[k] for k in ("id", "status", "conclusion", "run_id", "run_attempt", "head_sha")}
    return result

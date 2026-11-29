"""Independent exact rational certificate oracle (not a bounded Rust model).

Shared fixture verdicts and invalid-domain results are evaluated with Fraction.
Representation-overflow controls are deliberately kept in the Rust tests.
"""
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path


def require(ok, detail):
    if not ok:
        raise ArithmeticError(detail)


def vec(raw):
    return [] if raw == "-" else [F(x) for x in raw.split(",")]


def mat(raw):
    shape, values = raw.split(":")
    rows, cols, transpose = map(int, shape.split(","))
    entries = vec(values)
    require(rows >= 0 and cols >= 0 and transpose in (0, 1)
            and len(entries) == rows * cols, "fixture matrix shape")
    if transpose:
        return cols, rows, [entries[i*cols+j] for j in range(cols) for i in range(rows)]
    return rows, cols, entries


def domain(a):
    n, m, entries = a
    if n != m:
        return "Err(DimensionMismatch)"
    if n == 0 or any(entries[i*n+j] != entries[j*n+i]
                     for i in range(n) for j in range(n)):
        return "Err(InvalidDomain)"
    return None


def factor(a, r, tau):
    bad = domain(a)
    if bad:
        return bad
    n, _, entries = a
    rows, cols, factor_entries = r
    if rows != n:
        return "Err(DimensionMismatch)"
    if tau <= 0:
        return "Err(InvalidDomain)"
    # Reconstruct the exact Gram and residual matrices independently of the
    # allocation-free Rust implementation's scalar accumulation order.
    columns = [factor_entries[k::cols] for k in range(cols)]
    gram = [sum((col[i]*col[j] for col in columns), F(0))
            for i in range(n) for j in range(n)]
    residual = [v - (tau if i//n == i % n else F(0)) - g
                for i, (v, g) in enumerate(zip(entries, gram))]
    return "Certified" if sum((v*v for v in residual), F(0)) < tau*tau else "Inconclusive"


def witness(a, x):
    bad = domain(a)
    if bad:
        return bad
    n, _, entries = a
    if len(x) != n:
        return "Err(DimensionMismatch)"
    if not any(x):
        return "Err(InvalidDomain)"
    # Direct double sum rather than the Rust row-sum algorithm.
    q = sum((x[i]*entries[i*n+j]*x[j] for i in range(n) for j in range(n)), F(0))
    return "Refuted" if q <= 0 else "Inconclusive"


def oracle(op, args):
    if op == "factor":
        a, r, tau = args
        return factor(mat(a), mat(r), F(tau))
    if op == "witness":
        a, x = args
        return witness(mat(a), vec(x))
    raise ValueError("unknown certificate operation: " + op)


def run(root, *, check_registry=True):
    cases = {}
    for line in (root/"tests/fixtures/rational_certificates.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid, op, args, expected = line.split("\t")
        require(cid not in cases, "duplicate case: " + cid)
        actual = oracle(op, args.split(";"))
        require(actual == expected, f"{cid}: {actual} != {expected}")
        cases[cid] = expected
        print(f"REFERENCE_CASE {cid}: PASS")
    require(len(cases) == 38, "v0.4 fixture count changed")
    if check_registry:
        registry = json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
        mapped = {r["id"]: r["expected"] for c in registry["contracts"]
                  for r in c["reference_cases"] if r["state"] == "implemented"
                  and r["reference_path"] == "verification/certificate_reference.py"}
        require(cases == mapped, "v0.4 reference inventory/expected mismatch")
    # On a bounded family of exact 2x2 symmetric rational matrices, use
    # Sylvester's criterion independently to falsify any false verdict.
    # This is a mathematical model check, not an execution of Rust.
    vals = [F(-1), F(0), F(1, 2), F(1)]
    factors = witnesses = certified = refuted = 0
    for a, b, c in product(vals, repeat=3):
        matrix = (2, 2, [a, b, b, c])
        pd = a > 0 and a*c-b*b > 0
        for u, v in product(vals, repeat=2):
            for tau in (F(1, 2), F(1), F(2)):
                result = factor(matrix, (2, 1, [u, v]), tau)
                require(result != "Certified" or pd, "false model certificate")
                certified += result == "Certified"
                factors += 1
            if u or v:
                result = witness(matrix, [u, v])
                require(result != "Refuted" or not pd, "false model refutation")
                refuted += result == "Refuted"
                witnesses += 1
    require(certified > 0 and refuted > 0, "vacuous certificate model")
    print(f"PASS: {len(cases)} v0.4 mapped exact fixtures; {factors} factor and {witnesses} witness model comparisons ({certified} certificates, {refuted} refutations)")


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

"""Independent exact v0.3 finite-algebra oracle; active under python -O.

Use Fraction on the abstract rational values, not the Rust checked implementation.
Boundary errors from fixed-width representation are separate Rust controls.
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


def qtext(q):
    q = F(q)
    return f"{q.numerator}/{q.denominator}"


def vtext(v):
    return ",".join(map(qtext, v)) or "-"


def mat(raw):
    shape, raw_entries = raw.split(":")
    r, c, t = map(int, shape.split(","))
    entries = vec(raw_entries)
    require(r >= 0 and c >= 0 and t in (0, 1) and len(entries) == r*c, "matrix shape")
    if t:
        return c, r, [entries[i*c+j] for j in range(c) for i in range(r)]
    return r, c, entries


def cross(w, a, b):
    require(len(w) == len(a) == len(b), "weighted shape")
    return sum((wi*ai*bi for wi, ai, bi in zip(w, a, b)), F(0))


def gram(w, a, b):
    return cross(w, a, a), cross(w, a, b), cross(w, b, b)


def determinant(values):
    aa, ab, bb = values
    return aa*bb-ab*ab


def oracle(op, args):
    if op == "dot":
        a, b = map(vec, args)
        require(len(a) == len(b), "dot shape")
        return qtext(sum((x*y for x, y in zip(a, b)), F(0)))
    if op == "view":
        r, c, a = mat(args[0])
        return f"{r},{c}:{vtext(a)}"
    if op == "symmetry":
        r, c, a = mat(args[0])
        return str(r == c and all(a[i*c+j] == a[j*c+i] for i in range(r) for j in range(c))).lower()
    if op == "quadratic":
        r, c, a = mat(args[0])
        x = vec(args[1])
        require(r == c == len(x), "quadratic shape")
        # Expand independently as a double sum, not the Rust row-sum algorithm.
        return qtext(sum((x[i]*a[i*c+j]*x[j] for i in range(r) for j in range(c)), F(0)))
    if op == "multiply":
        m, k, a = mat(args[0])
        l, n, b = mat(args[1])
        require(k == l, "product shape")
        return vtext([sum((a[i*k+h]*b[h*n+j] for h in range(k)), F(0))
                      for i in range(m) for j in range(n)])
    if op == "gram_type":
        return vtext(vec(args[0]))
    if op == "determinant":
        return qtext(determinant(vec(args[0])))
    if op in ("cross", "gram", "ordered_minors", "nonnegative_det"):
        w, a, b = map(vec, args)
        if op == "cross":
            return qtext(cross(w, a, b))
        g = gram(w, a, b)
        if op == "gram":
            return vtext(g)
        d = determinant(g)
        if op == "ordered_minors":
            # Independent from the implementation's full ordered-pair loop:
            # evaluate unordered pairs once, then double their sum.
            s = 2*sum((w[i]*w[j]*(a[i]*b[j]-a[j]*b[i])**2
                       for i in range(len(w)) for j in range(i+1, len(w))), F(0))
            require(s == 2*d, "ordered-minors identity")
            return qtext(s)
        require(all(x >= 0 for x in w) and d >= 0, "nonnegative determinant premise")
        return qtext(d)
    if op in ("square_sum", "positive_square_sum"):
        w, x = map(vec, args)
        require(len(w) == len(x), "energy shape")
        return qtext(sum((wi*(max(xi, F(0)) if op == "positive_square_sum" else xi)**2
                          for wi, xi in zip(w, x)), F(0)))
    if op == "signed_energy":
        w, a, b = map(vec, args[:3])
        c = F(args[3])
        g = gram(w, a, b)
        direct = sum((wi*(ai+c*bi)**2 for wi, ai, bi in zip(w, a, b)), F(0))
        require(direct == g[0]+c*c*g[2]+2*c*g[1], "signed energy identity")
        return qtext(direct)
    raise ValueError("unknown operation: " + op)


def run(root, *, check_registry=True):
    cases = {}
    for line in (root/"tests/fixtures/extended_algebra.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid, op, args, expected = line.split("\t")
        require(cid not in cases, "duplicate case: " + cid)
        actual = oracle(op, args.split(";"))
        require(actual == expected, f"{cid}: {actual} != {expected}")
        cases[cid] = expected
        print(f"REFERENCE_CASE {cid}: PASS")
    require(len(cases) == 53, "v0.3 reference case count changed")
    if check_registry:
        registry = json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
        mapped = {r["id"]: r["expected"] for c in registry["contracts"]
                  for r in c["reference_cases"] if r["state"] == "implemented"
                  and r["reference_path"] == "verification/algebra_reference.py"}
        require(cases == mapped, "v0.3 reference inventory/expected mismatch")
    # Independent small exact mathematical identity checks. These are not Rust executions.
    vals = [F(-1), F(0), F(1, 2), F(1)]
    checked = 0
    for w in product(vals, repeat=2):
        for a in product(vals, repeat=2):
            for b in product(vals, repeat=2):
                aa, ab, bb = gram(w, a, b)
                minor = a[0]*b[1]-a[1]*b[0]
                require(aa*bb-ab*ab == w[0]*w[1]*minor*minor, "two-point minors model")
                if all(x >= 0 for x in w):
                    require(aa*bb-ab*ab >= 0, "nonnegative determinant model")
                for c in vals:
                    require(sum((wi*(ai+c*bi)**2 for wi, ai, bi in zip(w, a, b)), F(0))
                            == aa+c*c*bb+2*c*ab, "signed expansion model")
                    checked += 1
    print(f"PASS: {len(cases)} v0.3 mapped exact fixtures; {checked} signed expansion model comparisons")


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

"""Independent Fraction oracle for ordinary finite block/equality checks.

No solver or application-specific data. Bounded overflow is tested in Rust;
this oracle works with abstract rational values, not Rust's representation.
"""
from fractions import Fraction as F
import json
from pathlib import Path


def require(ok, detail):
    if not ok:
        raise ArithmeticError(detail)


def matrix(raw):
    shape, data = raw.split(":")
    r, c, t = map(int, shape.split(","))
    values = [] if data == "-" else [F(x) for x in data.split(",")]
    require(r >= 0 and c >= 0 and t in (0, 1) and len(values) == r*c, "shape")
    rows = [values[i*c:(i+1)*c] for i in range(r)]
    if t:
        return c, r, [[rows[i][j] for i in range(r)] for j in range(c)]
    return r, c, rows


def flatten(rows):
    return ",".join(f"{v.numerator}/{v.denominator}" for row in rows for v in row) or "-"


def multiply(a, x):
    m, n, ar = a
    nr, p, xr = x
    require(n == nr, "product shape")
    columns = [[row[j] for row in xr] for j in range(p)]
    return m, p, [[sum((u*v for u, v in zip(row, col)), F(0))
                   for col in columns] for row in ar]


def symmetric(a):
    m, n, rows = a
    return m == n and all(rows[i][j] == rows[j][i] for i in range(m) for j in range(n))


def oracle(op, args):
    if op == "extract":
        m, n, rows = matrix(args[0])
        i, j, r, c = map(int, args[1].split(","))
        if min(i, j, r, c) < 0 or i+r > m or j+c > n:
            return "DimensionMismatch"
        if int(args[2]) != r*c:
            return "DimensionMismatch"
        return flatten([row[j:j+c] for row in rows[i:i+r]])
    mats = list(map(matrix, args[:-1] if op == "assemble" else args))
    if op == "assemble":
        a, b, c, d = mats
        if a[0] != b[0] or c[0] != d[0] or a[1] != c[1] or b[1] != d[1]:
            return "DimensionMismatch"
        if int(args[-1]) != (a[0]+c[0])*(a[1]+b[1]):
            return "DimensionMismatch"
        return flatten([l+r for l, r in zip(a[2], b[2])] +
                       [l+r for l, r in zip(c[2], d[2])])
    if op == "response":
        a, b, x = mats
        if a[1] != x[0] or b[:2] != (a[0], x[1]):
            return "DimensionMismatch"
        return str(multiply(a, x) == b).lower()
    if op == "schur":
        a, b, d, x, s = mats
        n, p = a[0], d[0]
        if a[1] != n or d[1] != p or s[:2] != (p, p) or b[:2] != (n, p) or x[:2] != (n, p):
            return "DimensionMismatch"
        if not all(map(symmetric, (a, d, s))):
            return "InvalidDomain"
        bt = p, n, [[row[j] for row in b[2]] for j in range(p)]
        correction = multiply(bt, x)[2]
        expected = [[v-w for v, w in zip(dr, cr)] for dr, cr in zip(d[2], correction)]
        return str(multiply(a, x) == b and expected == s[2]).lower()
    raise ValueError("unknown fixture operation: " + op)


def run(root, *, check_registry=True):
    cases = {}
    for line in (root/"tests/fixtures/block_schur.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid, op, args, expected = line.split("\t")
        require(cid not in cases, "duplicate case: " + cid)
        actual = oracle(op, args.split(";"))
        require(actual == expected, f"{cid}: {actual} != {expected}")
        cases[cid] = expected
        print(f"REFERENCE_CASE {cid}: PASS")
    require(len(cases) == 40, "v0.6 reference inventory changed")
    if check_registry:
        registry = json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
        mapped = {r["id"]: r["expected"] for c in registry["contracts"]
                  for r in c["reference_cases"] if r["state"] == "implemented"
                  and r["reference_path"] == "verification/block_reference.py"}
        require(cases == mapped, "block reference inventory/expected mismatch")
    print(f"PASS: {len(cases)} v0.6 mapped exact fixtures")


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

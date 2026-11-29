"""Independent Fraction oracle for ordinary polynomial operations; active under -O."""
from fractions import Fraction as F
from itertools import product
from math import prod
import json
from pathlib import Path


def require(ok, detail):
    if not ok:
        raise ArithmeticError(detail)


def vec(raw):
    return [] if raw == "-" else [F(x) for x in raw.split(",")]


def orders(raw):
    return [] if raw == "-" else [int(x) for x in raw.split(",")]


def qtext(q):
    return f"{q.numerator}/{q.denominator}"


def vtext(v):
    return ",".join(map(qtext, v)) or "-"


def trim(a):
    a = list(a)
    while a and a[-1] == 0:
        a.pop()
    return a


def deriv(a, k, x):
    require(k >= 0, "negative derivative order")
    return sum((c * prod(range(i-k+1, i+1)) * x**(i-k)
                for i, c in enumerate(a) if i >= k), F(0))


def convolution(a, b):
    a, b = trim(a), trim(b)
    if not a or not b:
        return []
    return [sum((a[i]*b[k-i] for i in range(len(a))
                 if 0 <= k-i < len(b)), F(0))
            for k in range(len(a)+len(b)-1)]


def lagrange(nodes, values):
    require(len(nodes) == len(values) == len(set(nodes)), "interpolation domain")
    n = len(nodes)
    out = [F(0)] * n
    for i, xi in enumerate(nodes):
        # Explicit Lagrange basis; independent of divided differences in Rust.
        p = [F(1)]
        scale = F(1)
        for j, xj in enumerate(nodes):
            if i == j:
                continue
            p = convolution(p, [-xj, F(1)])
            scale *= xi-xj
        for k, pk in enumerate(p):
            out[k] += values[i]*pk/scale
    return out


def newton_model(nodes, values):
    """Separate unbounded mathematical model of the Newton coefficient recurrence."""
    n = len(nodes)
    if not n:
        return []
    d = list(values)
    for order in range(1, n):
        for i in range(n-1, order-1, -1):
            d[i] = (d[i]-d[i-1])/(nodes[i]-nodes[i-order])
    out = [F(0)]*n
    out[0] = d[-1]
    for j in range(n-2, -1, -1):
        k = n-1-j
        out[k] = out[k-1]
        for h in range(k-1, 0, -1):
            out[h] = out[h-1]-nodes[j]*out[h]
        out[0] = d[j]-nodes[j]*out[0]
    return out


def matrix(raw):
    shape, data = raw.split(":")
    r, c, t = map(int, shape.split(","))
    a = vec(data)
    require(r >= 0 and c >= 0 and t in (0, 1) and len(a) == r*c, "matrix shape")
    if t:
        return c, r, [a[i*c+j] for j in range(c) for i in range(r)]
    return r, c, a


def oracle(op, args):
    if op == "norm":
        r, c, a = matrix(args[0])
        x = vec(args[1])
        require(c == len(x), "coordinate length")
        # Explicit metric pullback, independent of the Rust image-row sum.
        g = [[sum((a[k*c+i]*a[k*c+j] for k in range(r)), F(0))
              for j in range(c)] for i in range(c)]
        return qtext(sum((x[i]*g[i][j]*x[j] for i in range(c) for j in range(c)), F(0)))
    a = vec(args[0])
    if op == "degree":
        t = trim(a)
        return str(len(t)-1) if t else "None"
    if op == "evaluate":
        return qtext(deriv(a, 0, F(args[1])))
    if op == "derivative_at":
        return qtext(deriv(a, int(args[1]), F(args[2])))
    if op == "derivative":
        v = [i*c for i, c in enumerate(trim(a)) if i]
        require(len(v) == int(args[1]), "derivative buffer")
        return vtext(v)
    if op == "add":
        b = vec(args[1])
        n = max(len(trim(a)), len(trim(b)))
        require(n == int(args[2]), "addition buffer")
        return vtext([(a[i] if i < len(a) else F(0))+
                      (b[i] if i < len(b) else F(0)) for i in range(n)])
    if op == "multiply":
        v = convolution(a, vec(args[1]))
        require(len(v) == int(args[2]), "product buffer")
        return vtext(v)
    if op == "interpolate":
        b = vec(args[1])
        v = lagrange(a, b)
        require(all(deriv(v, 0, x) == y for x, y in zip(a, b)), "interpolation reproduction")
        return vtext(v)
    if op == "constraints":
        x, k, y = vec(args[1]), orders(args[2]), vec(args[3])
        require(len(x) == len(k) == len(y), "constraint lengths")
        return str(all(deriv(a, j, t) == v for t, j, v in zip(x, k, y))).lower()
    raise ValueError("unknown polynomial fixture operation: " + op)


def run(root, *, check_registry=True):
    cases = {}
    for line in (root/"tests/fixtures/polynomial.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid, op, args, expected = line.split("\t")
        require(cid not in cases, "duplicate case: " + cid)
        actual = oracle(op, args.split(";"))
        require(actual == expected, f"{cid}: {actual} != {expected}")
        cases[cid] = expected
        print(f"REFERENCE_CASE {cid}: PASS")
    require(len(cases) == 55, "v0.5 fixture inventory changed")
    if check_registry:
        registry = json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
        mapped = {r["id"]: r["expected"] for c in registry["contracts"]
                  for r in c["reference_cases"] if r["state"] == "implemented"
                  and r["reference_path"] == "verification/polynomial_reference.py"}
        require(cases == mapped, "polynomial reference inventory/expected mismatch")
    # A bounded manufactured-data model, not a Rust execution. Distinct nodes in
    # three deliberately nonmonotone orders, with exact coefficient reproduction.
    grids = [(F(-1), F(0), F(2)), (F(1, 2), F(-3, 2), F(0)), (F(2), F(1), F(-1))]
    values = [F(-2), F(-1), F(0), F(1, 2), F(1), F(2)]
    checked = 0
    for nodes in grids:
        for a in product(values, repeat=3):
            y = [deriv(a, 0, x) for x in nodes]
            require(lagrange(nodes, y) == list(a) == newton_model(nodes, y),
                    "manufactured degree-two reproduction")
            checked += 1
    print(f"PASS: {len(cases)} v0.5 mapped exact fixtures; {checked} interpolation model comparisons")


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

"""Independent exhaustive small finite mathematical tree oracle (Fraction).

Enumerates all root-to-leaf paths and all eligible exact covers. No Rust
implementation calls, application data, path extraction API or infinite limit.
"""
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path


def require(ok, message):
    if not ok:
        raise ValueError(message)


def parse_node(raw):
    kind, cost, *children = raw.split(":")
    require((kind == "L" and not children) or (kind == "F" and len(children) == 2), "node syntax")
    return F(cost), tuple(map(int, children))


def parse_tree(raw):
    return [] if raw == "-" else list(map(parse_node, raw.split(",")))


def qtext(v):
    return f"{v.numerator}/{v.denominator}"


def topology(nodes):
    n = len(nodes)
    if not n:
        return None
    edges = [(i, j) for i, (_, children) in enumerate(nodes) for j in children]
    if any(not (i < j < n) for i, j in edges):
        return None
    # Independent indegree and reachability checks rather than Rust sentinel loop.
    if [sum(j == k for _, j in edges) for k in range(n)] != [0] + [1]*(n-1):
        return None
    depths = {}
    paths = []
    stack = [(0, ())]
    while stack:
        i, parent_path = stack.pop()
        if i in depths:
            return None
        depths[i] = len(parent_path)
        path = parent_path + (i,)
        children = nodes[i][1]
        if children:
            stack.extend((j, path) for j in children)
        else:
            paths.append(path)
    if len(depths) != n:
        return None
    return [depths[i] for i in range(n)], paths


def enumerate_mathematics(nodes, delay):
    checked = topology(nodes)
    require(checked is not None, "tree topology")
    depths, paths = checked
    costs = [v for v, _ in nodes]
    eligible = {i for i, (_, children) in enumerate(nodes) if not children or depths[i] >= delay}
    path_minima = [min(costs[i] for i in p if i in eligible) for p in paths]
    # Enumerate all subsets of eligible nodes, independently of tree recursion.
    # A complete cover meets every path at exactly one node. Every path has an
    # eligible leaf, so there is at least one complete cover.
    choices = sorted(eligible)
    maxima = []
    for mask in range(1, 1 << len(choices)):
        selected = {i for j, i in enumerate(choices) if mask & (1 << j)}
        if all(len(selected.intersection(p)) == 1 for p in paths):
            maxima.append(max(costs[i] for i in selected))
    require(maxima and path_minima, "nonempty finite cover and path sets")
    v = max(path_minima)
    require(v == min(maxima), "enumerated finite value-cover identity")
    return v, maxima, path_minima


def oracle(op, args):
    if op == "node":
        cost, children = parse_node(args[0])
        if not children:
            return "L:" + qtext(cost)
        return "F:" + qtext(cost) + ":" + ":".join(map(str, children))
    nodes = parse_tree(args[0])
    checked = topology(nodes)
    if checked is None:
        return "InvalidDomain"
    if op == "validate":
        return ",".join(map(str, checked[0]))
    delay = int(args[1])
    require(delay >= 0, "delay")
    v, covers, paths = enumerate_mathematics(nodes, delay)
    if op == "value":
        return qtext(v)
    limit = F(args[2])
    cover = any(c <= limit for c in covers)
    high = any(limit < p for p in paths)
    require(cover == (v <= limit) and high == (limit < v) and cover != high, "threshold equivalence")
    if op == "cover":
        return str(cover).lower()
    if op == "high":
        return str(high).lower()
    raise ValueError("unknown operation: " + op)


def run(root, *, check_registry=True):
    cases = {}
    for line in (root/"tests/fixtures/tree.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid, op, args, expected = line.split("\t")
        require(cid not in cases, "duplicate fixture: " + cid)
        actual = oracle(op, args.split(";"))
        require(actual == expected, f"{cid}: {actual} != {expected}")
        cases[cid] = expected
        print(f"REFERENCE_CASE {cid}: PASS")
    require(len(cases) == 50, "v0.7 case inventory changed")
    if check_registry:
        registry = json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
        mapped = {v["id"]: v["expected"] for c in registry["contracts"]
                  for v in c["reference_cases"] if v["state"] == "implemented"
                  and v["reference_path"] == "verification/tree_reference.py"}
        require(cases == mapped, "tree case registry mismatch")
    # Exhaustively enumerate costs on the three small shapes, five delays,
    # and thresholds containing ties. This is a mathematical model check.
    shapes = [((),), ((1, 2), (), ()), ((1, 2), (), (3, 4), (), ())]
    costs = [F(-1), F(0), F(1, 2)]
    limits = [F(-2), *costs, F(1)]
    checked = 0
    for shape in shapes:
        for values in product(costs, repeat=len(shape)):
            nodes = list(zip(values, shape))
            for delay in range(5):
                v, covers, paths = enumerate_mathematics(nodes, delay)
                for limit in limits:
                    c = any(x <= limit for x in covers)
                    h = any(limit < x for x in paths)
                    require(c == (v <= limit) and h == (limit < v) and c != h, "finite model threshold equivalence")
                    checked += 1
    print(f"PASS: {len(cases)} v0.7 mapped exact fixtures; {checked} finite enumerated threshold comparisons")


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

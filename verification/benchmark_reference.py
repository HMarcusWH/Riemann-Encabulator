"""Independent Fraction answers for the fixed, ordinary benchmark examples."""
from fractions import Fraction as F
from pathlib import Path


def require(ok, message):
    if not ok:
        raise ValueError(message)


def qtext(x):
    x = F(x)
    return f"{x.numerator}/{x.denominator}"


def vtext(values):
    return ",".join(map(qtext, values))


def expected():
    a = [[F(1), F(2)], [F(3), F(4)]]
    b = [[F(2), F(0)], [F(1), F(3)]]
    product = [sum(x*y for x, y in zip(row, col)) for row in a for col in zip(*b)]
    x = (F(1), F(-1))
    quadratic = sum(x[i]*a[i][j]*x[j] for i in range(2) for j in range(2))
    coefficients = (F(1), F(-2), F(3))
    def polynomial(t):
        return sum(c*F(t)**i for i, c in enumerate(coefficients))
    require([polynomial(t) for t in (-1, 0, 2)] == [6, 1, 9], "manufactured samples")
    # Uniqueness in degree <= 2 follows from the three distinct nodes.
    matrix = [[F(5), F(2)], [F(2), F(5)]]
    factor = [[F(1), F(1)], [F(1), F(1)]]
    tau = F(3)
    residual_sq = sum((matrix[i][j] - (tau if i == j else 0)
                       - sum(u*v for u, v in zip(factor[i], factor[j])))**2
                      for i in range(2) for j in range(2))
    return {
        "rational_add": ("2 scalars", qtext(F(1, 2)+F(1, 3))),
        "rational_reject": ("2 scalars", "InvalidDomain"),
        "matrix_product": ("2x2", vtext(product)),
        "matrix_quadratic": ("2x2", qtext(quadratic)),
        "polynomial_evaluate": ("degree 2", qtext(polynomial(2))),
        "polynomial_interpolate": ("3 distinct nodes", vtext(coefficients)),
        "certificate": ("2x2 factor", "Certified" if residual_sq < tau*tau else "Inconclusive"),
        "block_assemble": ("four 1x1 blocks", vtext(v for row in a for v in row)),
        "block_extract": ("2x1 from 2x2", vtext(row[1] for row in a)),
        "finite_tree_value": ("3 static nodes", qtext(max(min(2, leaf) for leaf in (1, 3)))),
    }


def run(root):
    found = {}
    for line in (root / "tests/fixtures/benchmark.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        case, dims, result = line.split("\t")
        require(case not in found, "duplicate benchmark case: " + case)
        found[case] = (dims, result)
    require(found == expected(), "benchmark fixture inventory or exact result mismatch")
    print(f"PASS: {len(found)} supplementary benchmark reference cases")
    return found


if __name__ == "__main__":
    run(Path(__file__).resolve().parents[1])

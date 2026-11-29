"""Exact independent fixture oracle for the bounded finite-math foundation.

All comparisons use Python integers or Fraction, not Rust or floating point.
Run through verification/reference.py or execute this module directly.
"""
from fractions import Fraction
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ArithmeticError(message)


def text_q(q):
    return f"{q.numerator}/{q.denominator}"


def qvalues(args):
    require(len(args) % 2 == 0, "odd fraction component count")
    return [Fraction(args[i], args[i+1]) for i in range(0, len(args), 2)]


def joined(values):
    return ",".join(map(str, values))


def matrix(values, n, m):
    require(len(values) == n*m, "matrix shape")
    return [values[i*m:(i+1)*m] for i in range(n)]


def quad(a, x):
    return sum(x[i]*a[i][j]*x[j] for i in range(len(x)) for j in range(len(x)))


def oracle(op, v):
    if op == "error":
        return "dimension mismatch|invalid mathematical domain|arithmetic overflow"
    if op == "verdict":
        return "Certified|Refuted|Inconclusive"
    if op in {"add", "sub", "mul", "square"}:
        return str({"add": lambda: v[0]+v[1], "sub": lambda: v[0]-v[1],
                    "mul": lambda: v[0]*v[1], "square": lambda: v[0]**2}[op]())
    if op == "dot":
        n = v[0]
        require(len(v) == 1+2*n, "dot shape")
        return str(sum(a*b for a, b in zip(v[1:1+n], v[1+n:])))
    if op in {"matrix_view", "matrix_sym"}:
        n, m, *data = v
        a = matrix(data, n, m)
        if op == "matrix_sym":
            return str(n == m and all(a[i][j] == a[j][i] for i in range(n) for j in range(n))).lower()
        return joined([n, m, data[0], data[-1], *a[-1]]) if n and m else joined([n, m, "None", "None", "None"])
    if op == "matrix_quad":
        n = v[0]
        return str(quad(matrix(v[1:1+n*n], n, n), v[1+n*n:]))
    if op == "gram_type":
        return joined(v)
    if op == "gram_det":
        a, b, c = v
        return str(a*c-b*b)
    if op in {"gram_cross", "gram_weighted"}:
        n = v[0]
        require(len(v) == 1+3*n, "Gram shape")
        w, a, b = v[1:1+n], v[1+n:1+2*n], v[1+2*n:]
        cross = sum(i*j*k for i,j,k in zip(w,a,b))
        if op == "gram_cross":
            return str(cross)
        return joined([sum(i*j*j for i,j in zip(w,a)), cross, sum(i*j*j for i,j in zip(w,b))])
    if op in {"energy_square", "energy_positive"}:
        n = v[0]
        require(len(v) == 1+2*n, "energy shape")
        w, a = v[1:1+n], v[1+n:]
        return str(sum(i*(max(j,0) if op == "energy_positive" else j)**2 for i,j in zip(w,a)))
    if op == "cert_factor":
        n, m, tau = v[:3]
        a, r = matrix(v[3:3+n*n],n,n), matrix(v[3+n*n:],n,m)
        require(tau > 0 and n > 0 and all(a[i][j] == a[j][i] for i in range(n) for j in range(n)), "certificate domain")
        fro = sum((a[i][j]-tau*(i==j)-sum(x*y for x,y in zip(r[i],r[j])))**2 for i in range(n) for j in range(n))
        if fro < tau*tau:
            # For these small fixtures independently confirm positive definiteness.
            require(n in (1,2) and a[0][0]>0 and (n==1 or a[0][0]*a[1][1]-a[0][1]**2>0), "Sylvester control")
            return "Certified"
        return "Inconclusive"
    if op == "cert_witness":
        n = v[0]
        x = v[1+n*n:]
        require(len(x)==n and any(x), "nonzero witness")
        return "Refuted" if quad(matrix(v[1:1+n*n],n,n),x) <= 0 else "Inconclusive"
    if op.startswith("rational_"):
        a, *rest = qvalues(v)
        name = op.removeprefix("rational_")
        if name == "repr":
            return text_q(a)
        if name == "neg":
            return text_q(-a)
        b, = rest
        if name == "order":
            return "less" if a < b else "greater" if a > b else "equal"
        return text_q({"add": lambda:a+b, "sub":lambda:a-b, "mul":lambda:a*b, "div":lambda:a/b}[name]())
    if op.startswith("interval_"):
        a,b,*rest = qvalues(v)
        require(a<=b,"interval order")
        name=op.removeprefix("interval_")
        if name=="repr":
            return joined(map(text_q,(a,b)))
        c,d=rest
        require(c<=d,"interval order")
        if name=="add": bounds=(a+c,b+d)
        elif name=="sub": bounds=(a-d,b-c)
        elif name=="mul":
            products=[x*y for x in (a,b) for y in (c,d)]
            bounds=(min(products),max(products))
        elif name=="div":
            require(not c<=0<=d,"division domain")
            quotients=[x/y for x in (a,b) for y in (c,d)]
            bounds=(min(quotients),max(quotients))
        else: raise ValueError(op)
        return joined(map(text_q,bounds))
    raise ValueError("unknown fixture operation: "+op)


def run(root):
    cases={}
    for line in (root/"tests/fixtures/foundation.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        cid,op,args,expected=line.split("\t")
        require(cid not in cases,"duplicate case: "+cid)
        actual=oracle(op,[int(v) for v in args.split(",")] if args else [])
        require(actual==expected,f"{cid}: {actual} != {expected}")
        cases[cid]=expected
        print(f"REFERENCE_CASE {cid}: PASS")
    # Check the authored case registry is exactly the set just exercised.
    import json
    data=json.loads((root/"verification/module_contracts.json").read_text(encoding="utf-8"))
    mapped={r["id"]:r["expected"] for c in data["contracts"] for r in c["reference_cases"] if r["state"]=="implemented" and r["reference_path"]=="verification/foundation_reference.py"}
    require(cases==mapped,"reference inventory/expected mismatch")
    # Representation-bound model, distinct from execution of the Rust arithmetic.
    extrema=[-(2**63),-(2**63)+1,-9,-1,0,1,9,2**63-2,2**63-1]
    vals=sorted({Fraction(n,d) for n in extrema for d in [1,2,3,2**63-1]})
    checked=0
    for a in vals:
        for b in vals:
            x,y,z,w=a.numerator,a.denominator,b.numerator,b.denominator
            for v in [x*w+z*y,x*w-z*y,x*z,y*w]:
                require(-(2**127)<=v<2**127,"i128 representation bound")
            require((a<b)==(x*w<z*y),"exact order model")
            checked+=1
    print(f"PASS: {len(cases)} mapped exact fixtures; {checked} rational representation-model pairs")


if __name__=="__main__":
    run(Path(__file__).resolve().parents[1])

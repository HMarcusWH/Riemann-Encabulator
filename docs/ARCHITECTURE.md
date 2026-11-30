# Architecture — bounded finite mathematics and REKG-Lite

[Documentation home](README.md) · [Contributor guide](../CONTRIBUTING.md) · [Qualification](COMPLETE_QUALIFICATION.md)

## Runtime library

The single Rust library crate has 14 core source files. Twelve modules are public; lib.rs is the facade and error.rs defines the private module whose Error type is re-exported at the crate root.

| Layer | Modules | Responsibilities |
| --- | --- | --- |
| Representation | numeric, rational, interval, matrix | Checked scalar arithmetic, canonical exact values, scalar bounds, borrowed finite matrix views |
| Finite algebra | gram, energy, polynomial, basis | Weighted forms, polynomial expressions and coefficient-space constraints |
| Exact verification | certificate, block, schur | Supplied-data positivity and nonpositive witnesses, block copies, supplied matrix identities |
| Finite discrete mathematics | tree | Flat topology, delay, scalar recurrence and threshold predicates |
| Facade and errors | lib.rs, error.rs | Public imports, Result/Option/verdict boundaries |

The core has zero external Rust dependencies, no_std, forbidden unsafe code and no required heap allocation. Input views borrow caller-owned data; mutable output and scratch are supplied explicitly. See [API](API.md), [numerics](NUMERICS.md) and [errors and resources](guide/08-errors-and-resources.md). The library does not contain a Lean runtime, Python process, network access, generalized solver or full RH research engine.

## Host-only tooling

REKG-Lite is the structural traceability view specified by the immutable [audited build plan](BUILD_PLAN.md). Its registries bind source declarations, operation contracts, controls, API items and review gates. The validator reads tracked identities, not a compiler call graph. A DIRECT source anchor is mathematical correspondence, not formal verification of Rust.

From a clean development checkout with Python 3.12 or newer:

```sh
python3 -B verification/check_graph.py validate
python3 -B verification/check_graph.py build --out target/traceability
python3 -B verification/check_graph.py trace ctr:CERT-INT-PD-001
python3 -B verification/check_graph.py impact src/certificate.rs
python3 -B verification/check_graph.py status --out target/traceability
python3 -B verification/test_graph.py
```

Generated output is ignored under target/. Structural graph, primary run evidence, actual ZIP reconciliation, compiler inspection, external consumer replay, documentation recipe execution and clean reproduction are distinct checks. The final technical reporter joins completed preceding job outcomes without self-attestation. See [complete qualification](COMPLETE_QUALIFICATION.md).

The graph assumes a trusted local working directory without concurrent malicious filesystem changes. It rejects unsafe paths, symlinks and tracked output, with writer locks and atomic replacement. If a stale lock remains after a crash, confirm the absence of a writer before removing it and rebuilding. A structurally valid claimed receipt remains unauthenticated offline. Do not equate graph validity with independent review or release admission.

## Distribution boundary

The consumer crate ships source, examples, tests/fixtures, consumer documentation and notices. Host scripts, registries, build plans, historical review records and workflows remain in the development repository. Frozen proof and source files remain available by immutable links. See [consumer package policy](COMPLETE_QUALIFICATION.md) and [development history](HISTORY.md).

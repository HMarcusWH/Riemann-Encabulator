# Riemann Encabulator

A small Rust library for checked finite mathematics and exact-data certificate verification, inspired by the mathematical reuse work in [Zeta23](https://github.com/HMarcusWH/zeta-23-lean).

**Status: bootstrap, pre-release.** The initial API uses bounded integer arithmetic only. No claims of formal verification of Rust, floating-point certification, signal-processing performance, or general analytic theorem transfer are made.

- No external Rust crate dependencies.
- `#![no_std]` and `#![forbid(unsafe_code)]`.
- Borrowed matrix and vector inputs, no required heap allocation.
- Checked integer arithmetic and explicit error returns.
- Separate certificate success, refutation, and inconclusive outcomes.

## Development build plan

**[Source-anchored BUILD PLAN v1.3 — REKG-Lite (audited)](docs/BUILD_PLAN.md)** is the implementation specification for the remaining development. It includes the pinned RH paper and Lean declaration crosswalk, numerical contracts, dependency-ordered PR roadmap, traceability graph schema, CI acceptance gates, and audit ledger. It describes planned work, not completed implementation or release qualification. Its dated source and CI observations are historical snapshots.

## Quick start

From a checkout with the pinned Rust toolchain available:

```sh
cargo test --offline --locked
cargo run --offline --locked --example matrix_certification
python3 verification/reference.py
```

The example checks a supplied exact integer factor for a small symmetric positive-definite matrix. This does not compute a factor or establish a property of a measured or approximated matrix.

## Scope

| Module | Implemented |
| --- | --- |
| numeric | Checked integer operations and dot products |
| matrix | Validated borrowed matrix views, exact quadratic forms |
| gram | Finite weighted bilinear sums and 2-by-2 Gram matrices |
| energy | Finite weighted square and positive-part sums |
| certificate | Exact shifted-factor and nonpositive-witness checks |

The library is independent of Lean at runtime and does not require any particular conclusion about the Riemann hypothesis.

Read [SPEC](docs/SPEC.md), [NUMERICS](docs/NUMERICS.md), [PROVENANCE](docs/PROVENANCE.md) and [LIMITATIONS](docs/LIMITATIONS.md) before interpreting a result. See [the roadmap](docs/ROADMAP.md) for the explicit qualification gates.

Apache-2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE). Crates.io publication is disabled pending release review.

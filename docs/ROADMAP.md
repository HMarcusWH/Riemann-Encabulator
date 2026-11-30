# Roadmap and release gates

0.1: establish the bounded exact finite-algebra core, review source provenance, run current-head tests and compile on named targets. Do not publish until the qualification record is complete.

0.2 candidate: bounded reduced rational numbers and closed rational intervals for ordinary scientific mathematics. Require current-head CI, independent fixture checks and review of representation and containment contracts. This does not extend the integer certificate API.

0.3+: review additional generic algebraic results individually. A source-specific or noncomputable theorem is not an executable algorithm. Use explicit assumptions, independently stated target contracts, small exact fixtures and numerical bounds where needed.

1.0: only after API review, licensing review, dependency and allocation checks, error-path tests, independent reproduction, documented supported targets, and reproducible mathematical benchmarks.

No military-specific integration, operational signal-processing demonstrations, or institutional deployment requirements are part of this bootstrap.

## Foundation hardening sequence

PR #1 and #2 are merged; the official technical demonstration occupied PR #3. The next implementation increment is foundation hardening (actual PR #4), implementing H01–H11 and G01–G07 from the immutable audited [BUILD_PLAN v1.3](BUILD_PLAN.md). See [FOUNDATION_QUALIFICATION](FOUNDATION_QUALIFICATION.md) for the exact candidate gates and [ARCHITECTURE](ARCHITECTURE.md) for REKG-Lite. Historical CI observations and indicative PR numbers in the plan remain historical, not current execution receipts. Extended finite algebra follows only after the foundation is reviewed and qualified on its actual integrated identity. Publication remains disabled.

## Extended finite algebra increment (actual PR #5)

Foundation PR #4 merged at 27bbd59803b616cfb75a9c8dcfd167d427c41b90, with all six jobs in [PR run 46291598685](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46291598685) and [post-merge run 46296776433](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46296776433) successful at inspection. The latter is the integrated commit's own automated evidence, not an independent release review. The v0.3 source candidate follows the audited plan's extended finite algebra milestone; its [operation contracts](../verification/soundness/extended_algebra.md) and [reference fixtures](../tests/fixtures/extended_algebra.tsv) require fresh candidate and integrated-tree qualification. The subsequent increment adds exact rational mathematical certificates only after this candidate is reviewed and qualified. `publish = false` remains in force.

## Exact rational certificate increment (actual PR #6)

The v0.3 increment merged at `c467540d514cae430cf913678fd3f6464fa81185`, with all six jobs successful in [PR run 46299273873](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46299273873). The separate [post-merge run 46300651646](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46300651646) remained outstanding at inspection; complete that integrated qualification before admitting the successor. The v0.4 source candidate adds exact rational certificate operations using the same pinned finite soundness theorem and the explicitly narrower symmetric nonempty matrix domain. See [rational certificate contracts](../verification/soundness/rational_certificates.md) and [shared cases](../tests/fixtures/rational_certificates.tsv). Interval-valued certificates and persisted record formats remain deferred; neither is required for the v0.4 target. The next planned increment is ordinary polynomial mathematics and constrained approximation, after current candidate and integrated-tree acceptance. Publication remains disabled.

## Ordinary polynomial increment (actual PR #7)

The v0.4 increment merged at `a562f2ffc64955018d70b44dcef7547dc57223e1` after all six jobs in [PR run 46302069701](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46302069701) succeeded. The separate [post-merge run 46309043517](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46309043517) remained outstanding at inspection; complete that integrated qualification before admitting the successor. The v0.5 source candidate activates ordinary polynomial arithmetic and exact algebraic constraints, including distinct-node interpolation, with the induced coefficient metric explicitly retained. See [operation contracts](../verification/soundness/polynomial.md) and [shared cases](../tests/fixtures/polynomial.tsv). The planned IDs for polynomial evaluation and constraint checking are retained through their implemented-state transition. Source-specific Fourier operators, analytic-germ computation, general constrained optimization and approximation-error theorems remain excluded. The next increment is ordinary abstract block-matrix mathematics, after candidate and integrated qualification. Publication remains disabled.

## Abstract block-matrix increment (actual PR #8)

The v0.5 increment merged at `c7b48e7801ec0b963afd4d12f2b52555c93c66d2` after all six jobs in [PR run 46313200610](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46313200610) succeeded. The separate [post-merge run 46316364374](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46316364374) remained outstanding at inspection; complete that integrated qualification before admitting the successor. The v0.6 candidate activates ordinary block assembly and extraction and supplied finite identity verification. See [operation contracts](../verification/soundness/block_schur.md) and [shared cases](../tests/fixtures/block_schur.tsv). The original planned block and response IDs are retained through their lifecycle transition. Solvers, source-specific operators and analytic theorem transfer remain excluded. The next planned increment is finite discrete mathematics, after current candidate and integrated-tree acceptance. Publication remains disabled.

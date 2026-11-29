# Roadmap and release gates

0.1: establish the bounded exact finite-algebra core, review source provenance, run current-head tests and compile on named targets. Do not publish until the qualification record is complete.

0.2 candidate: bounded reduced rational numbers and closed rational intervals for ordinary scientific mathematics. Require current-head CI, independent fixture checks and review of representation and containment contracts. This does not extend the integer certificate API.

0.3+: review additional generic algebraic results individually. A source-specific or noncomputable theorem is not an executable algorithm. Use explicit assumptions, independently stated target contracts, small exact fixtures and numerical bounds where needed.

1.0: only after API review, licensing review, dependency and allocation checks, error-path tests, independent reproduction, documented supported targets, and reproducible mathematical benchmarks.

No military-specific integration, operational signal-processing demonstrations, or institutional deployment requirements are part of this bootstrap.

## Foundation hardening sequence

PR #1 and #2 are merged; the official technical demonstration occupied PR #3. The next implementation increment is foundation hardening (actual PR #4), implementing H01–H11 and G01–G07 from the immutable audited [BUILD_PLAN v1.3](BUILD_PLAN.md). See [FOUNDATION_QUALIFICATION](FOUNDATION_QUALIFICATION.md) for the exact candidate gates and [ARCHITECTURE](ARCHITECTURE.md) for REKG-Lite. Historical CI observations and indicative PR numbers in the plan remain historical, not current execution receipts. Extended finite algebra follows only after the foundation is reviewed and qualified on its actual integrated identity. Publication remains disabled.

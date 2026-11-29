# Limitations

- Pre-release only; no stable public API or released crate.
- Bounded exact integer and rational arithmetic, not arbitrary-precision, arbitrary real or complex arithmetic.
- Exact rational intervals only; no floating-point rounding, interval matrix certificate, discretization, continuous-integral or sampled-data guarantees.
- No automated factor generation, general eigensolver, analytic-germ evaluation or singular operator solver.
- No generalization of source-specific number-theory theorems is asserted.
- A theorem about exact mathematical objects does not automatically verify a Rust implementation.
- No performance, hardware or application-specific certification claims.

A later extension must identify its mathematical domain and independent validation requirements before implementation. A release requires completed review and actual current-commit CI evidence.

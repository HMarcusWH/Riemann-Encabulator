# Numerical contract

The core has no floating-point operations, approximate elementary functions, rounding modes or implicit conversion from measured data. It uses i64 inputs and checked i128 intermediates, with explicit overflow errors. It does not implement arbitrary-precision arithmetic.

The proof of the abstract shifted-factor criterion is separate from the Rust representation argument. Successful checked arithmetic evaluates exact integer expressions. Rust's checked operations detect representational overflow. Matrix shape checks guard all indexing arithmetic. Exact integer and rational inputs are the stated mathematical objects, not unverified enclosures of different real objects.

The rational and interval extension uses exact integer arithmetic only. Rational normalization computes the greatest common divisor of the unsigned numerator magnitude and positive denominator, so the most negative signed integer is supported without an overflowing absolute value. Intermediate operations use checked i128 arithmetic and the reduced result is range-checked before narrowing. Exact rational cross products fit in i128 for all stored pairs. Interval endpoint operations have no rounding error when they succeed; they may reject an unrepresentable endpoint rather than widen it. The real containment argument is recorded in SPEC. No claim extends to future floating-point modules; those require a separately reviewed rounding and containment contract. Cross-target compilation alone does not establish formal implementation correctness.

Algorithmic repeatability follows the fixed integer expressions and iteration order for supported inputs. Hosted tests and bare-metal compile checks provide separate, limited evidence. A compile check does not certify behavior on actual hardware.

## Foundation hardening review

The bounded representations and existing mathematical APIs are unchanged. The operation-level [soundness argument](../verification/soundness/core.md) specifies each domain, resource bound and error behavior. In particular, the point-interval quotient `[MIN,MIN]/[MIN,MIN]` can return `Overflow` because its reciprocal has an unrepresentable positive denominator, even though scalar rational `MIN/MIN` equals one. The limitation is intentionally retained and regression-tested. The shared fixtures are exact input objects; a successful interval operation does not establish containment of a measured source.

## Extended finite algebra

The v0.3 candidate does not change the scalar Rational representation or the interval reciprocal limitation. New compound rational operations reduce and narrow each intermediate. Consequently a mathematically representable final sum, matrix product, Gram determinant or signed expansion may still fail with Overflow. Different exact evaluation orders may have different representability. The logical matrix transpose preserves the represented values, not an unconditional overflow-equivalence property of alternate traversal orders. No float or arbitrary precision is introduced. Caller-owned matrix product output is unchanged after validation errors; any arithmetic failure invalidates the entire output. All new finite sums and matrix routines require O(1) auxiliary storage. See the [extended algebra contracts](../verification/soundness/extended_algebra.md).

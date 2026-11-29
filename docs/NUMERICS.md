# Numerical contract

The initial implementation has no floating-point operations, approximate elementary functions, rounding modes or implicit conversion from measured data. It uses i64 inputs and checked i128 intermediates, with explicit overflow errors. It does not implement arbitrary-precision arithmetic.

The proof of the abstract shifted-factor criterion is separate from the Rust representation argument. Successful checked arithmetic evaluates exact integer expressions. Rust's checked operations detect representational overflow. Matrix shape checks guard all indexing arithmetic. Exact integer inputs are the stated mathematical objects, not unverified enclosures of different real objects.

No claim about exact arithmetic extends to future floating-point or interval modules. Those require a separately reviewed representation, rounding and containment contract, plus independent fixtures and negative controls. Cross-target compilation alone does not establish formal implementation correctness.

Algorithmic repeatability follows the fixed integer expressions and iteration order for supported inputs. Hosted tests and bare-metal compile checks provide separate, limited evidence. A compile check does not certify behavior on actual hardware.

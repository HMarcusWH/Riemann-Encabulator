# Finite mathematical specification

The original finite-algebra and certificate inputs are exact signed 64-bit integers, embedded into the integers and reals. Intermediate arithmetic uses checked signed 128-bit integers. Returning an overflow error is permitted even when an alternate evaluation order could represent a final result.

Matrices are rectangular, row-major, and have precisely rows * cols entries. Dimension multiplication is checked. Empty matrices are representable, but strict-positive-definiteness checks reject zero-dimensional matrices. A factor with n rows and zero columns represents the zero Gram matrix.

For matching arrays, the weighted inner product is sum_i w_i a_i b_i. The Gram matrix has entries AA, AB, BB from the corresponding weighted sums. Its determinant is AA*BB-AB^2. Signed weights are admitted; the nonnegative determinant theorem requires nonnegative weights. Empty sums are zero.

The finite positive-square sum is sum_i w_i max(x_i,0)^2. Signed weights are permitted. This is not a quadrature estimate or an integral certificate.

## Exact-data strict positivity

The accepted matrix A is nonempty, square and exactly symmetric. For R with the same row count and tau > 0, let D = A - tau I - R R^T. If the exact sum of squared entries of D is strictly less than tau^2, the Cauchy-Schwarz inequality gives |x^T D x| <= ||D||_F ||x||^2 for every real x. Hence x^T A x >= (tau-||D||_F)||x||^2 > 0 for nonzero x. This is the shifted-factor criterion in the pinned Lean reference.

A nonzero supplied vector with x^T A x <= 0 refutes strict positive definiteness. This does not necessarily refute positive semidefiniteness. A failed positive-factor inequality is inconclusive. A positive energy at one supplied vector is also inconclusive.

No factorization, optimization or search is provided. The checker applies only to its exact input matrix. All mathematical domain failures and arithmetic overflows return errors, never a verdict.

## Bounded exact fractions

A rational value stores a signed i64 numerator and a strictly positive i64 denominator, reduced to coprime form. Zero is represented by 0/1. A public constructor rejects nonpositive denominators. Arithmetic uses i128 intermediates; a reduced result outside the i64 representation returns Overflow. Division by zero returns InvalidDomain. Ordering compares exact cross products, not numerator/denominator lexicographic order. Conversion from a signed integer is exact. There is no conversion from floating-point values.

## Closed rational intervals

An interval is the closed real interval [a,b] with reduced rational endpoints a <= b. Invalid order is rejected. Addition, subtraction, multiplication and division return an interval whose bounds are exact rational operations, or an explicit error if an intermediate is unrepresentable. The product uses the minimum and maximum of the four endpoint products. Division rejects any denominator interval containing zero, including a zero endpoint. Otherwise its reciprocal interval reverses the reciprocal endpoint order; multiplication supplies the quotient enclosure. These operations bound all values of the corresponding independent real operands in the input intervals. They make no assumption about the independence of measured quantities or exact tightness for repeated correlated operands.

No floating-point rounding, automatic measurement enclosure, interval matrix certificate or asymptotic theorem is implemented.

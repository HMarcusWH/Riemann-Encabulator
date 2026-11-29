# Bootstrap mathematical specification

Inputs are exact signed 64-bit integers, embedded into the integers and reals. Intermediate arithmetic uses checked signed 128-bit integers. Returning an overflow error is permitted even when an alternate evaluation order could represent a final result.

Matrices are rectangular, row-major, and have precisely rows * cols entries. Dimension multiplication is checked. Empty matrices are representable, but strict-positive-definiteness checks reject zero-dimensional matrices. A factor with n rows and zero columns represents the zero Gram matrix.

For matching arrays, the weighted inner product is sum_i w_i a_i b_i. The Gram matrix has entries AA, AB, BB from the corresponding weighted sums. Its determinant is AA*BB-AB^2. Signed weights are admitted; the nonnegative determinant theorem requires nonnegative weights. Empty sums are zero.

The finite positive-square sum is sum_i w_i max(x_i,0)^2. Signed weights are permitted. This is not a quadrature estimate or an integral certificate.

## Exact-data strict positivity

The accepted matrix A is nonempty, square and exactly symmetric. For R with the same row count and tau > 0, let D = A - tau I - R R^T. If the exact sum of squared entries of D is strictly less than tau^2, the Cauchy-Schwarz inequality gives |x^T D x| <= ||D||_F ||x||^2 for every real x. Hence x^T A x >= (tau-||D||_F)||x||^2 > 0 for nonzero x. This is the shifted-factor criterion in the pinned Lean reference.

A nonzero supplied vector with x^T A x <= 0 refutes strict positive definiteness. This does not necessarily refute positive semidefiniteness. A failed positive-factor inequality is inconclusive. A positive energy at one supplied vector is also inconclusive.

No factorization, optimization or search is provided. The checker applies only to its exact input matrix. All mathematical domain failures and arithmetic overflows return errors, never a verdict.

# API and resource inventory (v0.9 candidate)

This source-level audit covers the 14 tracked core modules and 63 implemented contracts at the reviewed v0.7 source basis, with a documentation-only crate-root update. The [machine-readable API inventory](../verification/api_inventory.json) pins exact reviewed core file bytes and lists 161 source-authored items, including module exports, the crate-root Error re-export, explicit functions/methods/constants, public fields and enum variants, and declared/derived trait implementations. Trait labels describe implementations rather than Rust path syntax. The [census checker](../verification/check_api.py) reconciles declarations and ownership with the operation registry; any changed source byte requires a new review. This is a conservative source-layout check, not a Rust compiler parser or a proof of complete compiler-generated API. Blanket and automatic traits, layout, ABI, debug text and hash digests are not separately stable wire contracts.

## Grouped type contracts

The original representation contracts already explicitly cover constructors, accessors, fields and relevant traits. No extra mathematical contract is introduced solely to split those members into individual census rows. Independent review must check their complete coverage.

| Contract | Mapped type and grouped declarations |
| --- | --- |
| `ctr:ERROR-TYPE` | `(type)`, `[Clone]`, `[Copy]`, `[core::error::Error]`, `[core::fmt::Display]`, `[Debug]`, `[Eq]`, `[PartialEq]`, `DimensionMismatch`, `InvalidDomain`, `Overflow` |
| `ctr:VERDICT-TYPE` | `(type)`, `[Clone]`, `[Copy]`, `[Debug]`, `[Eq]`, `[PartialEq]`, `Certified`, `Inconclusive`, `Refuted` |
| `ctr:MATRIX-VIEW` | `cols`, `get`, `new`, `row`, `rows`, `(type)`, `[Clone]`, `[Copy]`, `[Debug]` |
| `ctr:GRAM-TYPE` | `aa`, `ab`, `bb`, `(type)`, `[Clone]`, `[Copy]`, `[Debug]`, `[Eq]`, `[PartialEq]` |
| `ctr:RATIONAL-TYPE` | `ONE`, `ZERO`, `denominator`, `from_integer`, `new`, `numerator`, `(type)`, `[Clone]`, `[Copy]`, `[core::fmt::Display]`, `[Debug]`, `[Eq]`, `[Hash]`, `[Ord]`, `[PartialEq]`, `[PartialOrd]` |
| `ctr:INTERVAL-TYPE` | `contains`, `lower`, `new`, `point`, `upper`, `(type)`, `[Clone]`, `[Copy]`, `[Debug]`, `[Eq]`, `[PartialEq]` |
| `ctr:RAT-MATRIX-VIEW` | `cols`, `get`, `new`, `rows`, `transpose`, `(type)`, `[Clone]`, `[Copy]`, `[Debug]` |
| `ctr:RAT-GRAM-TYPE` | `aa`, `ab`, `bb`, `(type)`, `[Clone]`, `[Copy]`, `[Debug]`, `[Eq]`, `[PartialEq]` |
| `ctr:TREE-NODE` | `(type)`, `Fork::cost`, `Fork::left`, `Fork::right`, `[Clone]`, `[Copy]`, `[Debug]`, `[Eq]`, `[PartialEq]`, `Fork`, `Leaf` |

## Resource and error review

The operation-level resource statements below are retained from the existing audited contract registry; they are the intended bounds to review, not newly measured stack high-water marks or independent certification. Fixed-width integer work and bounded rational normalization have their distinct costs. No source algorithm is changed. In particular output and scratch belong to the caller, and O(1) additional storage does not mean O(1) total storage. Rust safe borrowing prevents caller aliasing through these APIs. Debug formatting and host example allocations are not core workspace guarantees.

| Module | Resource and mutation summary |
| --- | --- |
| `lib`, `error` | Facade, fixed-size error labels; formatting writes to the supplied formatter. |
| `numeric` | Checked scalar operations; linear dot products with constant extra storage. |
| `rational` | Fixed-width reduced representation; Euclidean normalization steps depend on component magnitudes. |
| `interval` | Fixed number of checked rational endpoint operations; no output buffer. |
| `matrix` | Borrowed views; exact shape validation; matrix product uses caller output, which is invalidated by arithmetic failure. |
| `gram`, `energy` | Finite checked sums; ordered minors quadratic in length, other sums linear; immutable inputs. |
| `certificate` | Supplied exact inputs; quadratic or factor-size-dependent checks; no factor generation. |
| `polynomial` | Scans, finite coefficient operations and interpolation; caller output and explicit scratch; check each intermediate. |
| `basis` | Exact supplied constraints and coefficient-image norm; immutable inputs, no solver. |
| `block` | Linear in copied output size; validate before copying. |
| `schur` | Full supplied finite equalities; no materialized inverse or product, and false does not hide a later error. |
| `tree` | Linear in validated node count; explicit depth/value arrays and constant additional stack depth; no delay-sized workspace. |

## Operation contracts

The table is a review index for the existing mathematical claims. Read the complete linked contract for domain, error precedence, exact order of arithmetic and source correspondence. The machine-readable registries retain the full text and fixtures; no table cell replaces an operation contract.

| Contract / public symbol | Resource contract | Errors |
| --- | --- | --- |
| [ctr:ERROR-TYPE](../verification/soundness/core.md)<br>`Error` | O(1) fixed-width operations and storage; no allocation. | No error from enum construction or equality; formatting may return fmt::Error. |
| [ctr:VERDICT-TYPE](../verification/soundness/core.md)<br>`certificate::Verdict` | O(1) fixed-width operations and storage; no allocation. | No failure from construction or equality. |
| [ctr:NUM-ADD](../verification/soundness/core.md)<br>`numeric::add` | O(1) fixed-width operations and storage; no allocation. | Overflow if operation cannot be represented. |
| [ctr:NUM-SUB](../verification/soundness/core.md)<br>`numeric::sub` | O(1) fixed-width operations and storage; no allocation. | Overflow if operation cannot be represented. |
| [ctr:NUM-MUL](../verification/soundness/core.md)<br>`numeric::mul` | O(1) fixed-width operations and storage; no allocation. | Overflow if operation cannot be represented. |
| [ctr:NUM-SQUARE](../verification/soundness/core.md)<br>`numeric::square` | O(1) fixed-width operations and storage; no allocation. | Overflow if operation cannot be represented. |
| [ctr:NUM-DOT](../verification/soundness/core.md)<br>`numeric::dot` | O(n) checked operations, O(1) auxiliary storage, no allocation. | DimensionMismatch or Overflow. |
| [ctr:MATRIX-VIEW](../verification/soundness/core.md)<br>`matrix::Matrix` | O(1) fixed-width operations and storage; no allocation. | DimensionMismatch, Overflow; accessors return Option. |
| [ctr:MATRIX-SYMMETRY](../verification/soundness/core.md)<br>`matrix::Matrix::is_symmetric` | O(n^2) comparisons for n-by-n square, O(1) storage. | No error; false for nonsquare. |
| [ctr:MATRIX-QUAD](../verification/soundness/core.md)<br>`matrix::Matrix::quadratic` | O(n^2) arithmetic, O(1) auxiliary storage. | DimensionMismatch or Overflow. |
| [ctr:GRAM-TYPE](../verification/soundness/core.md)<br>`gram::Gram2` | O(1) fixed-width operations and storage; no allocation. | No error for construction/access. |
| [ctr:GRAM-DET](../verification/soundness/core.md)<br>`gram::Gram2::determinant` | O(1) fixed-width operations and storage; no allocation. | Overflow may occur before cancellation. |
| [ctr:GRAM-CROSS](../verification/soundness/core.md)<br>`gram::weighted_inner_product` | O(n) checked operations, O(1) auxiliary storage, no allocation. | DimensionMismatch or Overflow. |
| [ctr:GRAM-WEIGHTED](../verification/soundness/core.md)<br>`gram::weighted_gram` | O(n) checked operations, O(1) auxiliary storage, no allocation. | DimensionMismatch or Overflow. |
| [ctr:ENERGY-SQUARE](../verification/soundness/core.md)<br>`energy::weighted_square_sum` | O(n) checked operations, O(1) auxiliary storage, no allocation. | DimensionMismatch or Overflow. |
| [ctr:ENERGY-POSITIVE](../verification/soundness/core.md)<br>`energy::weighted_positive_square_sum` | O(n) checked operations, O(1) auxiliary storage, no allocation. | DimensionMismatch or Overflow. |
| [ctr:CERT-INT-PD-001](../verification/soundness/core.md)<br>`certificate::verify_positive_factor` | O(n^2(m+1)) arithmetic and O(1) auxiliary storage for n-by-m factor. | DimensionMismatch, InvalidDomain, Overflow. |
| [ctr:CERT-INT-WITNESS](../verification/soundness/core.md)<br>`certificate::verify_nonpositive_witness` | O(n^2) arithmetic, O(1) auxiliary storage. | DimensionMismatch, InvalidDomain, Overflow. |
| [ctr:RATIONAL-TYPE](../verification/soundness/core.md)<br>`rational::Rational` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | InvalidDomain for nonpositive denominator; no invalid stored state; formatting may return fmt::Error. |
| [ctr:RATIONAL-ADD](../verification/soundness/core.md)<br>`rational::Rational::checked_add` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | Overflow on unrepresentable result. |
| [ctr:RATIONAL-SUB](../verification/soundness/core.md)<br>`rational::Rational::checked_sub` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | Overflow on unrepresentable result. |
| [ctr:RATIONAL-MUL](../verification/soundness/core.md)<br>`rational::Rational::checked_mul` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | Overflow on unrepresentable result. |
| [ctr:RATIONAL-DIV](../verification/soundness/core.md)<br>`rational::Rational::checked_div` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | Overflow on unrepresentable result; InvalidDomain for zero divisor. |
| [ctr:RATIONAL-NEG](../verification/soundness/core.md)<br>`rational::Rational::checked_neg` | O(log B) Euclidean normalization steps for component magnitude B, fixed-width storage; no allocation. | Overflow on unrepresentable result. |
| [ctr:INTERVAL-TYPE](../verification/soundness/core.md)<br>`interval::Interval` | Constant number of bounded rational operations; fixed-width storage; no allocation. | InvalidDomain for reversed endpoints. |
| [ctr:INTERVAL-ADD](../verification/soundness/core.md)<br>`interval::Interval::checked_add` | Constant number of bounded rational operations; fixed-width storage; no allocation. | Overflow on unrepresentable endpoint or intermediate. |
| [ctr:INTERVAL-SUB](../verification/soundness/core.md)<br>`interval::Interval::checked_sub` | Constant number of bounded rational operations; fixed-width storage; no allocation. | Overflow on unrepresentable endpoint or intermediate. |
| [ctr:INTERVAL-MUL](../verification/soundness/core.md)<br>`interval::Interval::checked_mul` | Constant number of bounded rational operations; fixed-width storage; no allocation. | Overflow on unrepresentable endpoint or intermediate. |
| [ctr:INTERVAL-DIV](../verification/soundness/core.md)<br>`interval::Interval::checked_div` | Constant number of bounded rational operations; fixed-width storage; no allocation. | Overflow on unrepresentable endpoint or intermediate; InvalidDomain if divisor contains zero. |
| [ctr:PLANNED-POLYNOMIAL](../verification/soundness/polynomial.md)<br>`polynomial::evaluate` | O(input length) checked operations; O(1) auxiliary storage. | Overflow. |
| [ctr:PLANNED-BASIS](../verification/soundness/polynomial.md)<br>`basis::check_polynomial_constraints` | Sum of derivative evaluation costs plus linear constraint overhead; O(1) auxiliary storage. | DimensionMismatch or Overflow; false is not an arithmetic error. |
| [ctr:PLANNED-BLOCK](../verification/soundness/block_schur.md)<br>`block::assemble` | O(1+output size) operations; O(1) auxiliary storage. | DimensionMismatch or Overflow. All shape checks precede writes. |
| [ctr:PLANNED-SCHUR](../verification/soundness/block_schur.md)<br>`schur::check_response` | O(1+m*p*(n+1)) checked operations; O(1) storage; empty result constant. | DimensionMismatch or Overflow; no early false masking later arithmetic failure. |
| [ctr:PLANNED-TREE](../verification/soundness/tree.md)<br>`tree::value` | O(n) work, n usize plus n Rational workspace entries, O(1) additional storage; constant stack, independent of delay. | DimensionMismatch, InvalidDomain or checked depth Overflow; no cost arithmetic overflow. |
| [ctr:RAT-DOT](../verification/soundness/extended_algebra.md)<br>`numeric::rational_dot` | O(n) checked operations, O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-MATRIX-VIEW](../verification/soundness/extended_algebra.md)<br>`matrix::RationalMatrix` | O(1) fixed-width operations and auxiliary storage. No heap allocation. | DimensionMismatch, Overflow for constructor; out-of-bounds get returns None. |
| [ctr:RAT-MATRIX-SYM](../verification/soundness/extended_algebra.md)<br>`matrix::RationalMatrix::is_symmetric` | O(n^2) comparisons for square, O(1) otherwise; O(1) auxiliary storage. No heap allocation. | Infallible boolean on validated view. |
| [ctr:RAT-MATRIX-QUAD](../verification/soundness/extended_algebra.md)<br>`matrix::RationalMatrix::quadratic` | O(n^2) checked operations and O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-MATRIX-MUL](../verification/soundness/extended_algebra.md)<br>`matrix::RationalMatrix::mul_into` | O(m*n*k + m*n) checked operations, O(1) auxiliary storage; empty output O(1). No heap allocation. | DimensionMismatch, Overflow; validation before writes. |
| [ctr:RAT-GRAM-TYPE](../verification/soundness/extended_algebra.md)<br>`gram::RationalGram2` | O(1) storage and access. No heap allocation. | No arithmetic errors for storing represented fields. |
| [ctr:RAT-GRAM-DET](../verification/soundness/extended_algebra.md)<br>`gram::RationalGram2::determinant` | O(1) checked operations and auxiliary storage. No heap allocation. | Overflow. |
| [ctr:RAT-GRAM-CROSS](../verification/soundness/extended_algebra.md)<br>`gram::rational_weighted_inner_product` | O(n) checked operations, O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-GRAM-WEIGHTED](../verification/soundness/extended_algebra.md)<br>`gram::rational_weighted_gram` | O(n) checked operations, three passes, O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-GRAM-MINORS](../verification/soundness/extended_algebra.md)<br>`gram::rational_ordered_minors` | O(n^2) checked operations, O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-GRAM-NONNEG](../verification/soundness/extended_algebra.md)<br>`gram::rational_nonnegative_gram_determinant` | O(n) checked operations and O(1) auxiliary storage. No heap allocation. | DimensionMismatch before InvalidDomain for a negative weight; Overflow after validation. |
| [ctr:RAT-ENERGY-SQUARE](../verification/soundness/extended_algebra.md)<br>`energy::rational_weighted_square_sum` | O(n) checked operations and O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-ENERGY-POSITIVE](../verification/soundness/extended_algebra.md)<br>`energy::rational_weighted_positive_square_sum` | O(n) checked operations and O(1) auxiliary storage. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:RAT-ENERGY-SIGNED](../verification/soundness/extended_algebra.md)<br>`energy::rational_signed_energy` | O(n) checked operations, O(1) auxiliary storage; no materialized vector. No heap allocation. | DimensionMismatch, Overflow. |
| [ctr:CERT-RAT-PD-001](../verification/soundness/rational_certificates.md)<br>`certificate::verify_rational_positive_factor` | O(n^2(m+1)) checked rational operations including validation for n-by-n A and n-by-m R; O(1) auxiliary storage, no materialized residual or Gram matrix and no allocation. | DimensionMismatch for incompatible shapes/length; InvalidDomain for failed mathematical premise; Overflow for unrepresentable intermediate. Errors never produce a verdict. |
| [ctr:CERT-RAT-WITNESS](../verification/soundness/rational_certificates.md)<br>`certificate::verify_rational_nonpositive_witness` | O(n^2) checked rational operations including symmetry and nonzero-vector validation; O(1) auxiliary storage, no allocation. | DimensionMismatch for incompatible shapes/length; InvalidDomain for failed mathematical premise; Overflow for unrepresentable intermediate. Errors never produce a verdict. |
| [ctr:POLY-DEGREE](../verification/soundness/polynomial.md)<br>`polynomial::degree` | O(input length) comparisons; O(1) auxiliary storage. | No arithmetic error; returns Option<usize>. |
| [ctr:POLY-DERIV-AT](../verification/soundness/polynomial.md)<br>`polynomial::evaluate_derivative` | O(input length + (L-k)*(k+1)) for order k<L, O(input length) otherwise; O(1) auxiliary storage. | Overflow including coefficient multiplication or checked factor conversion. |
| [ctr:POLY-DERIV](../verification/soundness/polynomial.md)<br>`polynomial::derivative_into` | O(input length) operations; O(1) auxiliary storage excluding output. | DimensionMismatch or Overflow. |
| [ctr:POLY-ADD](../verification/soundness/polynomial.md)<br>`polynomial::add_into` | O(sum of input lengths) operations; O(1) auxiliary storage excluding output. | DimensionMismatch or Overflow. |
| [ctr:POLY-MUL](../verification/soundness/polynomial.md)<br>`polynomial::multiply_into` | O(sum of input lengths + product of effective lengths + output length) operations; O(1) auxiliary storage excluding output. | DimensionMismatch or Overflow including output size. |
| [ctr:POLY-INTERPOLATE](../verification/soundness/polynomial.md)<br>`polynomial::interpolate_into` | O(n^2) operations; n caller scratch entries and n output entries; O(1) additional storage. | DimensionMismatch, InvalidDomain for duplicate nodes, Overflow for unrepresentable intermediate. |
| [ctr:POLY-COORD-NORM](../verification/soundness/polynomial.md)<br>`basis::coordinate_norm_squared` | O(r*c+r) operations for nonempty shape; constant after validation for empty shape; O(1) auxiliary storage. | DimensionMismatch or Overflow. |
| [ctr:BLOCK-EXTRACT](../verification/soundness/block_schur.md)<br>`block::extract_into` | O(1+output size) operations; O(1) auxiliary storage. | DimensionMismatch or Overflow. All validation precedes writes. |
| [ctr:SCHUR-CHECK](../verification/soundness/block_schur.md)<br>`schur::check_schur_complement` | O(1+n^2+p^2+n^2*p+n*p^2) checked operations; O(1) storage. | DimensionMismatch, InvalidDomain, Overflow; both equalities evaluated on valid domains. |
| [ctr:TREE-NODE](../verification/soundness/tree.md)<br>`tree::Node` | O(1) work and storage. | Infallible representation of supplied fields. |
| [ctr:TREE-VALIDATE](../verification/soundness/tree.md)<br>`tree::validate` | O(n) work, n caller-owned usize entries, O(1) additional storage; constant stack. | DimensionMismatch, InvalidDomain or checked depth Overflow. |
| [ctr:TREE-COVER](../verification/soundness/tree.md)<br>`tree::can_cover` | O(n) work and same two n-element workspaces; O(1) additional storage. | Same errors as value; invalid data never false. |
| [ctr:TREE-HIGH-PATH](../verification/soundness/tree.md)<br>`tree::has_high_path` | O(n) work and same two n-element workspaces; O(1) additional storage. | Same errors as value; invalid data never false. |

All selected contracts and type members remain pre-release; this inventory is a candidate review packet, not an independent API-stability decision. See [release qualification](RELEASE_QUALIFICATION.md).

## Release-candidate freeze

The 1.0.0-rc.1 candidate retains all 14 exact core module blobs and 161 source-authored API census entries, together with all 63 operation contracts. See [release_scope.json](../verification/release_scope.json) and [release admission](RELEASE_CHECKLIST.md). No source signature, representation or arithmetic body changed from the v0.9 basis. The API inventory is proposed stable scope only, not a guarantee of ABI, layout, debug formatting, hash digest, or independent admission. The final review must inspect the actual exported interface and preserve every documented error and workspace obligation.

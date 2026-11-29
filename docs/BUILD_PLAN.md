# Riemann Encabulator — source-anchored build plan

**Document version:** 1.3 — REKG-Lite specification audit and hardening  
**Date:** 2026-11-29 (graph specification audit)  
**Target repository:** [HMarcusWH/Riemann-Encabulator](https://github.com/HMarcusWH/Riemann-Encabulator)  
**Mathematical reference:** [HMarcusWH/zeta-23-lean, frozen extraction pin](https://github.com/HMarcusWH/zeta-23-lean/tree/d649f57310bb05a306d3d488ba019e4ab45b0b20)  
**Status:** Development specification; not an implementation, release receipt, or claim of formal verification of Rust.

## Revision 1.3 — audit disposition

This revision retains the mathematical extraction scope and every pinned reference of revision 1.2. It resolves structural, coverage, evidence-selection and output-integrity ambiguities in REKG-Lite before implementation. It refreshes the Rust CI observation, keeps historical model checks explicitly historical, and distinguishes structural acceptance of PR 3 from eventual release qualification. The original v1.2 remains unchanged. See §12.4 for the audit ledger. The graph is still a specification, not an implemented or authenticated acceptance system.

## Revision 1.2 — traceability graph extension (historical)

This revision adds the exact REKG-Lite v1 contract in §6.1 and integrates its work packages into foundation hardening, the repository layout, CI, release checklist and provenance policy. The earlier 1.1 mathematical module scope, pinned source references and historical audit results are preserved. At revision 1.2 the new graph was a design specification, not implemented tooling or new evidence; its CI snapshot was inherited from revision 1.1. Revision 1.3 refreshes that observation. The original 1.1 artifact is retained unchanged. See §12.3 for the graph-specific revision record.

## Revision 1.1 — review disposition

This revision preserves the 0.x-to-1.0 roadmap and the agreed general-purpose mathematical scope. It corrects the CI snapshot, makes the qualification dependency order explicit, clarifies bounded rational arithmetic and certificate semantics, and distinguishes manuscript evidence from formal-source and implementation evidence. The original v1.0 is retained unchanged. The audit results and remaining blockers are in §12. This is an implementation specification, not a passing test report.

## 1. Purpose and scope

Build a small, independently usable, dependency-free library for exact finite mathematics and ordinary scientific approximation. Its mathematical identity is the reuse of the finite algebra, correct treatment of physical norms and coordinate metrics, and evidence discipline of the Weil–CCM/OPICA research programme. Keep the original theorem's domain, hypotheses, signs, metric, and quantifiers intact; if a new mathematical object replaces an original one, specify and justify that change separately.

This plan covers the previously agreed general-purpose mathematical core. It does not specify operational signal detectors, military interception or contested-spectrum benchmarks, restricted-system deployment, or domain-specific surveillance adapters. It does not port the complete arithmetic or analytic RH construction. In particular, neither the original two-translate detector nor a source-specific energy or causal argument becomes a universal engineering theorem by renaming its inputs. The open-source library has independent value regardless of the scientific admission status of any RH terminal.

### 1.1 Mandatory engineering contracts

- One library crate through the initial stable release; retain the repository's Apache-2.0 license and applicable notices. No third-party implementation is to be silently relicensed.
- `#![no_std]` and `#![forbid(unsafe_code)]` in the core. No required heap allocation, external Rust crates, build scripts, proc macros, implicit threading, networking, or file I/O in the library.
- Standard-library host tests, examples, benchmarks and traceability tooling are allowed and must be explicitly separated from the core. REKG-Lite (§6.1) is a host-only derived view of reviewed registries and evidence; it adds no Rust dependencies or runtime functionality.
- Keep integer, rational and interval representations explicit. No general scalar trait or floating-point backend until an actual consumer and a separate soundness review justify it.
- Arithmetic/domain errors must not produce successful certificate verdicts. A fallible operation may reject an otherwise mathematically representable result when an intermediate exceeds its representation.
- Exact inputs mean the stated mathematical numbers. An interval encloses a different input only if containment is supplied independently. Do not equate arithmetic exactness with correctness of a physical measurement, source model, or discretization.
- Each algorithm declares its dimension conventions, valid empty cases, workspace size, arithmetic bounds, time and storage complexity, output mutation behavior, and failure modes. Simple accessors document their return type and invariants instead of manufacturing an arithmetic-error path.
- No performance superiority, platform-wide bitwise floating-point reproducibility, violation of Fourier uncertainty, or fully verified Rust claim.

## 2. Source freeze and current implementation

| Object | Exact identity | Disposition |
|---|---|---|
| Rust main | [`3285f86adaf9333a538cc391ee4b29721b4a3fc6`](https://github.com/HMarcusWH/Riemann-Encabulator/tree/3285f86adaf9333a538cc391ee4b29721b4a3fc6) | 0.1 source baseline |
| Rust PR #1 | [`7733de0b61522cce20b3420c1921fd25c38948db`](https://github.com/HMarcusWH/Riemann-Encabulator/pull/1) | Merged; complete test qualification not established at last inspection |
| Rust PR #2 | [`5bf2efc2a2d152896dd2f065492c9e3e82472123`](https://github.com/HMarcusWH/Riemann-Encabulator/pull/2) | 0.2 draft; rational and interval modules |
| PR #1 workflow | [46265621040](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46265621040) | Reference/portability/Clippy, Linux and macOS test jobs successful; Windows queued at revision 1.3 inspection |
| PR #2 workflow | [46266473794](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46266473794) | Windows and Linux test jobs successful; macOS and reference/portability jobs queued at revision 1.3 inspection |
| RH extraction pin | [`d649f57310bb05a306d3d488ba019e4ab45b0b20`](https://github.com/HMarcusWH/zeta-23-lean/tree/d649f57310bb05a306d3d488ba019e4ab45b0b20) | Pinned reference tree, not a new global build receipt |
| RH archive orientation | [`7597acdba0c7d0a81b8c3a5f229598e3f9b74ac9`](https://github.com/HMarcusWH/zeta-23-lean/tree/7597acdba0c7d0a81b8c3a5f229598e3f9b74ac9) | Historical 21 November archive |

The source pin intentionally excludes unqualified later draft branches of the RH repository. The Rust status above is the 2026-11-29 revision 1.3 observation, not a permanent claim about its CI. Neither run has complete qualification. The earlier revision 1.1 observation remains historical (§12.1); it is not overwritten as an execution receipt. Refresh it before deciding whether to merge or release. New source results may enter only through a reviewed provenance update. Use the [reuse catalogue][reuse], [paper/result map][results], [worked examples][examples], [reproduction guide][repro], [21 November inventory][archive21], and [26 November inventory][archive26] as navigation, not as compiler receipts.

Current Rust files on the PR #2 candidate: `numeric.rs`, `error.rs`, `matrix.rs`, `gram.rs`, `energy.rs`, `certificate.rs`, `rational.rs`, `interval.rs`, and `lib.rs`. All current certificate inputs are bounded exact integer matrices. Rational and interval types are independent of the integer certificate API at this pin. Crate publication is disabled.

### 2.1 Source correspondence classification

Use one of these values on each registry entry:

| Code | Meaning |
|---|---|
| DIRECT | An exact finite theorem or definition is specialized to real rational/integer data; retain its actual premises. A separate implementation argument remains required. |
| ADAPTED | A source theorem motivates a new finite mathematical specification. A new bridge or justification is required; do not label it a literal port. |
| SUPPORT | Ordinary implementation infrastructure or elementary mathematics supporting a research result. No dedicated research-paper theorem is asserted. |
| DEFERRED | A theorem requires different objects, noncomputable choices, analytic limits, or application-specific bridges. Not a deliverable of the core. |

The registry assigns exactly one relation per operation; a module can contain several relations. A deferred reference is not a public API obligation. No fabricated paper association is allowed. For support modules, list the first concrete theorem consumer and the reason it needs the module rather than inventing a theorem for Rust storage or rational normalization.

The module matrix in §4 is navigation and a prospective design map, not a list of already-admitted claims. Assign DIRECT only to a reviewed operation-level specialization; a source that merely motivates an operation is ADAPTED or SUPPORT. A contextual citation may be preserved even where implementation of that mathematical object is deferred.

## 3. Proposed final repository layout

```text
Riemann-Encabulator/
├── Cargo.toml
├── Cargo.lock
├── .gitattributes
├── rust-toolchain.toml
├── README.md
├── LICENSE
├── NOTICE
├── CITATION.cff
├── CHANGELOG.md
├── CONTRIBUTING.md
├── SECURITY.md
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── numeric.rs
│   ├── rational.rs
│   ├── interval.rs
│   ├── matrix.rs
│   ├── gram.rs
│   ├── energy.rs
│   ├── certificate.rs
│   ├── polynomial.rs
│   ├── basis.rs
│   ├── block.rs
│   ├── schur.rs
│   └── tree.rs
├── tests/
│   ├── finite_algebra.rs
│   ├── rational_interval.rs
│   ├── matrix_operations.rs
│   ├── certificates.rs
│   ├── polynomial.rs
│   ├── approximation.rs
│   ├── block_algebra.rs
│   ├── discrete_structures.rs
│   ├── regression.rs
│   └── fixtures/
├── benches/
│   └── mathematical_baselines.rs
├── examples/
│   ├── matrix_certification.rs
│   ├── exact_intervals.rs
│   └── polynomial_approximation.rs
├── verification/
│   ├── theorem_map.json
│   ├── module_contracts.json
│   ├── acceptance_gates.json
│   ├── counterexamples.json
│   ├── reference.py
│   ├── check_policy.py
│   ├── check_graph.py
│   ├── test_graph.py
│   ├── soundness/
│   └── receipt_schema.json
├── docs/
│   ├── SPEC.md
│   ├── NUMERICS.md
│   ├── PROVENANCE.md
│   ├── LIMITATIONS.md
│   ├── ROADMAP.md
│   ├── ARCHITECTURE.md
│   ├── BUILD_PLAN.md
│   └── BENCHMARKS.md
└── .github/workflows/
    ├── ci.yml
    └── release.yml
```

This is the target layout, not the current file inventory. Store actual CI receipts as revision-bound artifacts rather than committing large generated logs. Generate the small traceability graph under ignored `target/traceability/`; it is not an additional source of authority. Split modules only when real review or maintenance needs arise.

## 4. Module-by-module mathematical anchor matrix

Paper labels Axx refer to the RH repository's 21 November inventory, not Roman paper numbers. The paper names below link directly to immutable manuscript paths; the archive short titles are descriptive labels, not assertions about title-page wording. Nxx refer to its later-source crosswalk. Section and theorem numbers are recorded only where established by the inspected source or its crosswalk. Pinned links at the end identify the full filenames. "Context" means inspiration or a consumer, not a theorem about the implementation.

| Rust module | Paper or research anchor | Exact RH source anchor | Relation |
|---|---|---|---|
| `lib.rs`, `error.rs` | [A43][P-gram], N03, and the finite examples: preserve the distinction between premises, results and failed checks | [Examples][examples]; [certificate source][L-cert] | SUPPORT; Rust API design |
| `numeric.rs` | [A43][P-gram], N06; exact inner products, finite sums, squared norms | [Gram source][L-gram]; [weighted Gram][L-weighted] | SUPPORT for arithmetic; DIRECT for represented sums |
| `rational.rs` | N03 exact-data criterion; [A14][P-13] §6, finite Gram data; [A12][P-15] exact rational worked certificate as context | [FiniteCertificateSoundness][L-cert]; [reference examples][examples] | SUPPORT; rational representation is newly specified elementary arithmetic |
| `interval.rs` | [A14][P-13] finite approximation-error budgeting, [A12][P-15] rigorous arithmetic example; N03 exact-data caveat | [FiniteCertificateSoundness][L-cert]; [frontier record][frontier] | SUPPORT / ADAPTED; no claim that source proves this interval implementation |
| `matrix.rs` | [A42][P-defect] codimension-one completion; [A40][P-boundary] physical finite realization; [XXVIII][P-28] physical metric | [CodimOneMatrixCompletion][L-completion]; [MomentSliceCoordinates][L-metric] | SUPPORT for storage and elementary matrix operations; DIRECT only for a separately specified source identity |
| `gram.rs` | [A43][P-gram] Theorem 2.5, eq. (2.1), p. 3; N06, [XXIX][P-29] contextual | [ProbeGramNegativity][L-gram]; [FiniteWeightedGram][L-weighted] | DIRECT only for the abstract finite algebra; original source-pair construction excluded |
| `energy.rs` | N06, N07; [XXIX][P-29] signed survivor energy as context; [XXX][P-30] positive energy as analytic context only | [FiniteSelectorEnergy][L-energy]; [ParityDeficitProduct][L-paritydef] | DIRECT for finite algebra; DEFERRED for source/ramp limits |
| `certificate.rs` | N03; [A14][P-13] finite Gram theorem and [A12][P-15] numerical certificate context | [FiniteCertificateSoundness][L-cert]; [frontier record][frontier] | DIRECT exact-data criterion; ADAPTED for interval representation |
| `polynomial.rs` | [A35][P-jets] moment-jet rigidity, Theorem 4.1, p. 9; [A40][P-boundary] exact finite moment constraints | [LocalQuotients][L-local]; [BoundaryFlatProjection][L-boundary] | SUPPORT / ADAPTED; polynomial operations are not analytic-germ algorithms |
| `basis.rs` | [A40][P-boundary] §5, Theorem 5.4; [XXVIII][P-28] physical moment spaces and seed metric | [BoundaryFlatProjection][L-boundary]; [NestedFinite][L-nested]; [MomentSliceCoordinates][L-metric]; [ParityMomentBridge][L-bridge] | ADAPTED for ordinary polynomial constraints; original Fourier carrier and spectral transport excluded |
| `block.rs` | [A42][P-defect] scalar-defect reduction; [A38][P-cubic] finite secular algebra; [A41][P-normalization] as a normalization caution | [CodimOneMatrixCompletion][L-completion]; [IsometricDetectorSchur][L-isometric] | SUPPORT for block storage; DIRECT only for a verified finite real specialization; no arithmetic source operator |
| `schur.rs` | [A07 Paper XXII][P-22] §7, Theorem 8.2 (p. 13); [A37][P-zero] singular endpoint context; [A04 Paper XXVI][P-26] one-shell algebra; [A27][P-curvature] curvature context | [KernelSafeSchur][L-kernel]; [IsometricDetectorSchur][L-isometric]; [AbstractCubicSchur][L-cubic] | ADAPTED; general real-matrix mathematical checks only, not original ground-state or causal detector |
| `tree.rs` | [XXIX][P-29] stopping-cover context; N08 finite stopping algebra | [StoppingAlgebra][L-tree]; [Round 6 record][round6]; [Verify][L-verify] | DIRECT finite observation-tree recursion; no native arithmetic tree or asymptotic transfer |

**Anchor coverage rule:** no proposed public module can enter without a row. SUPPORT is legitimate: the RH papers do not establish the correctness of `i128`, `gcd`, slice indexing, allocation, or Rust error handling. The source references on those rows are mathematical consumers, not falsely claimed algorithmic proofs.

## 5. Build order and PR contracts

PR numbers after #2 are indicative until created. Each successor names its exact parent commit. The following is a dependency order, not a requirement to publish every version number. PRs 4–9 depend on the qualified 0.2 baseline; each additionally depends on the particular preceding operations it consumes. PR 10 depends on the complete selected release surface. Stacking is permitted for development, but receipts never transfer automatically between changed heads. Keep the version at 0.x and `publish = false` until the release decision.

### PR 2–3 — Foundation qualification (0.2)

**Objective:** finish the existing rational/interval work and establish enforceable repository policies before feature expansion.

**Work packages:**

| ID | Work | Acceptance |
|---|---|---|
| H01 | Complete bootstrap and 0.2 qualification; check exact branch and merge tree | Successful jobs on the identified candidate, followed by qualification of the integrated tree; no queued or skipped lane counts as success |
| H02 | Audit rational canonical representation | Denominator positive; reduced terms; zero is 0/1; exact numeric ordering agrees with equality |
| H03 | Audit fixed-width arithmetic | Signed extrema, cancellation, normalization after reduction, unrepresentable results, zero divisor |
| H04 | Audit interval domains | Reversed endpoints rejected; zero divisor including touching endpoints rejected; closed endpoints retained |
| H05 | Preserve or explicitly revise intermediate-overflow behavior | Regression for point `MIN/MIN`; direct rational result is 1, current interval may reject reciprocal |
| H06 | Audit matrix shape and indexing | Checked `rows*cols`, invalid lengths, rectangular and empty views, out-of-range accesses |
| H07 | Enforce build invariants | No external dependency declarations or resolved packages, no core allocator requirement, no unsafe, pinned compiler and checked MSRV |
| H08 | Separate verdict semantics | Invalid input, overflow, inconclusive, certified and refuted remain distinct |
| H09 | Strengthen fixtures and source map | Independent Fraction oracle; exact declaration names, blob hashes, status labels |
| H10 | Qualification policy | Required CI checks and branch-protection settings explicitly reviewed; do not equate permission to merge with qualification |
| H11 | REKG-Lite G01–G07 (§6.1) | Migrate existing source map, validate and materialize the graph, run fail-closed controls, review inventory and evidence boundaries; no release credit from graph structure alone |

**Implementation notes:** current `Rational` stores `i64` numerator/denominator and uses `i128` intermediates; all comparison products of stored components fit in `i128`. For two stored fractions, each cross product has magnitude at most `2^63*(2^63-1)`, so the sum or difference of two cross products also fits in signed `i128`. This establishes a useful representation bound for the current binary rational operations; it does not establish a bound for an arbitrary-length dot product or an entire matrix calculation. Do not narrow before reduction. The public constructor intentionally rejects a nonpositive denominator. Treat this as a domain choice, not a mathematical necessity. `checked_neg(MIN)` may fail. An operation with an intermediate overflow does not imply that its abstract value is undefined.

`Interval` uses exact rational endpoint operations. An interval containing zero cannot serve as a denominator in the supported division operation. Some defined interval quotients may be rejected because the intermediate reciprocal is unrepresentable: for `m = i64::MIN`, the current point interval `[m,m] / [m,m]` returns `Overflow` even though the quotient is `[1,1]`. The scalar rational division returns 1. This is an explicit supported-domain limitation, not a wrong answer. Test it as such. Decide in PR 3 whether to retain this documented limitation or improve representational coverage through a separately reviewed exact endpoint calculation. An improved implementation must preserve containment and both signs; it must not promise completeness of all compound operations. Do not silently widen the representation or introduce floats. Exact containment is a property of the interval operations on exact endpoints, not a guarantee about their upstream origin.

Review `Matrix::new`'s zero-row/zero-column semantics. A matrix view with large empty dimensions is representable; future algorithms must not allocate or iterate over huge empty shapes by accident. All buffer lengths and scratch requirements need checked size arithmetic before any write. In particular, a zero-element matrix can have a very large nonzero dimension; define the zero-output path before loops that would otherwise scale with that dimension. Keep core operations' supported complexity explicit.

**Regression minimum:** 0.1 tests, 0.2 tests, exact shared fixtures, deterministic small-domain comparisons, signed extrema, negative/zero/positive intervals, order/equality/hash consistency, nonrepresentable results, empty dimensions, strict-boundary certificate controls. The Python reference must consume the same canonical fixture bytes as Rust. Add seeded or exhaustively bounded cases using ordinary standard-library tooling; record the seed/domain. Mathematical-model calculations are not executions of Rust.

**Gate:** no new claimed numerical guarantees before complete qualification and representation review. REKG-Lite structural validation and its own regression checks are part of this hardening gate; passing them does not establish numerical claims. Subsequent PRs update the authored graph inputs with each admitted module or operation. Prefer stacking PR 3 on PR 2. There is no need to qualify PR 2 against checks that exist only on its child: qualify the combined hardening candidate, integrate the reviewed changes without losing the original source identities, then require current integrated-tree acceptance before further feature admission. If PR 2 needs a correctness repair, move that repair onto PR 2 or a reviewed combined successor rather than merging a known defect. No auto-merge or release is authorized by this plan.

**Two distinct milestones:** foundation integration requires the current candidate's mathematical/representation review, implemented-operation reference and negative controls, required build/test/policy lanes and graph structural controls (H01–H11). The final E6 independent reproduction, eventual release packaging/admission, and publication authorization apply to the appropriate release candidate, not to bootstrapping graph generation or merging a pre-release source branch. PR 3 must bind its integration-required checks to a reviewed checklist; it may not call an unexecuted release-only gate passed. Later feature admission still requires appropriate current-source checks. PR 10 requires the complete conjunction in §8.

### PR 4 — Extended finite algebra (0.3)

**Source basis:** A43, A42, N06; [weighted Gram][L-weighted], [finite selector][L-energy], [matrix completion][L-completion].

**Deliverables:** retain the existing borrowed integer view; add explicitly named rational matrix operations where needed by the mathematical examples. Implement finite dot products, matrix/transpose views, checked matrix products, and weighted quadratic-form evaluation over exact representable data. Use caller-owned output storage and document whether it is unchanged or invalidated after failure. Avoid universal numeric traits and mutable aliasing tricks. Complex/Hermitian extensions are not in this increment.

Extend `gram.rs` and `energy.rs` only with direct finite identities relevant to ordinary exact mathematics. Preserve signed weights. For nonnegative weights, inequalities may be stated separately; arbitrary signed weights do not have an automatic positive Gram determinant or nonnegative energy. Retain cross terms in a weighted expansion. The signed-energy and ordered-minors statements in `FiniteWeightedGram.lean` are exact algebra, not statistical estimators. Use exact abstract matrix fixtures rather than generating source-dependent signal witnesses.

**Resource contract:** dot and finite weighted sums O(n), elementary dense matrix product O(mnk + mn) for an m-by-k times k-by-n product, including zero inner dimension, explicit rectangular dimensions; no hidden heap storage. If future routines require workspace, provide a checked size query and reject inadequate storage before execution.

**Acceptance:** rational reference comparisons for small rectangular matrices, empty shapes, sign changes, representational overflow, transpose and dimension laws. Use independent calculations, not just testing two Rust functions against one another. Map `energy`, `cross`, `signed_energy`, `ordered_minors`, and `determinant_nonneg` at the exact source pin. Include signed-weight counterexamples and distinguish the determinant inequality from its unconditional algebraic identity.

### PR 5 — Mathematical certificate layer (0.4)

**Source basis:** N03, [FiniteCertificateSoundness][L-cert], with [frontier specification][frontier]. Paper XIII, Theorem 6.1 (p. 7), is related finite-Gram context; Paper XV is a source-specific exact rational example, not a generic certificate or application authorization.

**Deliverables:** maintain the existing exact integer checker and add independently specified finite mathematical checks on exact rational matrices only after the representation bridge is reviewed. Review interval-valued arithmetic for ordinary abstract mathematical inputs separately; no certificate about an uncertain matrix may be inferred from its midpoint. Keep the proposition, domain, input identity, proposed witness/factor, strict/non-strict boundary, and arithmetic scope explicit in any replayable record. The initial 0.4 acceptance target is the exact-data checker. Interval-valued certification is optional and remains deferred unless a separate quantified containment and symmetry contract has been reviewed; a successful exact certificate must not be relabeled as an interval certificate.

The existing theorem is `posDef_of_shifted_factor`: a positive shift and a strictly smaller exact squared Frobenius residual imply positivity on every nonzero vector. The Lean theorem establishes a quadratic-form statement even without matrix symmetry; Rust deliberately accepts only nonempty symmetric matrices. The failure of the residual inequality is inconclusive. `verify_nonpositive_witness` refutes **strict** positive definiteness at a nonzero vector; a zero quadratic value does not refute semidefiniteness. The Lean `not_nonneg_of_negative_witness` uses strict negativity and must not be used as the exact reference for a nonpositive witness. Map the latter separately as an elementary consequence of the definition.

The existing public `Verdict::Certified` variant can be constructed by callers. It is an ordinary result label, not an unforgeable proof object or evidence of a completed call. Do not treat a bare enum value as transferable proof authority. A persisted record requires independent replay with the exact inputs. Reject unknown versions, missing or incompatible proposition identifiers, and wrong input identities in any future host-side evidence record. A digest binds bytes, not mathematical meaning.

**Acceptance:** exact Fraction oracle, positive shift control, zero/negative shift rejection, strict residual equality control, symmetric/non-symmetric shape checks, rank-deficient and zero-column factors, nonzero witness checks, zero versus strictly negative energy, deliberate overflow. Include a valid positive matrix with an unsuccessful factor proposal, and a positive background that masks a local negative quadratic form. No certificate is a proof of a general analytic statement or physical model.

### PR 6 — Polynomial mathematics and ordinary constrained approximation (0.5)

**Source basis:** A35 (moment/jet relations), A40 (exact finite constraints and approximation), XXVIII (coordinate metric and parity sequence), [LocalQuotients][L-local], [BoundaryFlatProjection][L-boundary], [NestedFinite][L-nested], [MomentSliceCoordinates][L-metric], [ParityMomentBridge][L-bridge].

**Deliverables:** `polynomial.rs` for bounded exact polynomials and their finite coefficient arithmetic; `basis.rs` for ordinary polynomial spaces and independently specified algebraic constraints. Start with evaluation, formal derivative, endpoint polynomial conditions, and small exact interpolation examples using manufactured polynomial data. Use explicit ascending-degree coefficient order, clear zero/constant polynomial conventions (including whether the zero polynomial has no degree), and checked degree/size arithmetic. Do not turn an evaluation or interpolation example into a general approximation theorem. Define the permitted coefficient space and norm before a constrained fit is admitted. This is ordinary polynomial mathematics, not an implementation of the canonical Fourier carrier, source cancellation, or two-lobe probes.

The research establishes exact moment identities for a particular centered Fourier coefficient space, and its particular boundary-flat correction is idempotent; this does **not** imply it is orthogonal or that a new polynomial projector inherits its approximation estimates. Paper XXVIII and the pinned `MomentSliceCoordinates` declarations retain the physical Gram metric when a chart is not isometric. The generic lesson for the new polynomial representation is that a changed basis retains its induced metric, rather than replacing it with the identity without proof. The Lean `LocalQuotients` result concerns analytic germs and known multiplier orders, not computation of arbitrary analytic germs from a finite coefficient array.

**Acceptance:** independent exact polynomial examples, constant and zero polynomials, endpoint and derivative checks, reproduction in the supported polynomial class, explicit rank/solvability assumptions for any constrained fit, known nonorthogonal coordinate example. Every new approximation claim has its own finite proof and error contract. No continuous or growing-horizon convergence guarantee is admitted solely from these tests.

### PR 7 — Abstract block-matrix mathematics (0.6)

**Source basis:** A42, A38, A37, Paper XXII §7 and Theorem 8.2, Paper XXVI Theorems 26.4–26.5 (paper-level finite algebra), [CodimOneMatrixCompletion][L-completion], [KernelSafeSchur][L-kernel], [IsometricDetectorSchur][L-isometric]. [AbstractCubicSchur][L-cubic] is a future mathematical context reference, not an implementation requirement.

**Deliverables:** `block.rs` for ordinary exact real block-matrix operations and `schur.rs` for explicitly qualified mathematical checks on supplied small block matrices. Begin with block assembly/extraction and verification of algebraic identities. Any routine involving a solve must specify its actual range, uniqueness, rank and symmetry requirements; a supplied candidate is not a verified solution until the defining equalities are checked. Do not substitute a totalized inverse for singular analysis. Do not introduce an arbitrary tolerance and label it exact range membership. Do not claim a numerical ground-state solver or causal/non-interference gate.

`CodimOneMatrixCompletion` is about complex transpose-symmetric bilinear forms on a real zero-sum subspace; its real specialization is available when the exact premises hold. A rank-at-most-two conclusion is not the scalar rank-at-most-one defect of the particular dictionary ([A42][P-defect], [DictionaryZeroSideTentDefect][L-tentdefect]); neither is the identity-matrix normalization shift ([A41][P-normalization], [SourceNormalizationRepair][L-normalization]). These source-specific corrections are contextual cautions, not implementation requirements. `KernelSafeSchur` uses a finite-dimensional complex inner-product space and a range proof; its response is a noncomputable mathematical choice. The real finite specialization requires its own exact checkable specification. The paper's strict parity and tied-ground branches remain properties of the original source. The cubic derivative theorem requires differentiability and inverse hypotheses; derivative sampling is not a substitute.

**Acceptance:** small exact abstract matrix examples (regular, rank-deficient, inconsistent input), verified matrix products and equality checks, no silent fallback inverse, explicit workspace and operation counts. Preserve the distinction between orthogonal and nonorthogonal coordinates and between congruence and similarity. No application-specific Schur or operational coupling module is delivered by this PR.

### PR 8 — Finite discrete mathematics (0.7)

**Source basis:** XXIX as manuscript context; N08 and [StoppingAlgebra][L-tree] as the authoritative finite theorem; [Round 6 Verify][L-verify] and [exact examples][examples].

**Deliverables:** `tree.rs` for finite abstract observation trees and their cost algebra, using ordinary integer/rational costs and caller-owned arrays. Explicitly document topology, root, leaf, and eligibility-delay semantics. A tree input must be valid: a designated root, no cycles, out-of-range children, dangling edges, unreachable nodes, or ambiguous shared-child semantics. Nonroot nodes must have exactly one parent, and every fork must have exactly two children under the source model. Avoid recursive unbounded stack usage. A representation for a DAG is a separate mathematical contract, not implicitly a tree.

The source's `Observations.value`, `canCover`, and `hasHighPath` use fixed finite binary-tree recursion with a natural delay; leaves remain admissible at every delay. The exact equivalences `value_le_iff_cover`, `lt_value_iff_highPath`, `no_cover_iff_highPath` govern the abstract finite cost problem. Any adapted representation retains the finite recursion, leaf rule, and strict versus non-strict comparisons. Do not incorporate the native arithmetic source, prime-graph constraints, or a cofinal growth bound. The source's separate integer `Charges` theorem is an optional research extension, not a prerequisite for 1.0.

**Acceptance:** exact source worked example plus small independently enumerated abstract trees (including all finite root-to-leaf paths and all eligible complete covers on small fixtures), ties, negative costs, root-only trees, excessive delay, invalid topology and resource limits. Specify workspace and cost in terms of validated finite tree size and any delay-dependent state. No infinite-path claim follows from finite cases.

### PR 9 — Performance, usability and qualification (0.9)

Use reproducible ordinary mathematical examples: bounded rational arithmetic, matrix operations on explicit small matrices, polynomial evaluation/interpolation, finite cost trees. The benchmark purpose is to measure the numerical library itself, not infer application-specific detection capability. No operational signal-processing suite or domain adapters in this plan.

Implement a custom host benchmark executable (`harness = false`) if stable Cargo benchmarking is needed. Keep the core dependency-free; avoid nightly-only `#[bench]`. Use exact Python `Fraction` as a correctness oracle; compare performance against independently specified equivalent operations in the same language where practical. If reporting cross-language timings, identify them as such and report setup costs separately. Compare only the same mathematical problem and supported domain. Distinguish exact and approximate baselines. Record problem sizes, operations, accepted/rejected counts, elapsed time, hardware/compiler/profile, and reproducibility conditions. Do not claim a timing gain without a measurement. Measure or derive workspace requirements, including stack behavior; no heap allocation is not a claim of constant memory use.

Add ordinary mathematical examples and crate docs. Finalize error taxonomy, public naming, stable interface scope, and documentation links. All new numerical or public semantics must be fixed before stable release, not left to optimization.

### PR 10 — Release qualification (1.0 target)

No calendar commitment. A 1.0 release is conditional on the gates in §8 and the explicit disposition of every deferred operation. Leaving an unqualified optional module out of the release is acceptable; marking it passed is not. Stabilize only qualified operations; experimental or deferred components can be omitted. Preserve source links and versioned records. Review crate name availability and actual publication authorization. `publish = false` changes only after that review. Do not automatically publish on any passing test run. The existing Apache-2.0 license remains the conservative default; consider dual licensing only for material the owner can lawfully license and after a separate provenance review.

## 6. Evidence and source registry contract

Upgrade `verification/theorem_map.json` from a general cross-reference to a claim-specific registry. Every proposed entry must identify the source relationship and the actual Rust operation (not merely the module). The following is a readable **conceptual claim example** retained from revision 1.1, with unqualified evidence fields deliberately left open. It is not the on-disk schema; §6.1.3 defines the normalized wire format and separates its source, contract and gate records:

```json
{
  "id": "CERT-INT-PD-001",
  "module": "certificate",
  "operation": "verify_positive_factor",
  "relation": "DIRECT",
  "source_repo": "HMarcusWH/zeta-23-lean",
  "source_commit": "d649f57310bb05a306d3d488ba019e4ab45b0b20",
  "source_file": "Zeta23/OPICARound4/ArithmeticFrontier/FiniteCertificateSoundness.lean",
  "source_blob": "85ff4116044517fa16079b2eb07c25f130f3fbc5",
  "declaration": "Zeta23.OPICARound4.ArithmeticFrontier.FiniteCertificateSoundness.posDef_of_shifted_factor",
  "paper_or_record": "N03, Arithmetic frontier BUILD_SPEC.md; Paper XIII contextual",
  "domain": "nonempty n-by-n exactly symmetric integer matrix; supplied n-by-m integer factor, m may be zero; positive integer shift",
  "rust_restrictions": "i64 data, checked i128 operations, tau > 0",
  "claim": "strict positive definiteness when the exact residual inequality passes",
  "implementation_soundness": "review_required",
  "reference_fixture_ids": [],
  "qualification": "NOT_QUALIFIED_BY_THIS_PLAN"
}
```

This is an illustrative conceptual entry, not a release receipt. In the normative format (§6.1.3), SUPPORT bindings use `consumer` or `context` anchors with no invented declaration for the infrastructure itself; use no invented blob for a new Rust-only result. Record the mathematical statement, versioned paper link and page/theorem where applicable, and complete qualified declaration for DIRECT entries. For DEFERRED entries record the outstanding obligation and no release credit; do not invent formal roots. For ADAPTED entries use the local specification reference, `bridge_obligations`, and independent reference tests. Distinguish original source proof, historical source/compiler evidence, specialization argument, Rust implementation, exact fixture execution, and independent review. Record upstream blob identities only if retrieved, not guessed.

Use the original [mathematical example code][reference-examples] as an independently implemented arithmetic reference where definitions coincide; shared authorship and shared fixtures do not constitute independent specialist review. Any imported or modified code must retain the appropriate attribution; no need to vendor Lean or Mathlib. `Verify.lean` is a source-level independent type/axiom check surface, not a Rust verification program.

### Evidence levels (non-substitutive)

| Level | Evidence |
|---|---|
| E0 | Independently stated specification, including domain |
| E1 | Mathematical specialization or new proof reviewed |
| E2 | Exact Rust implementation and representation contract reviewed |
| E3 | Shared exact fixtures pass in independent reference and Rust |
| E4 | Negative controls and failure cases pass |
| E5 | Current-source debug/release/portability CI complete |
| E6 | Independent implementation review and reproduction |

Store separate statuses per level rather than one optimistic cumulative score. E5 does not prove E1 or E2. A repository merge is not any of these evidence levels by itself.

### 6.1 Traceability graph (REKG-Lite v1)

**Decision:** use a small, deterministic, derived repository graph, provisionally named REKG-Lite (Riemann Encabulator Knowledge Graph). This is the only graph implementation required for the 1.0 target. The governing design principle comes from the RH project's pinned [RHKG guide][rhkg-guide] and [documentation authority policy][rhkg-authority]: a graph integrates existing authority surfaces; it does not establish a theorem or promote a claim. Reuse the principle, not the RHKG implementation, research-route machinery, compiler declaration census, FFBBP/OoL-MVS runtimes or Permansson controller. This graph covers the general-purpose library and its development evidence only.

The graph answers four bounded questions: (1) which mathematical references and assumptions justify a public operation; (2) which local modules and contracts require review when a file changes; (3) which tests, negative controls and reviewed evidence apply to a contract; (4) what remains unqualified at an exact source revision. It must never infer a mathematical implication from reachability, treat a source mention as a formal dependency, or promote a planned operation because a neighboring operation passed a test.

#### 6.1.1 Ownership and file layout

The following files are the authored authority inputs. Each has one job; generated views are never edited as a second ledger. The validator, not a second schema engine, owns executable structural validation; the receipt schema file is a documented versioned contract tested against that validator.

| File | Authoritative content | Ownership |
|---|---|---|
| `verification/theorem_map.json` | Pinned source identities and contract-to-source bindings, including relationship classification | Mathematical/provenance review |
| `verification/module_contracts.json` | Module inventory, declared local dependencies, operation contracts and intended release scope | Rust and numerical-contract review |
| `verification/acceptance_gates.json` | Named gate definitions and mandatory repository-wide release gate IDs | Verification review |
| `verification/counterexamples.json` | Negative-control specifications and links to actual/planned tests | Test review |
| `verification/receipt_schema.json` | Versioned receipt field/type specification; not a store of outcomes | Verification review |
| `verification/check_graph.py` | Standard-library-only validation, deterministic materialization and bounded queries | Tooling review |
| `verification/test_graph.py` | Positive and adversarial fixtures for the graph validator itself | Independent tooling review |

The existing `verification/reference.py`, test fixtures, and `verification/soundness/` remain the independent reference and justification surfaces. The existing 0.1 theorem map is migrated, not discarded: preserve each old claim and its exact source identity, but replace ambiguous module-level bindings with reviewed operation-level contracts. Migration must explicitly account for every old row in a one-time migration review (old entry → new IDs and any correction rationale); the historical Git commit remains the original ledger. The conceptual CERT-INT-PD-001 example in §6 did not create a legacy ID: the real four-row map used `rust` strings, so assign the new stable IDs at migration. Do not fabricate old IDs or promote an imprecise old mapping. No duplicate second theorem map is maintained.

Generated products live under ignored `target/traceability/`: `graph.json` (canonical structural graph), `summary.md` (human navigation and structural warnings), `complete.json` (completion marker with both structural product hashes), and, when receipts are supplied, `qualification.json` (separate revision-bound evidence overlay). An optional DOT renderer is deferred; no graph database, Graphviz dependency, browser service, external Python package or Rust graph dependency is required. The graph tooling runs on the host, never in the crate or its runtime. CI artifacts or authenticated run links retain actual receipts; the repository must not accumulate generated historical logs. `target/receipts/` is a separate, ignored input directory for staged receipt copies. Do not treat every JSON artifact found there as an authoritative outcome.

#### 6.1.2 Five node kinds and typed relations

Use five actual node kinds. The earlier conceptual category “dependencies” becomes a typed relation rather than an extra node for every edge. Source nodes represent both exact theorems and their manuscript/record context; evidence nodes distinguish a specified control from an actual execution or review receipt.

| Node kind | ID prefix | Meaning |
|---|---|---|
| `source` | `src:` | One pinned Lean declaration, manuscript location or research record |
| `module` | `mod:` | One local Rust source module |
| `contract` | `ctr:` | One canonical public operation or separately identified public API/type contract |
| `gate` | `gate:` | One defined acceptance obligation; definition is not a passing result |
| `evidence` | `ev:` | One specified negative control, or in the overlay only, one run/review receipt |

IDs match `^(src|mod|ctr|gate|ev):[A-Z][A-Z0-9]*(?:[-_][A-Z0-9]+)*$`, are unique across inputs, and remain stable across file moves or editorial changes. Retire an ID rather than repurpose it for another mathematical claim. A changed mathematical meaning requires a new contract ID or an explicitly reviewed breaking revision; either way old receipts are stale. Prefixes must agree with kinds. Source identity is the tuple `(kind, repo, commit, path, blob_sha1, declaration, locator)`, not the filename or display title alone. Reject duplicate source identities even with different IDs and duplicate module paths even with different IDs. Multiple declarations in one file are legitimate distinct sources. A change of source pin, mathematical meaning or module path requires review; receipt identity still changes when the checked tree changes.

| Relation (directed) | From → to | Meaning / restriction |
|---|---|---|
| `IMPLEMENTS` | module → contract | The module owns the specified API contract; planned rows remain marked planned |
| `ANCHOR_PRIMARY` | contract → source | Exact theorem/definition used for a direct specialization; not a Rust proof |
| `ANCHOR_CONTEXT` | contract → source | Manuscript, adapted-math or contextual reference; not an implication |
| `ANCHOR_CONSUMER` | contract → source | A source result that motivates support infrastructure; not a theorem of that infrastructure |
| `DEPENDS_ON` | module → module | Authored local implementation/review dependency, not a compiler-extracted call graph |
| `REQUIRES` | contract → gate | All listed obligations must be satisfied for this contract's qualification |
| `CONTROL_FOR` | evidence (control) → contract | Negative-control specification covering that contract |
| `CHECKED_BY` | evidence (control) → gate | Gate expected to execute or review that control |
| `RECEIPT_FOR` | evidence (receipt) → gate | Overlay-only evidence linked to an exact run/review |

Every edge has an allowed endpoint-kind pair. Edges are emitted from the authoritative fields below, not authored independently. The structural graph contains only authored control evidence nodes; a run/review receipt is never a structural node or part of the structural digest. The optional overlay links validated receipt summaries to gate IDs using derived `RECEIPT_FOR` edges without rewriting structural products; an edge reports claimed scope only, never verified success. No `PROVES`, `IMPLIES`, `RH_CLOSED`, or automatic claim-promotion relation exists. `DEPENDS_ON` means the *consumer* points to its dependency; reverse traversal gives possible impact. Reject self-dependencies. Rust module references need not form a DAG: cycle-safe traversal uses a visited set and reports cycles as review warnings, not mathematical contradictions. The PR dependency order in §5 remains a separately reviewed build order. Other edge types are not traversed as implementation dependencies. There is no transitive inference of gate success.

#### 6.1.3 Exact registry format

All four input registries use UTF-8 JSON, a top-level object with integer `schema_version: 1` and exactly the named arrays below. This schema revision is part of the pre-implementation specification; there is no deployed v1 wire format to migrate other than the actual four-row legacy map. This is the new normalized format; the legacy theorem map's `schema: 1` is a different format and is rejected after migration. `receipt_schema.json` describes the overlay format separately. The validator uses Python 3.12 or later standard-library modules only, parses JSON with duplicate-key rejection, rejects non-finite JSON numeric constants, rejects unknown fields and wrong types (including boolean values in integer fields), and exits nonzero for structural violations. IDs, enums and digests are strings, not numbers. No registry contains executable code or shell commands. All listed fields are required; explicitly nullable fields must be present with `null` when absent. Arrays have no duplicate IDs or repeated values; reject duplicates before sorting. All nonempty prose fields use trimmed text. Use full-match validators for IDs and digests: SHA-1 Git object IDs are exactly 40 lowercase hex digits for the present repositories, SHA-256 digests exactly 64. A Python `bool` is not an integer field value. Reject malformed UTF-8, a BOM, surrogate code points and non-finite JSON constants before canonical serialization. Strict JSON parsing is not arbitrary schema execution. Do not execute or dereference free-text identifiers, commands, URLs, or artifact references. A repo-relative path uses `/`, has no absolute path, drive prefix, backslash, empty/`.`/`..` component, or control character, and must stay inside the reviewed checkout. Check exact spelling against Git-tracked paths (including case); never use filesystem case-folding to substitute another file. Existing local file references must be tracked regular files (no symlink traversal or submodule target); planned references are lexically validated, not counted as implemented files. For local dirty-development validation, staged new regular files may be inspected but the snapshot is unqualified. Use the committed tree/index inventory and filesystem regular-file checks, not `Path.exists()` alone. Upstream paths use the same lexical rule but are resolved only in the upstream review, not the local checkout. URLs are human navigation only; source pin verification is described below.

**A. `theorem_map.json`:** `{ "schema_version": 1, "sources": [...], "bindings": [...] }`.

A `sources` row has exactly:

| Field | Type / constraint |
|---|---|
| `id` | `src:` ID |
| `kind` | `lean_declaration`, `paper`, or `research_record` |
| `repo` | `HMarcusWH/zeta-23-lean` for this extraction |
| `commit` | 40 lowercase hex characters, initially the reviewed §2 extraction pin |
| `path` | Exact repository-relative source path |
| `blob_sha1` | 40 lowercase hex characters from actual retrieval, not a SHA-256 file digest |
| `declaration` | Fully qualified Lean declaration for `lean_declaration`; null otherwise |
| `locator` | Precise theorem/section/page or statement-level record location, or explicit contextual locator |

A `bindings` row has exactly `contract_id` (one `ctr:` ID), `relation` (`DIRECT`, `ADAPTED`, `SUPPORT`, `DEFERRED` as in §2.1), `anchors` (array of `{ "source_id": "src:...", "role": "primary|context|consumer" }`), `rationale` (nonempty), and `bridge_obligations` (array of nonempty statements). Exactly one binding per contract, including planned and deferred contracts. Every anchor references an existing source; a single binding may assign only one role to a particular source ID. Allowed roles: DIRECT requires at least one `primary` Lean declaration and a nonempty specialization/representation review obligation, with optional `context` anchors; ADAPTED requires at least one `context` anchor, a new local specification and nonempty bridge obligations; SUPPORT allows `consumer` or `context` anchors, or an empty list with a nonempty rationale; DEFERRED requires at least one unresolved obligation and permits `context`/`consumer` anchors only. `primary` is prohibited for all non-DIRECT bindings. A paper or research record cannot be a primary Lean declaration. Every source row must be referenced by at least one binding (or explicitly pruned as unused); no unbound source gives coverage. The DEFERRED label is equivalent to deferred contract state in this schema. These are structural rules, not an automated check of theorem meaning. A paper anchor is never a substitute for a qualified declaration. All upstream references must use reviewed pins, and changed pins/hashes require human review.

**B. `module_contracts.json`:** `{ "schema_version": 1, "modules": [...], "contracts": [...] }`.

A module row has exactly `id`, `path` (under `src/`), `state` (`planned`, `implemented`, `deferred`), `depends_on` (array of `mod:` IDs), and `description`. One row for each source module in §4, including `lib.rs` and `error.rs`; new local module paths require inventory review. Implemented modules must resolve to tracked files, and their declared dependencies must resolve to implemented modules. Planned rows may link other planned rows but have no implementation evidence. A module need not be public to be inventoried. Deferred modules cannot own implemented or release-selected contracts. The declared module dependencies are conservative review dependencies, not a claim about the precise Rust call graph; a review must account for shared imports and re-exports. For implemented modules, compare tracked `src/**/*.rs` paths to the implemented inventory (one row per Rust source file, including private and nested files); planned/deferred entries cannot be used to hide a present implementation. Any deliberate exception needs a revised inventory contract.

A contract row has exactly the following fields:

| Field | Type / constraint |
|---|---|
| `id`, `module_id` | `ctr:` ID, existing `mod:` ID |
| `rust_symbol` | Canonical fully scoped Rust symbol, e.g. `riemann_encabulator::certificate::verify_positive_factor`; planned symbols are proposals |
| `aliases` | Array of public re-export names (may be empty) |
| `state` | `planned`, `implemented`, or `deferred` |
| `release_scope` | Boolean; true only for implemented contracts selected for the next release candidate |
| `spec_path`, `spec_locator` | Local Markdown/soundness document path and explicit section locator |
| `domain`, `claim`, `representation`, `errors` | Nonempty statements of the actual mathematical domain, guarantee, representation/overflow restrictions and failure semantics |
| `resources`, `mutation` | Nonempty time/storage/workspace and output mutation contracts; for pure accessors, concise applicable descriptions suffice |
| `required_gates` | Unique `gate:` IDs; no implicit pass from a missing gate |
| `reference_cases` | Array of exact case records defined below (empty only when not selected for release) |

Canonical symbols and aliases must be unique across all active (planned or implemented) contracts; aliases may not duplicate their own canonical symbol. An implemented contract requires an implemented owner module, a tracked local specification, and a non-DEFERRED binding. A planned contract may belong to a planned or implemented module; a deferred contract has a DEFERRED binding and `release_scope: false`. A planned or deferred contract cannot have `release_scope: true`. DIRECT and ADAPTED remain mathematical relationship labels, not implementation status.

Each `reference_cases` row has exactly `id` (stable `REF-...` check-case identifier, unique across contracts), `state` (`planned` or `implemented`), `fixture_paths` (unique nonempty list of shared exact fixture paths), `reference_path`, `reference_case` (identifier within the independent reference program or data set), `rust_test_path`, `rust_test_name`, and `expected` (nonempty description of the mathematical comparison). Implemented rows require tracked regular files and actual reviewed case/test mappings. Planned rows are not executed evidence. For elementary structural API contracts, exact field/accessor/shape fixtures may be grouped under the owning type if the coverage of every field and variant is explicit. A selected contract requires at least one implemented reference case; more cases are required where the actual operation's contract demands them. This is a finite evidence index, not another node kind or a generated test catalogue. Shared fixture and test files are fine, but two distinct case IDs cannot manufacture independent coverage of the same omitted check.

The registry is the explicit API inventory. A human review compares it with the actual exported API (including methods, relevant constants/types, public field/variant semantics and re-exports) and packaged source. At final release, every shipped public contract must be implemented and `release_scope: true`; planned, deferred or unselected public operations must actually be removed from the published API/package or not exported in the qualified release configuration. An empty selected-contract set is permitted for development, never a valid release candidate; it cannot vacuously satisfy release readiness. Group simple structural field/variant contracts under their owning type only when the coverage is explicit. Rust's public API is not completely discoverable through regex over source; the v1 tool checks structural inventory and references, not semantic completeness of Rust exports. No unstable compiler introspection or full Rust parser is required.

**C. `acceptance_gates.json`:** `{ "schema_version": 1, "checks": [...], "gates": [...], "release_gates": [...] }`.

Each `checks` row has exactly `id` (full match `[A-Z][A-Z0-9]*(?:[-_][A-Z0-9]+)*`, unique), `kind` (`automated` or `review`), `state` (`planned` or `implemented`), `procedure_path`, `procedure_locator`, and `description`. The procedure path locates reviewed CI YAML or a local review specification; a nonempty locator names the job(s), steps or review procedure and exact scope. It is not a command to execute. An implemented check requires a tracked procedure file and human review of the locator; planned procedures cannot contribute PASS. The catalog is a small allowlist, not a separate CI engine or a node per CI step. Record new checks here before use. The fixed workflow and reviewed procedures remain authoritative for actual execution.

Each gate has exactly `id`, `label`, `level` (`E0`–`E6`), `kind` (`automated` or `review`), `check_ids` (nonempty array of unique, existing check IDs of the same kind), and `description`. Reject an unknown check ID and a kind mismatch; do not infer success from an unbound check string. `release_gates` is the nonempty list of existing global `gate:` IDs for repository-wide qualification; it does not remove per-contract gates. Multiple contracts may require the same gate if its coverage is recorded exactly. The graph must allow planned or unqualified development. A release-selected contract needs at least one required gate at each E0–E6 level (shared gates allowed); E3 and E4 require the defined reference-case and negative-control coverage respectively. A planned check/gate obligation may be represented structurally but cannot qualify a release. Structural validation of the registry does not mean the E0–E6 gate outcomes have passed. See the E0–E6 distinctions above.

Seed the following gate catalog during G02. A check ID is not itself evidence; the implementation PR binds each ID to an actual CI check or reviewed deliverable and records its covered contracts. Shared gates do not waive operation-specific evidence.

| Gate ID | Level / kind | Initial required check IDs |
|---|---|---|
| `gate:SPEC-REVIEW` | E0 / review | `DOMAIN-SPEC` |
| `gate:MATH-REVIEW` | E1 / review | `SOURCE-AND-SPECIALIZATION` |
| `gate:IMPLEMENTATION-REVIEW` | E2 / review | `REPRESENTATION-AND-RESOURCE` |
| `gate:EXACT-REFERENCE` | E3 / automated | `REFERENCE-NORMAL`, `REFERENCE-OPTIMIZED`, `RUST-FIXTURES` |
| `gate:NEGATIVE-CONTROLS` | E4 / automated | `RUST-NEGATIVE-CONTROLS` |
| `gate:CURRENT-CI` | E5 / automated | `LINUX-TEST`, `WINDOWS-TEST`, `MACOS-TEST`, `BARE-METAL-CHECK`, `MSRV-CHECK` |
| `gate:INDEPENDENT-REVIEW` | E6 / review | `INDEPENDENT-REPRODUCTION` |
| `gate:REPOSITORY-POLICY` | E5 / automated | `DEPENDENCY-POLICY`, `FORMAT`, `CLIPPY`, `DOCS`, `GRAPH-VALIDATION`, `GRAPH-REPRODUCIBILITY`, `PACKAGE-CHECK` |
| `gate:RELEASE-REVIEW` | E6 / review | `API-COVERAGE`, `LICENSE-PROVENANCE`, `RELEASE-AUTHORIZATION` |

Use `gate:CURRENT-CI`, `gate:REPOSITORY-POLICY` and `gate:RELEASE-REVIEW` as the initial `release_gates`; attach the applicable E0–E6 gates to each contract. Gate descriptions must define the actual scope: for example, each hosted platform test check includes the planned debug and release execution; bare-metal is compile-only. An E3 fixture gate must name the actual reference and Rust test evidence for the contract's reference cases; E4 must cover the declared controls, not just a green unrelated test suite. Each of the three E3 checks is required to cover all applicable selected reference cases for that gate in its own execution environment (normal Python, optimized Python, Rust). Review the source-to-test mapping and execution counts rather than merely accepting a green suite. The new gates need not all have run during early structural development. `gate:RELEASE-REVIEW` covers the eventual publication decision, not permission to publish during PR 3.

**D. `counterexamples.json`:** `{ "schema_version": 1, "controls": [...] }`.

Each row has exactly `id` (an `ev:` ID), `contract_id`, `gate_id`, `state` (`planned` or `implemented`), `description`, `expected`, `test_path`, `test_name`, and `fixture_paths` (array). `gate_id` must be an E4 gate listed in that contract's required gates. `expected` describes the required rejection, inconclusive result or other falsifying control, not merely “test passes.” Implemented controls require an implemented contract, tracked test and fixture files; a test name is a reviewed identifier, not proof of execution. A planned control can name future paths but cannot contribute execution credit. Release-selected contracts require at least one implemented control, and all controls applicable to that contract and its E4 gate must be implemented and actually executed before release. Do not discard a planned required control merely to qualify a gate; a genuinely inapplicable control needs a reviewed registry/specification change and new source identity. Where a property requires several distinct controls, record them separately. Graph-validator regression tests are also mandatory repository checks; they do not count as numerical theorem tests.

#### 6.1.4 Concrete migration example (not an acceptance receipt)

Migrate the existing legacy `certificate::verify_positive_factor` row to the newly assigned `ctr:CERT-INT-PD-001`, owned by `mod:CERTIFICATE`, with its exact original bounded-integer domain. The source record `src:FINITE-POSDEF-SHIFT` uses the full `posDef_of_shifted_factor` declaration in [FiniteCertificateSoundness][L-cert], the §2 extraction pin and verified blob `85ff4116044517fa16079b2eb07c25f130f3fbc5`. The N03 frontier record is an additional research-record anchor; Paper XIII is context only. Store one DIRECT binding containing those source IDs and the explicit representation/specialization review obligation. The public contract retains the nonempty symmetric integer domain and checked arithmetic, the actual `Certified`/`Inconclusive` distinction, and its independent negative controls. Add E0–E6 gate references only when their obligations are precisely defined. The existing `verify_nonpositive_witness` needs its own contract and definition-level justification; it is not the strict-negative-witness theorem. Example structural paths:

```text
mod:CERTIFICATE --IMPLEMENTS--> ctr:CERT-INT-PD-001
ctr:CERT-INT-PD-001 --ANCHOR_PRIMARY--> src:FINITE-POSDEF-SHIFT
ctr:CERT-INT-PD-001 --REQUIRES--> gate:NEGATIVE-CONTROLS
ev:CERT-STRICT-EQUALITY --CONTROL_FOR--> ctr:CERT-INT-PD-001
ev:CERT-STRICT-EQUALITY --CHECKED_BY--> gate:NEGATIVE-CONTROLS
```

The strict-equality control refers to the existing `tests/finite_algebra.rs` case `strict_boundary_and_zero_column_factor`, expected `Inconclusive` at equality. This is a specification/control reference, not evidence that the case ran on the current source. Existing reference fixtures and implemented tests are migrated honestly; no receipt is fabricated to populate the graph.

#### 6.1.5 Materialization and validation contract

`check_graph.py` has the following fixed interface (proposed commands; not yet implemented). Run from the repository root. Every command first validates the relevant registry structure and fails explicitly on malformed input. All commands use exit 0 for successfully producing their documented structural/query/report result, exit 1 for malformed input or invalid registry/receipt, and exit 2 for invocation/I/O/environment failures. A valid `status` report containing NOT_RUN, FAIL or UNVERIFIED is not a failed parser run and does not return release success; no release job may use its exit code as a qualification signal. No command executes arbitrary registry contents, fetches the network or modifies a source file.

```sh
python3 -B verification/check_graph.py validate
python3 -B verification/check_graph.py build --out target/traceability
python3 -B verification/check_graph.py trace ctr:CERT-INT-PD-001
python3 -B verification/check_graph.py impact src/certificate.rs
python3 -B verification/check_graph.py status --receipts target/receipts --out target/traceability
# Optional status without receipts: reports NOT_RUN, not a qualification.
python3 -B verification/test_graph.py
```

- `validate`: read-only; validates all registry fields, unique IDs/keys, references, stage/relationship compatibility, implemented local paths, coverage links, gate levels and release-scope constraints. Exit 0 means structural validation succeeded, not release acceptance. Exit 1 means validation error; exit 2 means bad invocation or an I/O/environment failure. Print a stable error code, registry/path and offending ID or field; no silent repair. The CLI is independent of the core Rust crate.
- `build`: validates then writes `graph.json` and `summary.md` under the specified generated-output directory. Require an ignored, untracked output directory under the repository's `target/traceability/` root (the root itself or a dedicated comparison subdirectory). It must not overlap `target/receipts/`, any tracked path or any symlink. The writer modifies only its named generated products and its own temporary staging files; no recursive deletion of arbitrary user-supplied paths. Permit a single writer per output directory; concurrent readers must treat a changed/missing marker as incomplete and retry or fail. Stage both products under the output directory, invalidate the old completion marker before replacing either product, then publish the marker last using an atomic same-filesystem file replacement. Remove the old qualification overlay when publishing a different structural identity. Consumers verify both product hashes, the marker before/after reading, and the current checked identity and input digests. A validation failure before writing may leave a historical product on disk; it must not be accepted as a fresh graph for the failed input. If publication has begun and fails, no valid new completion marker may remain. Reject symlink escapes for output paths. The manifest inside `graph.json` binds the four raw registry byte hashes, the receipt schema and validator bytes (six inputs total), and the exact checked source commit/tree. Generated structural content contains no timestamp, run ID, machine path, or CI status. A development build of a dirty checkout must be labeled `dirty` and cannot produce release evidence; CI/release builds require a clean tracked worktree and recorded exact checkout identity. A dirty graph binds the base commit/tree plus the current six input file hashes only; it makes no claim of identifying all uncommitted Rust or specification edits. Determine dirty state from staged, unstaged and untracked nonignored paths (`git status --porcelain` or equivalent explicit checks); ignored generated products do not make a clean snapshot dirty. A clean CI checkout must record and verify the actual `HEAD` commit and `HEAD^{tree}`; do not trust a head SHA copied from the PR event. Add `.gitattributes` with explicit LF checkout for the six graph inputs and shared text fixtures, and verify the six input files equal their committed blob bytes on a clean checkout. Git can report a clean index despite platform newline conversion, so a normalized Git status alone is not sufficient for raw-byte identity. Fix line-ending mismatches before generating a release graph; do not hash different platform representations as though they were one canonical byte sequence.
- `trace`: for a known contract ID, report its owner, direct anchors and their relation roles, domain/representation/spec, required gates, controls and explicitly declared module dependencies. Unknown IDs fail; no evidence is inferred from adjacency.
- `impact`: given a tracked module path or a changed local registry/spec/test path, identify affected contracts and reverse-reachable declared module consumers. Use a visited set. Non-module changes use explicit contract/gate/control links; a shared registry, shared fixture or graph-policy change conservatively flags all potentially affected contracts. An unknown changed path produces `UNMAPPED_REVIEW_REQUIRED`, never “no impact.” This is a review aid, not an incremental proof/CI selector; it must not suppress mandatory checks.
- `status`: requires a valid completed structural graph for the current checkout (build first), including valid marker and file hashes. It reads only explicitly staged `.json` receipt files from the designated ignored `target/receipts/` directory; an omitted or empty receipt directory means NOT_RUN. Reject symlinks and unrecognized receipt shapes. It computes a separate candidate evidence overlay, never changes structural products or interprets URLs as authority. Without authenticated execution/review confirmation, a well-shaped successful receipt is UNVERIFIED, not PASS. It reports the per-scope missing/stale/failing/invalid status of each gate and contract, does not certify a theorem, invoke a merge, change a registry, or publish the crate. A separate reviewed release admission must reconcile the overlay with actual authenticated CI and review records. Replace `qualification.json` atomically only for a valid report; invalidate old output on a failed status attempt when safe to do so. Readers always check its structural digest against the current completed graph.

Canonical `graph.json` has exactly `schema_version`, `source` (exact object `{repo, checked_commit, checked_tree, dirty}`; `repo` is `HMarcusWH/Riemann-Encabulator`, `dirty` is a JSON boolean), `inputs` (sorted array of `{path, sha256}` for the four registries, `receipt_schema.json` and `check_graph.py`), `nodes` (array of `{id, kind, data}` with the normalized source record, module record, contract plus binding, gate record, or control record), and `edges` (array of `{from, type, to}`). Sort nodes by ID, edges by `(from, type, to)`, and normalize set-like ID arrays to lexicographic order; preserve authored mathematical text. Gate node data is `{gate, checks, release_global}` with the complete normalized gate record, its resolved check definitions sorted by ID, and a boolean identifying inclusion in `release_gates`. Contract node data is `{contract, binding}`; source/module/control node data is its normalized record. Normalize reference-case rows by ID and fixture-path sets by path; preserve order of genuinely ordered mathematical prose where specified. All generated Markdown uses UTF-8 LF line endings and escapes Markdown table delimiters and literal newlines/control characters in fields. Render untrusted text as text, not active HTML. Sort binding anchor pairs by `(source_id, role)`; reject duplicate pairs. `complete.json` has exactly `schema_version: 1`, `graph_sha256`, and `summary_sha256`, encoded by the same JSON rule; the completion marker is metadata, not a third structural view. Encode using `json.dumps(..., sort_keys=True, ensure_ascii=False, separators=(",", ":"), allow_nan=False)` followed by exactly one LF, UTF-8. Reject invalid Unicode surrogate values. Hash these canonical bytes with SHA-256 to obtain `graph_sha256`; keep the digest in the evidence overlay/receipt, not inside the bytes being hashed. `summary.md` is deterministically rendered from the same graph, explicitly labels the source and relationship roles, and contains no execution statuses. Same clean source and input bytes must generate byte-identical outputs in normal and optimized Python. Graph nodes/edges are sorted/deduplicated only after detecting duplicate authoring errors; no malformed entry is silently dropped.

Source identity has two separate checks: local structural/pin validation (offline and mandatory in normal CI) and upstream identity review. For a new or changed upstream source, compare the path, blob and declaration against the authenticated repository at the pinned commit, or a verified local checkout of that commit. Store the reviewed result in a source-review gate receipt. Unchanged recorded identities retain their historical reference value, not automatic current-tree acceptance. A syntactically valid hash, an HTTP URL or a source-text name match is not a Lean proof check. Use the reviewed §10 references as the seed. No need to mirror the RH repository or invoke Lean during every Rust build.

#### 6.1.6 Receipt and authority rules

Use one receipt schema for gate evidence, kept separate from structural graph generation to avoid a circular requirement that CI must pass before it can build the graph. Each receipt is scoped to one gate, one exact checked Rust source identity and an explicit coverage subset. The schema is closed: all fields below are required, null is allowed only as specified, extra keys and unknown enums are rejected. Fixture JSON with intentionally invalid cases must be isolated from actual evidence. Fields are:

| Field | Required representation |
|---|---|
| `schema_version`, `id`, `gate_id` | 1, unique `ev:` ID, existing `gate:` ID |
| `repo`, `checked_commit`, `checked_tree` | Exact repository and full Git object IDs from actual checkout |
| `pr_head`, `pr_base` | Full SHAs for PR run, or both null for non-PR run |
| `graph_sha256` | SHA-256 of canonical structural graph from that checkout |
| `kind` | `automated` or `review`, matches gate kind |
| `workflow_path`, `workflow_commit`, `run_id`, `run_attempt` | Workflow path, full commit and positive integer IDs for automated runs; all null for a manual review not tied to a workflow; for a workflow-backed review all four populated |
| `reviewer`, `review_ref` | Named reviewer and review record link for review gates; null for automated gates |
| `covered_contract_ids` | Exact unique list of covered contract IDs requiring the gate; may be empty for a global-only gate |
| `global_scope` | Boolean; true only for a gate in `release_gates` whose repository-wide check scope is explicitly covered |
| `covered_reference_ids` | Exact unique list of implemented `REF-...` reference-case IDs belonging to listed contracts; empty for non-E3 gates |
| `covered_control_ids` | Exact unique list of implemented `ev:` control IDs belonging to the gate and listed contracts; empty for non-E4 gates |
| `checks` | Exactly one row per required gate check ID; closed row format below |

A check row has exactly `check_id`, `outcome` (`PASS`, `FAIL`, `SKIPPED`, `CANCELED`, `QUEUED`, `IN_PROGRESS`), `evidence_ref` (nonempty actual execution/review record locator, or explicit pending-job locator), `artifact_sha256` (64 lowercase hex characters when a byte artifact is cited, otherwise null), `job_ids` (unique positive integers; empty for manual reviews and for not-yet-created jobs), `toolchain` and `target` (nonempty actual compiler/profile/target descriptions or `not_applicable`; pending checks use `not_run`). A claimed successful automated check must identify its actual job(s). All automated checks within a receipt must belong to its identified workflow run and attempt; a check spanning multiple jobs must list all required job IDs. If a gate is split across workflows, redesign the gate definitions or require a separate, authenticated aggregate workflow/check before representing it as a complete single-run receipt. Do not silently combine attempts. Multiple OSes or profiles are not collapsed into a misleading single toolchain/target field. The `workflow_commit` identifies the actual workflow revision, not necessarily the candidate head. The described evidence reference must identify the check's actual procedure, covered contracts and applicable reference/control IDs; the reviewer must confirm that mapping. No offline string match proves that a named check ran.

Receipt IDs are unique and bound to the exact gate/check-set, source identity and run/attempt or reviewer record. `checked_commit` is the actual tested commit (possibly a generated PR merge commit); never substitute the PR head when the tested tree is different. The validator must reject a receipt claiming coverage of a contract that does not require the gate. All listed check IDs must be present once, with no unknown or extra check. A result can cover a strict subset of the gate's requiring contracts only if every check in that receipt covers the stated subset; other contracts remain unqualified. Require at least one covered contract or a valid global scope, never an empty no-op receipt. A release-global gate also needs its explicit authenticated global check result with `global_scope: true`; passing only selected operation checks does not satisfy it. For E3, each covered contract must include all its required implemented reference-case IDs and matching actual reference/Rust evidence for each required check. For E4, each covered contract must include every implemented required control for that gate, with actual execution evidence. A planned applicable reference case or control cannot meet a release requirement. Check IDs, covered cases and controls must all match the authoritative registry; unrelated tests are not evidence. A false or absent execution scope remains unqualified. Review gates must be real reviews of the proposition and code/evidence in scope, not automated self-assertions. No private credentials, tokens or machine-specific absolute paths in receipts.

Qualification is a conjunction of independent gate obligations, not a score. The structural registry is never modified by an evidence overlay. Define the evaluation units as `(gate_id, contract_id)` for each required contract/gate pair and `(gate_id, null)` for each global release gate. Evaluate only the selected candidate's exact checked commit, tree and graph digest; for PR runs also verify the recorded head/base and actual tested merge identity during independent reconciliation. Never accept a different commit merely because its tree hash matches: this specification is commit-and-tree-bound. The offline validator cannot establish that an upstream run or human review really occurred.

Use these deterministic rules for each unit:

1. Duplicate receipt IDs, malformed fields, wrong kind, missing/extra check IDs, invalid scope or a control/case not belonging to the claimed contract/gate are INVALID. Reject the receipt input set and never emit a qualified result. An identity mismatch is STALE only for otherwise valid receipts; it cannot mask malformed data. A valid record for an unrelated historical gate/contract is not current evidence.
2. `status` reads a staged, explicitly selected receipt set. For any unit, allow at most one matching current-identity receipt covering that unit. Disjoint scopes for the same gate are allowed. Overlapping current receipts are ambiguous and must be rejected; select the exact intended run/attempt or review record outside the tool, stage only that record for the overlapping unit, and rerun. No latest-green-wins rule and no automatic OR/union of partial results. Stale receipts may be reported for diagnosis but cannot replace, override, or invalidate an otherwise unique current record solely because they are stale.
3. With no matching current record, report STALE if a valid mismatched record was provided for that unit, otherwise NOT_RUN. For a unique current record, retain all individual outcomes. If any check reports FAIL, report FAIL; otherwise an applicable planned check, case or control gives NOT_RUN with a blocker (even if all checks claim PASS); otherwise any SKIPPED/CANCELED/QUEUED/IN_PROGRESS gives INCOMPLETE (retain the exact outcomes); otherwise all recorded checks PASS yields UNVERIFIED. With no current record retain the NOT_RUN/STALE result and add any planned-obligation blockers. In every case a planned applicable obligation blocks readiness. UNVERIFIED cannot be promoted by the offline tool. Report raw outcomes separately; an unverified claimed failure is not proof of an actual failure.
4. The offline report never emits an authenticated PASS or `QUALIFIED` conclusion. The release reviewer uses the actual authoritative CI and review records, validates digests and exact scope, and records any admission decision externally against this exact checked identity. No editable `verified=true` flag, link string, signature-shaped text or passing parser result is an authentication mechanism. A bare verdict enum or hash is not a portable proof. A failed or incomplete unit cannot be offset by another passing unit.

The canonical `qualification.json` output has exactly `schema_version: 1`, `source` (same identity as the structural graph), `graph_sha256`, `receipt_inputs` (sorted `{path, sha256}` records, local relative paths only), `receipts` (validated normalized receipt rows sorted by ID), `edges` (sorted derived `{from: receipt_id, type: "RECEIPT_FOR", to: gate_id}` records for those receipts), `units` (sorted by gate ID and then contract ID, treating null as the global scope first; rows `{gate_id, contract_id, receipt_id, status, stale_receipt_ids, checks, blockers}`; `receipt_id` is null if no current receipt; `stale_receipt_ids` is the sorted list of valid historical receipts for that unit; `checks` is the sorted list of raw check rows or empty; `blockers` is a sorted unique list of diagnostic codes), and `release_state` (enum `BLOCKED` or `NOT_AUTHENTICATED`). Normalize set-like receipt ID arrays, job IDs and check rows deterministically. For the selected contracts and global gates only, `release_state` is BLOCKED if the release selection is empty or any required unit is NOT_RUN, STALE, FAIL or INCOMPLETE, or has an applicable planned-obligation blocker; otherwise it is NOT_AUTHENTICATED. Unselected development contracts may have incomplete units without affecting that limited calculation. Neither state authorizes release, and actual API coverage still needs review. Do not conflate a valid overlay with an admission decision. Malformed input produces nonzero exit and diagnostics, not a trusted report. Dirty structural graphs can be used for trace and impact but cannot yield release evidence; `status` on a dirty checkout must refuse to produce a candidate overlay. Use the same deterministic JSON encoding as structural output. The overlay itself is disposable and never part of the structural graph digest.

The original E0–E6 requirements and §8 release decision remain authoritative. The graph must be valid before any admission, but graph validity alone gives no qualification credit for a numerical operation. All release-required global gates and all required gates of every selected contract must have independently authenticated current-commit-and-tree evidence, with no unresolved applicable blockers. All shipped public contracts must be selected and the actual package/API must be reviewed; an empty selection or an omitted exported operation cannot authorize release. A new commit (even a documentation change) gets a separate structural identity and current-tree qualification; historical receipts remain inspectable, not silently transferred. A release reviewer may document historical evidence relevance without calling it a new execution. No automatic merging, branch protection changes, or publication by this tool.

#### 6.1.7 Mandatory CI and acceptance controls

Install this in foundation hardening, not after the feature expansion. CI runs structural validation and validator unit tests in normal and `python3 -O` modes; use `unittest` and explicit checks, never bare `assert` in production validation. Materialize twice from the same clean checkout and compare SHA-256/bytes of both products. Upload canonical structural graph, summary and completion marker as CI artifacts. The normal library/reference/portability jobs in §7 remain mandatory even if `impact` reports no affected module. A final evidence aggregation/reporting step consumes actual job outcomes after those checks, including on failure/skipped prerequisite paths (explicit always-run reporting or a documented external equivalent). It is separate from the graph-generation job; neither requires final qualification as an input. It verifies exact source and graph digest, records scope/status and leaves missing artifacts explicit, not a new mathematical proof. Do not require the aggregate job to attest its own final success, include its own digest in the structural graph, or create a recursive receipt dependency. Repository policy checks verify the reporting tool and its execution separately. Test fixtures for rejected registry/receipt cases must not be shipped as genuine receipts.

| Control | Required outcome |
|---|---|
| Minimal valid graph, legacy migration, mixed planned/implemented/deferred entries | Valid; no fake gate passes, no lost old claim |
| Duplicate JSON key/ID, unknown schema/field, wrong type/enum, invalid digest | Reject deterministically |
| Missing/dangling source, contract, module, gate or control link | Reject; no omitted edge |
| Wrong source role or fabricated DIRECT binding, unsupported release/deferred combination | Reject or require explicit mathematical review where semantic judgment is needed |
| Wrong edge direction, endpoint type, duplicate edge, self-dependency | Reject structural violation; valid dependency cycles traversed finitely and reported |
| Path traversal, symlink escape, missing implemented file, planned-only control counted as executed | Reject false coverage |
| Omitted required E-level, gate-less selected contract, unmapped public API | Reject structural omission; API/package completeness separately reviewed |
| Empty release selection, exported unselected operation, planned required check/case/control | Block admission; no vacuous release, no silent omission |
| Duplicate source identity/module path, conflicting anchor roles, DEFERRED implemented binding, unknown or wrong-kind check ID | Reject structural inconsistency |
| Missing or unrelated E3 reference case, E4 control omission, incomplete platform/profile job coverage | No qualified unit; require explicit case and job scope |
| Disjoint receipts for the same gate, overlapping receipts, stale and current receipts together | Permit disjoint current scopes, reject overlapping current scopes, never borrow historical credit |
| Corrupt completion marker, old overlay, interrupted writer, dirty checkout, output path traversal/symlink, normalized-clean but wrong input bytes | Reject fresh/qualification use; never overwrite source |
| Changed registry or source, stale hash/tree, wrong run/attempt, wrong coverage, omitted/swapped check | No PASS; reject malformed or mismatched evidence |
| Missing, failed, skipped, canceled or pending check; unauthenticated “PASS” JSON | Never qualified |
| Independent rebuild under normal and optimized Python | Identical canonical products; checks remain active |
| Impact query over cycles/shared files/unknown paths | Conservative review result; no mandatory CI skipped |
| No network, no external Python package, no Rust dependency, no source edits during validation | Host-only bounded tool |

**Work packages for PR 3:** G01 inventory and migrate the four existing theorem-map entries; G02 define schemas/IDs/relations and initial gate catalog; G03 implement validator and deterministic materializer; G04 add source-trace and conservative impact queries; G05 add receipt-shape/status overlay and authority boundary; G06 implement adversarial tests and CI artifact generation; G07 review all implemented public contracts and the original source-map migration, preserve both original theorem references and support/adapter labels. Seed only the currently implemented core plus explicitly planned/deferred §4 module rows. No later mathematical module must be implemented to satisfy graph tests. PRs 4–9 extend the same registries with their own contracts and controls; PR 10 requires actual qualification. The graph's structural acceptance is a prerequisite for integrating the hardening candidate, not a prerequisite for receiving the CI receipts that qualify it.

**Size and scaling guardrail:** one validator, one small test suite, four authored registries (including the small check catalog and reference-case inventory within them), one receipt schema and two structural generated products with a completion marker (plus optional evidence overlay). Target roughly 500–1,000 lines of graph tooling plus tests; this is a review budget, not an enforced LOC limit. Start with the public-module/operation scale, not a node per file, line, declaration in the entire RH project, CI step or historical PR. A soft review trigger is 500 structural nodes or 2,000 edges, or materialization becoming a measurable CI burden. Exceeding it requests a maintenance review; it does not truncate the graph or invalidate correct data. Expected graph traversal with adjacency indexes and visited sets is O(V+E); deterministic node/edge sorting is O((V+E) log(V+E)), with additional work linear in input bytes, case/control/check records and receipt scope plus their sorting. Storage is O(V+E) plus registry/source/evidence text. These bounds describe the host graph operations, not Git I/O or the mathematical library. Keep global graph cycle reporting bounded (one deterministic cycle/SCC diagnostic per component is sufficient; do not enumerate all simple cycles). No graph database or research orchestration before a demonstrated need and explicit design review. The generated view must remain reproducible and disposable: if deleted, the authored registries and actual evidence remain sufficient to reconstruct it.


## 7. CI and regression architecture

The existing CI is configured to install Rust 1.85.1, test three hosted OSes, check a bare-metal compilation target, and execute Clippy and the Python reference. Configuration is not a successful execution receipt; see §2 for the dated results. Retain those checks. Add the following as planned policy, not claims of checks already run:

| Lane | Mandatory check | Boundary |
|---|---|---|
| Source policy | Parse complete manifest declarations (including optional, target-specific, build and dev dependencies), lockfile, and `cargo metadata --offline --locked --all-features`; verify no external dependency declarations or packages; reject unexpected build scripts and proc-macro targets | Printing a dependency tree is insufficient |
| Formatting | `cargo fmt --all -- --check` | Fix formatting at reviewed source, not by deleting the check |
| Lints | Clippy all targets with warnings denied on pinned toolchain | No blanket suppression to obtain green |
| Debug | `cargo test --offline --locked --all-targets` on supported OSes | Actual execution, not merely compile |
| Release | Release-profile tests; include all shipped examples/benches as appropriate | Preserve error behavior under release profile |
| Docs | Build docs, run doctests, check local links and examples | No stale API claim |
| Portability | `cargo check --offline --locked --lib --target thumbv7em-none-eabi` after target install | Compile result only, not physical hardware proof |
| MSRV | Test declared Rust 1.85.0 separately, or explicitly narrow the declaration to the tested 1.85.1 toolchain | A patch-pinned compiler does not establish every earlier patch |
| Reference | Python standard-library `Fraction` fixtures, both ordinary and `-O`; independent bounded enumeration | Avoid assertions stripped by optimized Python |
| Provenance | Validate theorem registry fields against pinned source; inspect changed anchor relationships | Navigation validation is not Lean recompilation |
| Traceability | Validate REKG-Lite registries, run graph rejection tests in normal and optimized Python, rebuild and compare canonical products, archive the graph and separate evidence overlay | Structural success is not numerical or release qualification; no CI lane skipped by impact queries |
| Resource | Audit all core module imports, build targets and features for allocator requirements; test workspace errors and degenerate inputs; record the review method and scope | No blanket claim about all host binaries or target memory |
| Package | Validate package/staging contents, build clean offline from approved source, license and docs; do not change publication permission merely to run a qualification test | No publishing side effect |

CI must execute on an identified current candidate; preserve the actual checked commit and tree (including a generated PR merge commit when applicable), PR head/base, run ID/attempt, workflow identity, compiler, target, test counts and outcomes. Confirm the tested tree before accepting a head-bound result. Store artifacts or immutable run links and report skipped, canceled, queued and failing jobs as such. Never treat a new source revision as qualified by a different head's success. Do not grant CI credentials or network operations to the library. CI may need network access to acquire the pinned compiler; offline Cargo checks follow acquisition.

## 8. Mandatory release checklist

- [ ] Every shipped public operation has a reviewed mathematical and representation contract.
- [ ] All research-derived operations have exact source/paper anchors or a transparent SUPPORT/ADAPTED classification.
- [ ] Every claimed mathematical specialization has retained its actual premises, metric, sign and quantifier scope.
- [ ] Every shipped result has independent exact fixtures and negative controls, including the smallest signed integer and strict certificate equality boundaries.
- [ ] No unsafe, external Rust dependency, required heap allocation, silent overflow, or implicit floating conversion in the core.
- [ ] Resource and failure/mutation contracts checked for all public algorithms.
- [ ] Current-source tests pass on every target advertised as tested; compile-only targets are separately labeled and have successful compile checks. No hardware execution claim follows from a cross-compile.
- [ ] Formatting, lint, reference, docs and packaging gates passed.
- [ ] Exact source and implementation evidence archived, including unresolved limitations.
- [ ] REKG-Lite structural graph reproducible; implemented public API inventory and source bindings reviewed; every release-selected contract and global gate reconciled with authenticated current-tree evidence. No missing, stale, skipped or unauthenticated result counts as a pass.
- [ ] Independent reviewer reproduces the release candidate; no claim of formal Rust proof without such a proof.
- [ ] API, source ownership, license and notices reviewed.
- [ ] Crate name and publication authorization confirmed; no automatic release before review.

## 9. Dumbassery controls and non-goals

| Failure mode | Rule |
|---|---|
| Arithmetic overflow reported as negative or positive mathematics | Return an explicit error; never a successful verdict |
| Failed certificate interpreted as refutation | Preserve `Inconclusive` |
| Nonpositive witness used to refute semidefiniteness | Require a strictly negative witness for that different proposition |
| Signed weights treated as nonnegative | Keep the actual weight hypothesis and cross terms |
| Rational ordering checked lexicographically | Compare exact cross products; derived equality is valid only with canonical representation |
| Interval midpoint treated as the entire interval | Retain containment and domain assumptions; do not infer a property of every represented matrix from a single midpoint |
| Changed coordinate basis treated as isometry | Retain the induced Gram metric unless the isometry is established |
| Idempotent projection called orthogonal | Require a separate orthogonality proof |
| Scalar-defect rank-one theorem confused with identity shift or generic rank-two completion | Maintain the three distinct statements and premises |
| Singular solve treated as ordinary inverse | Require actual checked mathematical domain; never totalize silently |
| Analytic germ or infinite series replaced by finite coefficients without a theorem | Label as new approximation, not direct reuse |
| Finite tree claim promoted to infinite or cofinal bound | Keep the finite quantifiers |
| Source-level Lean theorem treated as Rust implementation proof | Maintain separate evidence records |
| Graph contact, reachability, or well-shaped receipt treated as a mathematical implication or proof acceptance | Typed edges and independently authenticated gate evidence; graph only reports traceability |
| Unselected public API or empty release scope produces a green release | Review the actual package and exported API; require complete selected coverage and independent authentication |
| Partial, overlapping or cross-attempt receipts produce false global acceptance | Per-gate/per-contract coverage, explicit current receipt selection, actual individual job and fixture evidence |
| Old graph/overlay or edited JSON is accepted as fresh proof | Verify exact commit/tree/input hashes and completion marker; offline overlay never authenticates |
| Full RHKG or research-governance stack imported into the library | Use REKG-Lite host tooling only; no runtime dependency, whole-RH census or automated research routing |
| Bootstrap merge treated as release | Require all current-source qualification gates |
| Generic math library marketed as operational detection or a violation of Fourier uncertainty | Do not make that transfer or claim |

Explicitly defer the RH-specific complete zero sum, pole/Archimedean/prime normalization, original compact source and two-translate witnesses, quartic cofinal detection, native causal source and filtered certificates, actual arithmetic upper bounds, and the weighted-to-literal rate-transfer terminal compositions. They are meaningful mathematics in the source project, but none is needed to qualify this ordinary finite-mathematics library. Any future extension outside this scope needs a separate review and a justified mathematical specification; the plan does not supply an operational implementation path for those results.

## 10. Source bibliography and exact reference links

The revision verified all original 39 reference definitions against their pinned RH paths. The 16 original Lean blobs were re-fetched and matched; two additional normalization-related files below were also checked. Ten of the 14 originally cited manuscripts are present locally and their Git blob identities match the archived PDFs. The four remaining original manuscript references (XXVI, XXVIII, XXIX and XXX) were checked against the pinned archive inventory and, where applicable, the result crosswalk; their text was not independently re-read for this revision. The added A41 manuscript was matched by local blob identity. Page numbers below refer to one-based PDF file pages. The short titles are navigation aids.

### Manuscripts and research records

- **A43 — [Explicit Gram Witnesses for Off-Critical Pair Blocks in Finite Weil Quadratic Forms, v1.2][P-gram].** Theorem 2.5, equation (2.1), p. 3. Read this for the abstract finite Gram identity and its limitation to the specified block; not for a general detector implementation.
- **A42 — [A Scalar-Defect Reduction for Finite Weil–CCM Dictionaries, v0.1][P-defect].** Theorem 5.2, p. 7. The abstract codimension-one completion is a supporting mechanism; distinguish it from the final source-specific scalar defect.
- **A41 — [Exact Normalization Reconciliation in the Finite Weil–CCM Matrix, v0.1][P-normalization].** Theorem 3.3, p. 4, and Theorem 5.2, p. 5. Context only: an identity shift and the rank-one dictionary discrepancy are distinct operations.
- **A40 — [Persistent Finite Detection of Off-Critical Zeros, v0.2][P-boundary].** Definition 2.1 and Proposition 2.2; §5, Theorem 5.4. The finite carrier/approximation and source topology are specific to the original mathematics. Ordinary polynomial operations are a new abstraction.
- **A35 — [Moment Jet Rigidity, v0.2][P-jets].** Theorem 4.1, eq. (40), p. 9, source-specific endpoint identity. Motivates precise moment/jet bookkeeping, not a general polynomial library theorem.
- **A38 — [First-Bad Cubic Rigidity, v0.2][P-cubic].** Theorem 5.4, p. 10, original secular equivalence. Predecessor and shift assumptions cannot be omitted.
- **A37 — [Zero-Shift Source Rigidity, v0.3][P-zero].** Theorem 7.1, p. 13, original kernel/source result; no automatic singular invertibility.
- **A07 — [Paper XXII: Exact Ground Arithmetic and Branch-Complete Source Rigidity][P-22].** §7 and Theorem 8.2, p. 13; contextual grounding for singular/regular distinction.
- **A04 — [Paper XXVI: Regular Quartic Spectral Flow and Schur Inertia][P-26].** Theorems 26.4 and 26.5 (pp. 11, 13) as recorded in the result map; finite paper-derived algebra, not independently compiled endpoints at the paper pin.
- **A27 — [Inherited Stationarity and Optimized Schur Curvature][P-curvature].** Context for deferred derivative calculus; its specialized contact hypotheses are not transferred.
- **A14 — [Paper XIII: Native Causal Probes and Finite Gram Certified Regional Exclusion][P-13].** Theorem 6.1, p. 7, source-specific finite Gram identity. Context only for exact data and error bookkeeping.
- **A12 — [Paper XV: Fixed Causal Filter Four-Column Certificate][P-15].** Source-specific rational calculation; not a general certificate for arbitrary observed data.
- **[Paper XXVIII: Exact Moment-Slice Geometry, Parity Sequences and Cofinal RH Criteria][P-28].** Physical coordinate/metric context. Use the named Lean declarations below, not the cofinal RH criterion, for this plan.
- **[Paper XXIX: Signed Möbius Survivor Energies, Opposed Parity and Stopping Covers][P-29].** Context for N06–N08. The independent native growing-horizon bound is not supplied by finite tree duality.
- **[Paper XXX: Literal Prime Ramp Normalization and Positive Energy Localization][P-30].** Context distinguishing positive-part energy from a two-sided observation; the source-specific asymptotic statement is excluded from the implementation.
- **N03 — [Arithmetic frontier build specification][frontier]**, Increment 3F, M52/CR29, exact finite certificate soundness. The native enclosure bridge is separate.
- **N06–N08 — [Round 6 guide][round6]**, finite signed Gram, selector-energy, parity-deficit and stopping algebra; [result map][results] and [Verify][L-verify].

### Source locations and named declarations

All file links use the extraction pin. The hashes are Git blob SHA-1 identities returned by the pinned GitHub source API, not SHA-256 file digests or new compiler receipts. The original 16 entries and the two added context entries were re-fetched for revision 1.1, and their listed declaration names were checked in the file text. Use the full qualified name when constructing registry entries. The three Round 6 algebra files and `StoppingAlgebra` use their respective `Zeta23.OPICARound6.PrimeFactorPaths.<module>` namespaces; `FiniteCertificateSoundness` uses `Zeta23.OPICARound4.ArithmeticFrontier.FiniteCertificateSoundness`; `ProbeGramNegativity` uses `Zeta23.ExceptionalZero`; `MomentSliceCoordinates` and `ParityMomentBridge` use `Zeta23.OPICARound4.ArithmeticFrontier`; `KernelSafeSchur` uses `Zeta23.OPICARound3`; `LocalQuotients` uses `Zeta23.OPICA`; the other CCM sources use `Zeta23.CCM`. `Verify.lean` is an audit surface, not a single theorem.

| Reference | Named declarations to preserve or review | Verified source blob (where inspected) |
|---|---|---|
| [FiniteCertificateSoundness.lean][L-cert] | `quad`, `froSq`, `normSq`, `posDef_of_shifted_factor`, `shifted_factor_requires_positive_shift`, `not_nonneg_of_negative_witness` | `85ff4116044517fa16079b2eb07c25f130f3fbc5` |
| [FiniteWeightedGram.lean][L-weighted] | `energy`, `cross`, `signed_energy`, `ordered_minors`, `determinant_nonneg` | `83dd162d601c02f73a245543f9f8a98c6c0d1d32` |
| [FiniteSelectorEnergy.lean][L-energy] | `posSq_sub_le`, `signed_weight_energy_comparison`, `weighted_energy_comparison`, `weighted_sq_distance_le` | `438b9f71480b92645c66ad49f113d33b738366ae` |
| [ParityDeficitProduct.lean][L-paritydef] | `quadrant_remainder`, `weighted_absolute_remainder`, `forced_coefficient` | `08c20e108596c26a77870d6099ef26dcca6dfc65` |
| [ProbeGramNegativity.lean][L-gram] | `gramDet`, `dotProduct_pairBlock_orthoWitness`, `dotProduct_pairBlock_orthoWitness_neg` | `ecc4b574a657c3e90331440a18cbfdefe32faa70` |
| [CodimOneMatrixCompletion.lean][L-completion] | `codimOneMatrixCompletion_of_basisDiff`, `rank_codimOneMatrixCompletion_of_basisDiff_le_two` | `a43c36055ce25fd521c512f7d018fa1b47e5351e` |
| [DictionaryZeroSideTentDefect.lean][L-tentdefect] | `zeroSideDiscrepancy_eq_tentDefect_smul_ones`, `rank_zeroSideDiscrepancy_le_one` (context only) | `7ee8cb4e7b39b272f93cbd100c1e5a6d123c3eeb` |
| [SourceNormalizationRepair.lean][L-normalization] | `canonicalSourceMatrix_eq_legacyPrintedMatrix_add_correction` (context only) | `07efc5cb6e202e6ae176eed5ed14f3f19e90db00` |
| [BoundaryFlatProjection.lean][L-boundary] | `boundaryFlatProject_boundaryFlat`, `boundaryFlatProject_eq_self_of_boundaryFlat`, `boundaryFlatProject_idempotent` | `ccad52b06c052e02e49ab220c6ea2b387c726876` |
| [NestedFinite.lean][L-nested] | `centeredMoment_centeredZeroExtend`, `localizedFiniteVector_centeredZeroExtend` | `804816b8650482ecd65b48d6d822d16e89c88ef7` |
| [MomentSliceCoordinates.lean][L-metric] | `evenMomentSliceSeedEquiv_norm_sq`, `oddMomentSliceSeedEquiv_norm_sq`, `evenMomentSliceLowerBound_iff_seed_gram`, `oddMomentSliceLowerBound_iff_seed_gram` | `f99044a3e42168395d13272c4a6c720044dddaa7` |
| [ParityMomentBridge.lean][L-bridge] | `fixedMomentParityShortExact`, `finrank_fixedEvenMomentSeed`, `finrank_fixedOddMomentSeed` | `acecc7d2cd78bf2178c67b03019de40fcb2eab79` |
| [LocalQuotients.lean][L-local] | `zero_ideal_eq_coordinate_power`, `coordinate_ideal_iff_lower_jets_zero`, `truncated_taylor_quotient_equiv` (context only) | `769fc63e707a460f986371cc94f0ad4efbc42617` |
| [KernelSafeSchur.lean][L-kernel] | `kernelSafeResponse_spec`, `kernelOrthogonal_preimage_unique`, `kernel_projection_zero_iff_range` | `47a922e36cca517f9854b5539fb793b75d3ecc7d` |
| [IsometricDetectorSchur.lean][L-isometric] | `isometricDetector_coordinate_decomposition`, `isometricDetectorSchur_completedSquare` | `96b4d508d9866ce2b6c9017af6c7c04a84935a1c` |
| [AbstractCubicSchur.lean][L-cubic] | `cubic_schur_third_deriv`, `cubic_schur_third_deriv_response` (deferred) | `368eca8f4338ce2b23bfdfff2c84da6dd081579b` |
| [StoppingAlgebra.lean][L-tree] | `Observations.value`, `Observations.canCover`, `Observations.hasHighPath`, `Observations.value_le_iff_cover`, `Observations.lt_value_iff_highPath`, `Observations.no_cover_iff_highPath` | `8cdd39daf327bf7b7e1f04df09d9c5e0c59710d2` |
| [Verify.lean][L-verify] | Round 6 independent type/axiom audit surface | `00ec13ccc34ce6cd038f1ae5be0b4130725a2da0` |

### Source and review limitations

The build plan is grounded in the inspected pinned Lean files, RH repository reuse and theorem crosswalks, paper inventories, selected attached PDF text and existing Rust source/CI records. The revision replaces the unpinned master-manuscript allusion with the pinned XXVIII and `MomentSliceCoordinates` references. Later-paper references XXVIII–XXX and the full Paper XXVI synthesis remain contextual anchors; their archived identities and the applicable source crosswalk were checked, not a fresh line-by-line reproof or fresh reading of every PDF. The direct extraction references are the exact finite Lean declarations. Where the mathematical source is not an actual theorem about Rust arithmetic, the plan labels the bridge explicitly. The source selection is deliberately conservative and does not import draft RH terminal changes into this library.

No new local Rust compilation, independent specialist mathematical review, or benchmark is claimed by this revision. The earlier development environment lacked a Rust compiler; this revision does not rely on a local Rust build. The hosted successes in §2 and the Python mathematical-model checks in §12 are separate evidence with different scopes. The planned PR numbering, module boundaries, version increments, and proposed gates are design choices, not existing merged changes. This document does not modify either repository.

## 11. Immediate execution instruction

Begin with H01–H11 (including G01–G07 in §6.1) on a qualification branch stacked on PR #2 (or a reviewed successor if the base moves). Refresh the current GitHub head and CI identities first. Do not introduce the remaining modules to satisfy a checklist while the arithmetic foundation is unqualified. After the foundation gates are satisfied, follow PRs 4–10 in dependency order, admitting only independently specified ordinary mathematical operations. If a source premise cannot be verified or specialized, leave that operation deferred and record the blocker rather than substituting a superficially similar algorithm.


## 12. Revision audit and correction ledger

**Historical disposition (revision 1.1):** specification revised; implementation qualification remains open. No repository files, PR states, licenses, publication permissions or CI settings were changed during that review. The following ledger records the 1.1 audit; the graph-specific revisions are recorded separately in §12.3 and §12.4.

| Finding | Correction in revision 1.1 | Implementation disposition |
|---|---|---|
| R01 — Stale CI snapshot | Refreshed the two existing PRs and their job-level outcomes; kept pending jobs explicit | Full qualification remains open |
| R02 — Inconsistent qualification order | Defined how a stacked hardening PR and the combined integration tree are qualified without a circular dependency | PR 3 work not started by this document |
| R03 — Bounded-rational arithmetic scope | Added the cross-product bound and distinguished binary operations from accumulated expressions | Retain explicit checked arithmetic |
| R04 — Avoidable interval rejection | Recorded `i64::MIN` point-interval self-division as a known supported-domain limitation | Preserve a regression or review a repair |
| R05 — Transferable certificate ambiguity | Identified `Verdict::Certified` as a public result label; separated exact and interval certification | Replayable records and interval guarantees require separate admission |
| R06 — Generic versus source-specific math | Linked paper anchors directly, narrowed module-level relation claims, and removed an unpinned manuscript reference | Each operation still needs its own implementation bridge |
| R07 — Normalization ambiguity | Added A41 and the exact rank-one-defect and identity-shift source references, marked context only | No native source implementation required |
| R08 — Resource/shape gaps | Clarified zero-size dimensions, product complexity, workspace and topology rules | Test and review future algorithms |
| R09 — Weak enforcement | Strengthened dependency declaration/graph, allocator, MSRV, CI tree identity and packaging qualification requirements | CI policy is planned, not installed |
| R10 — Reference versus independent review | Distinguished independent arithmetic implementations, model checks, Rust execution and independent specialist review | Independent review remains open |
| R11 — Proofreading | Consistent version/scope language, relation classification, page labels and exact links; retained the original plan structure | Editorial review complete |

### 12.1 Checks actually performed in revision 1.1

- Reopened the v1.0 Markdown and inspected its complete sections, tables, code block and source reference definitions.
- Re-fetched all 16 original Lean source files and matched the listed Git blob identities and declaration names; re-fetched the two added contextual sources. Checked the original nine other source/research-document paths and the 14 original manuscript paths in the pinned archive. Matched ten original attached PDF byte identities to the remote Git blobs and checked their relevant title/statement locations using text extraction. Also matched the added A41 PDF and checked its cited theorem locations. The other four original PDFs are metadata/crosswalk checks only.
- Refreshed Rust main, PR #1 and PR #2 and the two workflow job lists. At the 1.1 inspection PR #1 reference/portability and Linux passed, macOS and Windows were queued; PR #2 Windows passed, Linux, macOS and reference/portability were queued. The updated §2 observation is revision 1.3, not a fresh qualification of the integrated tree.
- Executed an independent Python mathematical model of the current bounded rational arithmetic and compared with `fractions.Fraction`: 88 distinct canonical values, 30,976 binary-operation cases, comprising 14,859 exact representable answers, 16,029 correctly classified unrepresentable results and 88 rejected zero divisors.
- Tested closed-interval endpoint containment on 784 pairs of small intervals, with 24,192 sampled arithmetic containment checks and 448 denominator intervals containing zero. Reproduced the point-interval `MIN/MIN` reciprocal limitation separately.
- Checked the exact shifted-factor sufficient condition on 38,400 small real-symmetric 2-by-2 matrix/factor/shift cases using an independent Sylvester criterion: 480 accepted proposals, all positive definite; 4,620 positive-definite cases with an inconclusive proposal. This deliberately tests soundness, not completeness.

The model calculations were executed with Python exact integers and fractions, not the Rust crate. Finite test cases do not prove all-input implementation correctness. No claim of a fresh Lean replay or exhaustive paper proof review is made. The full release checklist remains open.

### 12.2 Revision 1.1 source identity

Input artifact: `Riemann_Encabulator_BUILD_PLAN_v1_0.md`  
Input SHA-256: `54e9983260f55ac97a2f923f7ffba8d0d3bc804f72766933c0c943c0ab2ec3d8`  
This revision: `Riemann_Encabulator_BUILD_PLAN_v1_1_PROOFREAD.md`.

### 12.3 Revision 1.2 — graph specification change record

Input artifact: `Riemann_Encabulator_BUILD_PLAN_v1_1_PROOFREAD.md`  
Input SHA-256: `49ae31629b67a2b04521f6087eeb43eb2c357063911388e292d14c17d7264eb3`  
This revision: `Riemann_Encabulator_BUILD_PLAN_v1_2_REKG_LITE.md`.

- Reopened the actual 1.1 Markdown and integrated a new normative §6.1 instead of replacing its mathematical module anchors or previous audit. The existing conceptual registry example is explicitly non-normative to avoid conflicting schemas.
- Retrieved the original RHKG guide and documentation authority policy from the exact §2 extraction pin: `research/RHRC/graph/README.md`, blob `e564bec72dcfa6216a39619dc0a25a5a1ce0954d`; `research/RHRC/DOCUMENTATION_AUTHORITY.md`, blob `7071b6941720667dd3cd3098b3358afdd6113e39`. These are design-policy references, not mathematical theorem sources.
- Design decisions: five node kinds with dependencies as typed edges; four small authored registries; generated graph under ignored `target/`; no graph database, whole-project compiler graph or research-governance runtime; no graph edges that grant proof authority. G01–G07 extend the existing hardening PR rather than create a new feature branch requirement.
- Historical CI snapshots and model-check results are preserved from revision 1.1; they were not rerun or refreshed for this documentation change. The new schema, seed gate catalog and commands are planned, not implemented or qualified; the migration, validator tests, API coverage review and actual authenticated receipt reconciliation remain implementation work. No repository files, branches, settings or publication state were modified.

### 12.4 Revision 1.3 — REKG-Lite audit and correction record

Input artifact: `Riemann_Encabulator_BUILD_PLAN_v1_2_REKG_LITE.md`  
Input SHA-256: `74f1f4c895e5714da3cbe3a435ebdb4ea65bd68276280ce7763a5863ad58af68`  
This revision: `Riemann_Encabulator_BUILD_PLAN_v1_3_REKG_LITE_AUDITED.md`.

| Finding | Correction | Implementation disposition |
|---|---|---|
| G-A01 — Release-scope vacuity | Require nonempty complete selected API at release; review actual packaged exports | Required review, not implemented |
| G-A02 — Missing positive-case inventory | Add explicit reference-case records within contract registry and exact E3 coverage | Required tests and receipt mapping |
| G-A03 — Unbound check IDs | Add small reviewed check catalog inside existing gate registry, with fixed procedure locators | No registry-driven execution |
| G-A04 — Ambiguous receipt coverage | Per-unit conjunction, separate global scope, reject overlapping matching records and check actual job/attempt/case scope | Offline report only; external authentication required |
| G-A05 — Multi-platform identity ambiguity | Move compiler/target/job detail to check rows and bind each to the identified run/attempt | Require actual execution receipts |
| G-A06 — Unspecified overlay/authentication | Closed output schema, deterministic outcomes, no authenticated PASS from offline tool, no exit-code qualification | Manual independent reconciliation remains mandatory |
| G-A07 — Structural false coverage | Duplicate identities, exclusive anchor roles, reciprocal DEFERRED state, implemented source and control inventory checks | Structural controls required |
| G-A08 — Stale or interrupted generation | Bind validator/schema inputs, checked commit/tree, committed input bytes and dirty state; LF checkout policy, completion marker and overlay invalidation; safe output boundaries | Deterministic generation and corruption tests required |
| G-A09 — Circular admission or self-receipt | Distinguish integration and final release gates; graph generation before evidence; reporter does not attest itself | Stage checks independently |
| G-A10 — Migration/example ambiguity | Legacy `rust` row receives a new stable ID; conceptual example is not an existing claim ID | Account for four real legacy rows |
| G-A11 — Complexity and excess scope | Limit cycle reporting, keep five node kinds/nine relation types, no new authored registry file or Rust dependency | Review budget, not LOC-based acceptance |
| G-A12 — Historical status and editorial consistency | Refresh §2; preserve 1.1 model counts/CI snapshot as historical; retain original source matrix and links | Full hosted qualification remains pending |

Audit method and limitations: reopened the complete v1.2 Markdown and compared the 1.1/1.2 source-anchor matrix and pinned reference definitions. Verified the earlier two document hashes against the actual local files. Refreshed PR #1 and PR #2 metadata and actual workflow job lists (46265621040, 46266473794) at the original heads. Reviewed graph schemas, stage transitions, source/receipt identity, coverage, deterministic generation and release admission for logical consistency. The source bibliography and module matrix are preserved; this is not a fresh review of every Lean proof or manuscript. Prior exact Python arithmetic model counts are historical, not rerun here. This revision does not implement REKG-Lite, run Rust tests, authenticate receipts, change any repository or qualify any release. The new fields and rules are pre-implementation design decisions for G01–G07; the existing tooling budget is a soft review guardrail.

[rhkg-guide]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/research/RHRC/graph/README.md
[rhkg-authority]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/research/RHRC/DOCUMENTATION_AUTHORITY.md
[reuse]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/REUSABLE_COMPONENTS.md
[results]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/RESULTS_AND_FORMALIZATION.md
[examples]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/EXAMPLES.md
[repro]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/REPRODUCIBILITY.md
[archive21]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/README.md
[archive26]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-26/README.md
[reference-examples]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/examples/exact_examples.py
[frontier]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/research/RHRC/integration/opica_round4/arithmetic_frontier/BUILD_SPEC.md
[round6]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/research/RHRC/integration/opica_round6/README.md
[L-cert]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound4/ArithmeticFrontier/FiniteCertificateSoundness.lean
[L-weighted]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound6/PrimeFactorPaths/FiniteWeightedGram.lean
[L-energy]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound6/PrimeFactorPaths/FiniteSelectorEnergy.lean
[L-paritydef]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound6/PrimeFactorPaths/ParityDeficitProduct.lean
[L-gram]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/ExceptionalZero/ProbeGramNegativity.lean
[L-completion]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/CodimOneMatrixCompletion.lean
[L-boundary]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/BoundaryFlatProjection.lean
[L-nested]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/NestedFinite.lean
[L-metric]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound4/ArithmeticFrontier/MomentSliceCoordinates.lean
[L-bridge]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound5/ParityMomentBridge.lean
[L-local]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICA/LocalQuotients.lean
[L-kernel]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound3/KernelSafeSchur.lean
[L-isometric]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/IsometricDetectorSchur.lean
[L-cubic]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/AbstractCubicSchur.lean
[L-tree]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound6/PrimeFactorPaths/StoppingAlgebra.lean
[L-verify]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/OPICARound6/PrimeFactorPaths/Verify.lean
[P-gram]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Explicit_Gram_Witnesses_Off_Critical_Pair_Blocks_2026-08-25_v1_2_PROOFREAD.pdf
[P-defect]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Scalar_Defect_Reduction_Finite_Weil_CCM_Dictionaries_2026-08-30_v0_1_PROOFREAD.pdf
[P-boundary]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Persistent_Finite_Detection_Off_Critical_Zeros_Weil_CCM_2026-09-03_v0_2.pdf
[P-jets]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Moment_Jet_Rigidity_Weil_CCM_2026-09-19_v0_2.pdf
[P-cubic]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/First_Bad_Cubic_Rigidity_Weil_CCM_2026-09-08_v0_2.pdf
[P-zero]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Zero_Shift_Source_Rigidity_Weil_CCM_2026-09-10_v0_3.pdf
[P-22]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Paper_XXII_Exact_Ground_Arithmetic_Branch_Complete_Source_Rigidity_v0_1.pdf
[P-26]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Paper_XXVI_Regular_Quartic_Spectral_Flow_Schur_Inertia_FINAL_v1_0.pdf
[P-curvature]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Inherited_Stationarity_Optimized_Schur_Curvature_Weil_CCM_2026-10-10_v0_3_MERGE_VERIFIED.pdf
[P-13]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Paper_XIII_Native_Causal_Probes_Finite_Gram_Certified_Regional_Exclusion_2026-10-27_v0_2_PROOFREAD.pdf
[P-15]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Paper_XV_Fixed_Causal_Filter_Four_Column_Certificate_v0_2_PROOFREAD.pdf
[P-28]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-26/Paper_XXVIII_Exact_Moment_Slice_Parity_Sequences_Cofinal_RH_Criteria_v0_2_PROOFREAD.pdf
[P-29]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-26/Paper_XXIX_Signed_Mobius_Survivor_Energies_Opposed_Parity_Stopping_Covers_v0_2_PROOFREAD.pdf
[P-30]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-26/Paper_XXX_Literal_Prime_Ramp_Normalization_Positive_Energy_Localization_v0_2_PROOFREAD.pdf
[L-tentdefect]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/DictionaryZeroSideTentDefect.lean
[L-normalization]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/Zeta23/CCM/SourceNormalizationRepair.lean
[P-normalization]: https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/papers/2026-11-21/Exact_Normalization_Reconciliation_Finite_Weil_CCM_2026-08-31_v0_1_PROOFREAD.pdf

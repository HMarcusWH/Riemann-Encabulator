# Foundation hardening — qualification procedure

This increment implements the H01–H11/G01–G07 work from [BUILD_PLAN v1.3](BUILD_PLAN.md). Actual PR numbering changed after the documentation-only official demonstration PR. Parent: `72400b1624eb5f2f184e4223464cb2759b7c6266`, tree `21af7768aceed12c90e9b56c10a4c61c29a3d0f0`. Historical PR #2 passed its four jobs in [run 46266473794](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46266473794); that is not qualification of a new commit or merge tree. The exact pinned RH extraction source remains the one in BUILD_PLAN. No production mathematical operation is added here. The bounded interval reciprocal limitation is retained. No release or branch-protection change is requested.

## Review procedure

**E0 / DOMAIN-SPEC.** Review the actual exported API against `module_contracts.json` and `verification/soundness/core.md`, including all methods, relevant constants/types, public fields and variants, the Error re-export, and the distinction between implemented and planned rows. Check domains, empty shapes, strict versus non-strict conclusions, failure and mutation semantics. Do not infer semantic API completeness from a regular expression or graph inventory.

**E1 / SOURCE-AND-SPECIALIZATION.** Compare each changed source path, blob and full declaration at the immutable upstream pin. Check the operation-level argument and the exact mathematical premises. Paper and record anchors are context unless a primary declaration is explicitly specified. The migration is a correspondence review, not a fresh Lean proof run. Review the independently specified elementary rational and interval mathematics; do not pretend source theorem statements prove storage or arithmetic code.

**E2 / REPRESENTATION-AND-RESOURCE.** Review actual checked arithmetic, indexing, shape bounds, representation and overflow paths and the no-allocation core scope. Inspect imports and crate targets. The bare-metal compilation is only a compile result; host tests are not hardware tests. Confirm reference/negative fixture coverage, exact source and unchanged public mathematical semantics. Review all documented limitations, including MIN/MIN intermediate reciprocal rejection. Record review findings and the exact reviewed commit/tree.

**E3–E5.** Use the fixed CI workflow and the check catalogue in `acceptance_gates.json`. All 43 REF cases must be individually visible in the normal/optimized independent Python output and Rust test output. Confirm every mapped negative-control test ran on the actual checked commit. Review each OS debug/release run, bare-metal compile, actual Rust 1.85.0 minimum-version check, dependency/format/lint/docs/package policy and graph validation/reproducibility. A queued, canceled, failed or skipped result is not success. CI's structural artifact contains an intentionally unqualified empty-receipt report. It never certifies arithmetic. The separate always-run Evidence report obtains preceding job outcomes from the run/attempt-specific Actions API, records the real checked source and graph digest and aggregate prerequisites, and leaves absent outcomes explicit. Its own final outcome is inspected separately. This inventory is not a gate receipt: the reviewer reconciles each check, job ID, profile, covered operation/reference/control ID and artifact against actual authenticated run records, including the PR head/base and actual checked commit/tree. Do not turn a synthetic test receipt into a real receipt. `status` reports only shape and scope, and never authenticates a result.

**E6 / INDEPENDENT-REPRODUCTION.** A separate reviewer independently reviews and reproduces the chosen release candidate, not merely the source graph or a historical successful test. This is a later release requirement, not an automatic integration prerequisite or a self-attested claim.

## Release review

**API:** review the actual package and exported surface against all implemented release-selected operation/type contracts. All shipped operations must be selected; an empty selection cannot qualify. Planned operations are not packaged public APIs. **Provenance:** preserve the pinned paper/source identity, license and applicable upstream attribution, and verify any new or changed anchors. **Authorization:** review actual package and licensing, crate availability and explicit publication permission. `publish = false` remains in force. Never use a passing offline status command as release authorization.

## Legacy four-row migration

| Legacy `rust` value | New contract | Review boundary |
| --- | --- | --- |
| `gram::weighted_gram` | `ctr:GRAM-WEIGHTED` | Split the old namespace into exact `FiniteWeightedGram.energy` and `.cross` primary declarations; signed weights retained. |
| `energy::weighted_positive_square_sum` | `ctr:ENERGY-POSITIVE` | ADAPTED context from `signed_weight_energy_comparison`: evaluation of one finite sum at polarity +1, not that comparison theorem. |
| `certificate::verify_positive_factor` | `ctr:CERT-INT-PD-001` | Exact `posDef_of_shifted_factor`, same source blob and more restrictive Rust domain; strict inequality. |
| `certificate::verify_nonpositive_witness` | `ctr:CERT-INT-WITNESS` | Exact `quad` definition and elementary refutation of strict PD at a nonzero vector with value <=0. Not the strict-negative nonnegativity theorem. |

The legacy map is preserved in Git history at the pinned parent. Every mapping retains the original source file and blob; no prior IDs or acceptance receipts are fabricated. The [current registry](../verification/theorem_map.json) records primary/context/consumer roles, and [core soundness](../verification/soundness/core.md) records the representation argument. This is not a claim of source-code proof extraction or independent specialist admission.

## Integration and evidence boundary

The candidate must complete current-head H01–H11 and G01–G07 review, reference and negative controls, build/policy/graph checks; the final release-only E6 and publication requirements remain later obligations. Use the full [audited build plan](BUILD_PLAN.md) for required acceptance. Branch protection and merge policy must be reviewed through the ordinary repository controls; this tooling changes neither. This document does not grant permission to merge incomplete checks. Requalify the integrated source tree after merge. The current candidate does not inherit a passing execution from any previous source identity, even if the mathematical Rust files are unchanged.

## Successor increments

The foundation case count of 43 in this historical procedure refers to the v0.2 shared fixture set and remains mandatory. The v0.3 candidate adds 53 mapped exact cases and fourteen operation-level controls in [extended algebra](../verification/soundness/extended_algebra.md). All current implemented reference-case IDs from both sets (96 for this candidate) must appear in normal and optimized Python and hosted Rust execution records; review the actual negative-control test mapping. The same E0–E6 procedures apply to each added contract and its exact checked revision. Source and test inventories, new declarations, amended check locators, evaluation order, representation failures, caller-buffer mutation, and degenerate shapes must be reviewed. No historical foundation receipt is a new v0.3 acceptance record. All mandatory CI lanes remain required, and publication remains disabled.

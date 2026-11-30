# Independent release-candidate review

**Status: independent review pending.** This is a procedure and record template, not a completed review or an attestation by the implementation author. Review the exact checked commit, not a moving branch or a historical green run.

## Reproduction

1. Select an exact candidate commit and tree. Record both Git object identities, the package version, graph digest, CI run/attempt, toolchain, platform and review date. Verify a clean checkout and the independently obtained source and artifact identities.
2. Read [API.md](API.md), [SPEC.md](SPEC.md), [NUMERICS.md](NUMERICS.md), [LIMITATIONS.md](LIMITATIONS.md), [DEFERRED_OPERATIONS.md](DEFERRED_OPERATIONS.md) and the actual source and contract registries. Compare the frozen file inventory to the exact candidate. Treat a source census as a review aid, not a compiler-complete inventory.
3. Reproduce normal and optimized reference checks, Rust debug/release tests on the claimed platforms, minimum supported compiler, documentation, formatting, lint, package staging, graph validation and graph reproducibility using the current workflow's commands. Distinguish bare-metal compile-only evidence from execution evidence.
4. Independently review the finite mathematical premises and checked arithmetic, shape/indexing, workspace and failure behavior. Examine the pinned source declarations where used. The source identity audit alone is not a proof of the theorem or of Rust correctness.
5. Download the eight replay JSON files and the original outcome artifact from the same exact CI attempt. Validate their origin and archive digests independently. Follow the [reconciliation procedure](RELEASE_QUALIFICATION.md). Inspect the actual step outcomes, benchmark records and artifact upload receipts; the reporting job does not attest itself. Check the 279 case IDs in each reference/host profile and the 65 mapped controls in each host profile (35 distinct named control tests). Reject missing, skipped, duplicated, stale, failed or ambiguous results.
6. Record an explicit disposition for each selected contract and each global gate. Attach exact references to findings and evidence; do not accept a blanket checkmark. Reopen the review for every changed candidate identity.

## Review record (blank until independently completed)

| Field | Required reviewer input |
| --- | --- |
| Reviewer identity and independence | Pending |
| Review date and scope | Pending |
| Checked repository, commit and tree | Pending |
| Graph SHA-256 | Pending |
| Run ID and run attempt | Pending |
| Toolchain and reproduced targets | Pending |
| Independently obtained artifact references and digests | Pending |
| Contract-by-contract E0–E6 findings and dispositions | Pending |
| Global gate findings and unresolved limitations | Pending |
| API, ownership, license and notice review | Pending |
| Final reviewer decision and attributable signed review reference | Pending |

The owner must separately confirm release authorization, crate-name availability and publication eligibility. This review procedure, automated evidence capture and structural reconciliation cannot approve on their own. `publish = false` remains in force. A stable version change is a different candidate and requires fresh evidence.

## Expanded technical reproduction

The [complete qualification workflow](COMPLETE_QUALIFICATION.md) automates the technical portion of reproduction. Independently obtain all fourteen output ZIPs for the chosen successful full run and verify the actual thirteen job conclusions, including the final reporter. Inspect compiler-derived signature/lifetime metadata, the external consumer probes, deterministic replay and source identities. A provider-confirmed technical report is not a substitute for the independent review record above.

## Cold-start usability review

Ask a reader unfamiliar with the research and internal qualification workflow to follow the exact candidate's consumer documentation, without author guidance. Record the actual platform, package/source identity, Rust version, time and difficulties. The reader should:

1. Identify the library's purpose and current release status, acquire the exact source/package, create a separate Cargo consumer and obtain the exact fraction result 5/6.
2. Find and run a rational matrix or certificate recipe, interpret the result, and correctly distinguish an inconclusive certificate from a refutation.
3. Identify the exact caller-owned workspace and rejection semantics, then deliberately trigger a documented invalid input without treating the error as a mathematical value.
4. Locate the API declaration, mathematical contract and appropriate pinned Lean declaration or independent local justification for the chosen operation.
5. Find the license, attribution and numerical limitations.

| Field | Reviewer record |
| --- | --- |
| Reader, date and independence from document author | Pending |
| Source/package and exact toolchain identity | Pending |
| Completion of first program and observed output | Pending |
| Second recipe, result and error interpretation | Pending |
| Workspace and proof-navigation observations | Pending |
| Broken or ambiguous steps and remediation | Pending |
| Usability disposition and attributable review reference | Pending |

Automated compilation of the canonical snippets is not a substitute for this human navigation test, and this test is not a substitute for E0–E6 mathematical and implementation review.


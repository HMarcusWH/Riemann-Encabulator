# Release qualification inventory (v0.9 candidate)

The selected finite mathematics modules are implemented in v0.7. The v0.9 increment is an interface, example, measurement and evidence-preparation increment, not an independently accepted release. The authoritative release checklist is [BUILD_PLAN v1.3](BUILD_PLAN.md), section 8.

## Current-candidate review packet

- [API inventory](../verification/api_inventory.json): source-authored declarations, grouped type members and explicit/derived trait implementations; exact audited file blob identities.
- [API and resource inventory](API.md): representation, caller storage, failure behavior, public symbol mapping and review boundary.
- [Operation registry](../verification/module_contracts.json), [source registry](../verification/theorem_map.json), [negative controls](../verification/counterexamples.json) and [required gates](../verification/acceptance_gates.json): the existing REKG-Lite authority. These remain separate from the API census and measurement data.
- [Benchmark protocol](PERFORMANCE.md): supplementary independent correctness examples and actual host measurement procedure.
- Current CI artifacts: structural graph and digest, actual job outcome inventory, benchmark record, and per-contract `qualification-inventory.json` in the outcome artifact. The latter is produced by [qualification_inventory.py](../verification/qualification_inventory.py) from the exact checked tree, graph digest and actual preceding job outcomes. It includes required review and check locators, reference IDs, negative-control records and job context for each selected contract and global gate.

The generated inventory deliberately marks automated entries `UNAUTHENTICATED_JOB_CONTEXT`, human checks `REVIEW_PENDING`, and release `BLOCKED` / `NOT_AUTHENTICATED`. A job conclusion is coarse evidence, not proof that each mapped case/check has been independently reconciled. No receipt is fabricated. It is necessary to review actual logs and artifacts for the current attempt, confirm their coverage and authenticity, and obtain the independent review. The original offline receipt validator and outcome reporting remain fail-closed. A green benchmark is not release authorization.

## Admission boundaries

| Gate level | Required evidence | Current v0.9 disposition |
|---|---|---|
| E0 | Domain and specification review | Operation contracts available; review pending |
| E1 | Pinned source and mathematical specialization | Anchors and local arguments available; review pending |
| E2 | Representation, indexing, mutation and resource review | Contracts and source census available; independent review pending |
| E3 | Exact normal/optimized reference and Rust fixture records | Require current candidate run and case reconciliation |
| E4 | Negative controls | Require current candidate run and test reconciliation |
| E5 | Current multi-platform tests and repository policy | Require current candidate and integrated run; compile-only target separately labeled |
| E6 | Independent reproduction, API coverage, provenance/license and explicit release authorization | Not authenticated; review pending |

A complete selected module inventory is not a complete scientific or release proof. The API checker is a conservative source census, pinned to exact reviewed bytes; it is not a Rust grammar parser, compiler proof of API coverage, or independent reviewer. Compiler-derived blanket/auto traits, ABI, layout, debug text and stable hash digests are not individually promised by the pre-release API. Any changes to the proposed stable scope, representation or semantics require explicit review and new evidence.

No optional integer Charges extension, analytic/source-specific module, interval-valued matrix certificate or general solver is admitted. Release admission must record disposition of all deferred operations in the audited plan and must verify actual provenance, license and notices, crate-name availability and owner authorization. `publish = false` is unchanged. No release tag or publication is authorized by this increment.

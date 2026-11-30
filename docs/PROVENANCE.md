# Mathematical provenance

The original research repository is [Zeta23](https://github.com/HMarcusWH/zeta-23-lean), pinned for this extraction at [d649f57310bb05a306d3d488ba019e4ab45b0b20](https://github.com/HMarcusWH/zeta-23-lean/tree/d649f57310bb05a306d3d488ba019e4ab45b0b20).

The [reuse catalogue](https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/REUSABLE_COMPONENTS.md) distinguishes portable finite algebra from source-dependent and noncomputable constructions. The machine-readable [theorem map](../verification/theorem_map.json) identifies the exact reference files and blobs. It is a source correspondence record, not a proof of Rust correctness.

The Rust implementation is a fresh bounded finite-integer and rational implementation of the stated mathematical operations. No upstream Lean source, arithmetic proof tree, binary, or research runtime is vendored. The worked examples and formulas are credited to their source. The original project license and attribution should be consulted before copying any additional code.

The existing repository's Apache-2.0 license is retained. No dual-licensing decision or third-party endorsement is implied.

The 0.2 rational and closed-interval types are independently specified elementary arithmetic, not extracted Lean declarations. Their specification is in [SPEC](SPEC.md), with independent Python Fraction fixtures. The theorem map for the original finite core remains unchanged.

## REKG-Lite migration

The legacy four-row source correspondence map is preserved in Git history. Its operation-level migration is recorded in [FOUNDATION_QUALIFICATION](FOUNDATION_QUALIFICATION.md). The new [structural registry](../verification/theorem_map.json) retains the original extraction pin and exact blob identities, distinguishes primary, contextual and consumer anchors, and links the separate [contracts](../verification/module_contracts.json). The [architecture guide](ARCHITECTURE.md) describes the offline graph; it cannot authenticate a CI run, promote a mathematical claim or verify Rust by association.

## Release-candidate source identity audit

At the merged v0.9 basis `89d0620a5e47176509239c91b1a048cc924157da`, all 31 registered source records (19 distinct upstream paths) were compared to the exact upstream Git tree at `d649f57310bb05a306d3d488ba019e4ab45b0b20`. Every registered blob identity matched. The referenced Lean and research-record text files were fetched at the pin and their blob identities matched; declaration names were located in the Lean text. Manuscript PDF identities were checked against the archive tree, not by an independent re-reading of the manuscripts. This is a source identity and location check, not independent proof or licensing review. The complete pin inventory is retained in [theorem_map.json](../verification/theorem_map.json) and frozen by [release_scope.json](../verification/release_scope.json).

The upstream [LICENSE](https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/LICENSE) (blob `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64`) is Apache-2.0. The upstream [NOTICE](https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/NOTICE) (blob `8de3803673ccab52dd029d6b9942f4f410c57fe4`) credits Anthropic, PBC and derived contributions from PrimeNumberTheoremAnd and mathlib. The original local LICENSE and NOTICE are unchanged; no upstream Lean source or dependencies are added. The actual ownership and sufficiency of attribution require independent owner/reviewer confirmation. A public crate-name lookup was inconclusive; current availability must be verified before any publication authorization. No registry reservation, publishing or licensing change has been attempted.

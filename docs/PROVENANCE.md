# Mathematical provenance

The original research repository is [Zeta23](https://github.com/HMarcusWH/zeta-23-lean), pinned for this extraction at [d649f57310bb05a306d3d488ba019e4ab45b0b20](https://github.com/HMarcusWH/zeta-23-lean/tree/d649f57310bb05a306d3d488ba019e4ab45b0b20).

The [reuse catalogue](https://github.com/HMarcusWH/zeta-23-lean/blob/d649f57310bb05a306d3d488ba019e4ab45b0b20/docs/REUSABLE_COMPONENTS.md) distinguishes portable finite algebra from source-dependent and noncomputable constructions. The machine-readable [theorem map](../verification/theorem_map.json) identifies the exact reference files and blobs. It is a source correspondence record, not a proof of Rust correctness.

The Rust implementation is a fresh finite-integer implementation of the stated mathematical operations. No upstream Lean source, arithmetic proof tree, binary, or research runtime is vendored. The worked examples and formulas are credited to their source. The original project license and attribution should be consulted before copying any additional code.

The existing repository's Apache-2.0 license is retained. No dual-licensing decision or third-party endorsement is implied.

The 0.2 rational and closed-interval types are independently specified elementary arithmetic, not extracted Lean declarations. Their specification is in [SPEC](SPEC.md), with independent Python Fraction fixtures. The theorem map for the original finite core remains unchanged.

## REKG-Lite migration

The legacy four-row source correspondence map is preserved in Git history. Its operation-level migration is recorded in [FOUNDATION_QUALIFICATION](FOUNDATION_QUALIFICATION.md). The new [structural registry](../verification/theorem_map.json) retains the original extraction pin and exact blob identities, distinguishes primary, contextual and consumer anchors, and links the separate [contracts](../verification/module_contracts.json). The [architecture guide](ARCHITECTURE.md) describes the offline graph; it cannot authenticate a CI run, promote a mathematical claim or verify Rust by association.

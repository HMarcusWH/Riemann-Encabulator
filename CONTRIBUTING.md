# Contributing

Keep the core free of external dependencies, unsafe code and required allocation. State exact mathematical preconditions and supported input representations. Do not add a numerical certificate without an independently reviewable soundness argument and rejection tests.

Use focused pull requests. Keep tests and the theorem map aligned with any changes to mathematical statements. Run the pinned Cargo checks and standard-library reference checks before review. Do not treat an inconclusive check as a refutation or a historical passing run as a current-head receipt.

For changes to a public operation, maintain its [mathematical contract](verification/module_contracts.json), exact source correspondence, reference cases and negative controls. Run the [REKG-Lite commands](docs/ARCHITECTURE.md), independent reference checks and the complete pinned CI. Use the [foundation qualification procedure](docs/FOUNDATION_QUALIFICATION.md) to distinguish structural evidence from actual execution and independent review. Never commit generated graph products, synthetic receipt fixtures as real evidence, or secrets. Keep the audited build plan and approved technical demonstration intact unless a reviewed documentation revision is requested.

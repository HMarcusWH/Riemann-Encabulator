# Contributing

Start with the [architecture](docs/ARCHITECTURE.md), [API reference](docs/API.md) and [complete qualification workflow](docs/COMPLETE_QUALIFICATION.md). The core remains a single dependency-free no_std Rust library, forbidding unsafe code and requiring no heap allocation.

## Development checks

With the pinned Rust toolchain, Git and Python 3.12 or newer, run:

```sh
cargo +1.85.1 fmt --all -- --check
cargo +1.85.1 clippy --offline --locked --all-targets -- -D warnings
cargo +1.85.1 test --offline --locked --all-targets
cargo +1.85.1 test --offline --locked --release --all-targets
python3 -B verification/reference.py
python3 -B -O verification/reference.py
python3 -B verification/check_graph.py validate
python3 -B verification/check_api.py
python3 -B verification/check_policy.py links
python3 -B verification/check_docs.py
python3 -B verification/test_docs.py
python3 -B -O verification/test_docs.py
python3 -B verification/check_policy.py package
```

The complete hosted workflow additionally verifies the actual CI evidence, compiler-derived public interface, external consumer, exact guide recipes and clean reproduction. Local runs alone cannot produce a current authenticated release receipt.

## Change rules

Use focused pull requests. Preserve all frozen files and pinned source roles unless a separately reviewed scope change is authorized. Any new mathematical operation requires a precise proposition, supported domain, representation and error/resource/mutation contracts, independent exact cases and rejection tests. Keep the existing source-authored API inventory and compiler audit aligned.

Documentation recipes have one canonical marked Rust program and expected stdout. Add or update the explicit recipe inventory, cookbook navigation and acceptance controls together; do not silently remove coverage. Do not duplicate snippets that can diverge or edit frozen Rust examples simply to change wording. Use the consumer package allowlist and verify all local links in that package.

Do not commit generated graph products, fabricated receipts or secrets. Independent review, licensing and release authorization remain separate. See [release review](docs/INDEPENDENT_REVIEW.md) and [history](docs/HISTORY.md).

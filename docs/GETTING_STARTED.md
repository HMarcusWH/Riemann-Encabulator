# Getting started

## Prerequisites

- Rust 1.85 or later. These instructions use Rust 1.85.1, the pinned development toolchain, through [rustup](https://rustup.rs/).
- Git if acquiring the source repository. Use a standard terminal or PowerShell.
- No external Rust dependency, Python, Lean, or extra native numerical library is required for a normal consumer build. Python 3.12+ is for repository verification only.

## Install from a local checkout

Follow the [quick start](../README.md#quick-start) to clone the reviewed example revision and create a separate binary package. Keep the two directories as siblings. Add the dependency to the existing Cargo.toml dependencies table; do not create a second dependencies table.

If you already have an application, point the path at your local Encabulator checkout instead. The version requirement `=1.0.0-rc.1` ensures that Cargo rejects a different declared package version. It does not authenticate the checked-out Git source: separately verify its commit.

An alternative is a Git dependency pinned to an exact existing revision:

```toml
riemann-encabulator = { git = "https://github.com/HMarcusWH/Riemann-Encabulator.git", rev = "449a1995eaac0a523e8fcb18494e27e827f6c554", version = "=1.0.0-rc.1" }
```

The first fetch of a Git dependency needs network access. Generate and retain Cargo.lock, then use offline, locked builds once the toolchain and source are available. These examples intentionally use the merged PR #13 source, whose frozen library matches this guide. For a release-candidate reproduction or cold-start review, substitute the exact commit identified by the candidate's qualification record. When selecting a different revision, check its version and qualification independently. There is no crates.io installation instruction until actual publication.

## Your first program

Use the complete [fraction addition program](../README.md#your-first-exact-calculation), save it as src/main.rs, and run the two commands under the example. The exact output is `5/6`.

The question mark operator propagates errors. The resulting program returns `Result<(), Error>` so an invalid input or overflow is not silently treated as a number. The library uses `checked_add` rather than overloading the ordinary arithmetic operators.

## Run the supplied examples

From the repository checkout (not the consumer project):

```sh
cargo +1.85.1 run --offline --locked --example rational_arithmetic
cargo +1.85.1 run --offline --locked --example matrix_algebra
cargo +1.85.1 run --offline --locked --example matrix_certification
cargo +1.85.1 run --offline --locked --example polynomial_interpolation
cargo +1.85.1 run --offline --locked --example finite_tree
cargo +1.85.1 test --offline --locked
cargo +1.85.1 doc --offline --locked --no-deps
```

The [cookbook](COOKBOOK.md) includes additional complete programs covering all twelve public modules. Copy a recipe's Rust block into the consumer's src/main.rs and run the consumer again. The subsequent text block is its expected stdout, not part of the Rust program.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Cargo cannot find the package | Confirm the local path is relative to the consumer's Cargo.toml, or that the pinned Git dependency has been fetched |
| Offline acquisition fails | Fetch the Git source or provision the required Rust toolchain first |
| Lockfile missing or stale | Generate it for the consumer, review the dependency graph, then build with --locked |
| Import fails | Cargo package name is riemann-encabulator; Rust import is riemann_encabulator |
| DimensionMismatch | Check shapes, slice lengths and exact output/scratch lengths |
| InvalidDomain | Inspect the mathematical premise (positive denominator, distinct nodes, nonzero witness, etc.) |
| Overflow | The fixed representation or a required intermediate is insufficient; do not reinterpret it as a numerical answer |
| Inconclusive | The supplied certificate/witness did not prove the target proposition; it is not an arithmetic error or a refutation |

Continue with [arithmetic and intervals](guide/01-arithmetic-and-intervals.md) or choose a problem from the [cookbook](COOKBOOK.md).

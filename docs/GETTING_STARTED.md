# Getting started

## Prerequisites

- Rust 1.85 or later. These instructions use Rust 1.85.1, the pinned development toolchain, through [rustup](https://rustup.rs/).
- Git if acquiring the source repository. Use a standard terminal or PowerShell. Commands assume a working Rust host linker: the usual MSVC C++ build tools for a Windows MSVC target, Xcode Command Line Tools on macOS, or the distribution's C toolchain/linker on Linux. Follow the Rust installation instructions for your target. A bare-metal build has different platform requirements.
- No external Rust dependency, Python, Lean, or extra native numerical library is required for a normal consumer build. Python 3.12+ is for repository verification only.

## Install from crates.io

Check the [registry listing for `1.0.0-rc.1`](https://crates.io/crates/riemann-encabulator/1.0.0-rc.1). When the version is available, follow the [crates.io quick start](../README.md#use-cratesio). The exact requirement selects the prerelease. The first dependency fetch requires registry access. Keep the generated `Cargo.lock` and run `cargo run --offline --locked` for subsequent builds with the cached dependencies.

## Install from a local checkout

Follow the [quick start](../README.md#quick-start) to clone the pinned onboarding baseline and create a separate edition-2021 binary package. Keep the two directories as siblings. Add the dependency to the existing Cargo.toml dependencies table; do not create a second dependencies table. Check the printed Git commit. The first clone and toolchain installation require network access; the subsequent local-path lockfile and execution can use the offline commands in the README.

If you already have an application, point the path at your local Encabulator checkout instead. The path is relative to that application's manifest, not to the current shell directory. The version requirement `=1.0.0-rc.1` ensures that Cargo rejects a different declared package version. It does not authenticate the checked-out Git source: separately verify its commit. If the application has other dependencies, provision those dependencies too; an offline build of this crate alone does not populate their caches. Keep your application's lockfile and review any dependency-resolution changes.

## Install from a pinned Git dependency

This alternative does not require the sibling library checkout. After installing Rust 1.85.1 and the host prerequisites, create a separate consumer (or use an existing application):

```sh
cargo +1.85.1 new encabulator-git-demo --edition 2021 --bin
cd encabulator-git-demo
```

Add the following to its existing `[dependencies]` table instead of the local-path entry:

```toml
riemann-encabulator = { git = "https://github.com/HMarcusWH/Riemann-Encabulator.git", rev = "4988a726410124a037d005a7b83b5af9e299c7a8", version = "=1.0.0-rc.1" }
```

Save the same complete [first-calculation program](../README.md#your-first-exact-calculation) in `src/main.rs`. The initial lockfile generation and fetch require network access. Then execute the offline, locked build:

```sh
cargo +1.85.1 generate-lockfile
cargo +1.85.1 fetch --locked
cargo +1.85.1 run --offline --locked
```

Expected first calculation: `5/6`. Retain Cargo.lock and check that its Git source revision matches the requested pin; the exact version alone is not a source identity. Do not mix the local-path and Git entries. For an existing application, review its resolved dependency graph and fetch its other dependencies as needed.

Both source-based routes use the same [integrated onboarding baseline](https://github.com/HMarcusWH/Riemann-Encabulator/tree/4988a726410124a037d005a7b83b5af9e299c7a8), with [technical qualification](https://github.com/HMarcusWH/Riemann-Encabulator/actions/runs/46516158352) for that exact source. The pin contains the user documentation, but its own README is a historical snapshot; continue with the guide you selected. For a release-candidate reproduction or cold-start review, substitute the exact commit identified by the external candidate qualification record in both routes as applicable, and read that candidate's documentation. When selecting a different revision, check its version and qualification independently.

## Your first program

Use the complete [fraction addition program](../README.md#your-first-exact-calculation), save it as src/main.rs, and follow the lockfile and run commands for your chosen acquisition route. The exact output is `5/6`.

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
| Cargo cannot find the package | Check the exact version on crates.io, the local path relative to the consumer's Cargo.toml, or the pinned Git revision for your chosen route |
| Native linker or compiler missing | Install the host build tools appropriate to your Rust target; this is not a mathematical error |
| Checkout or lockfile points to a different revision | Inspect the actual Git commit or resolved Git source and use the exact intended candidate; do not treat a matching package version as authentication |
| Offline acquisition fails | Fetch the Git source or provision the required Rust toolchain first |
| Lockfile missing or stale | Generate it for the consumer, review the dependency graph, then build with --locked |
| Import fails | Cargo package name is riemann-encabulator; Rust import is riemann_encabulator |
| DimensionMismatch | Check shapes, slice lengths and exact output/scratch lengths |
| InvalidDomain | Inspect the mathematical premise (positive denominator, distinct nodes, nonzero witness, etc.) |
| Overflow | The fixed representation or a required intermediate is insufficient; reject that computation, discard invalidated output and see the capacity guide. Do not reinterpret it as a numerical answer |
| Inconclusive | The supplied certificate/witness did not prove the target proposition; it is not an arithmetic error or a refutation |
| `Ok(false)` | A supplied equality, constraint or threshold is false; check the stated proposition before inferring anything stronger |
| Consumer allocation fails | Reject the workload or use an explicitly bounded alternative; allocation is the application's responsibility |

Continue with [arithmetic and intervals](guide/01-arithmetic-and-intervals.md) or choose a problem from the [cookbook](COOKBOOK.md). For exact size calculations, partially written outputs and error interpretation, use [errors and resources](guide/08-errors-and-resources.md).

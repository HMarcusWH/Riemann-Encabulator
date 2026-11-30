# Riemann Encabulator

**Exact finite mathematics for Rust.** A small, dependency-free library for checked integer and rational arithmetic, finite linear algebra, polynomial calculations, and verification of supplied mathematical certificates.

**Status:** 1.0.0-rc.1 (unpublished release candidate). The selected API is under qualification and independent review; there is no stable release or registry installation yet.

- Rust 1.85 minimum; development toolchain pinned to 1.85.1.
- `no_std`, no unsafe Rust, zero external Rust dependencies, no required heap allocation in the core.
- Exact results on success; invalid inputs and unrepresentable intermediate results are rejected.
- No Lean, Python, research runtime, or solver required to consume the library.

## Choose a task

| I want to… | Start here |
| --- | --- |
| Calculate with fractions or exact bounds | [Arithmetic and intervals](docs/guide/01-arithmetic-and-intervals.md) |
| Work with matrices and quadratic forms | [Matrices](docs/guide/02-matrices.md) |
| Compute weighted Gram forms or finite energies | [Gram and energy](docs/guide/03-gram-and-energy.md) |
| Verify a supplied positivity certificate or witness | [Certificates](docs/guide/04-certificates.md) |
| Interpolate, differentiate or check a polynomial | [Polynomials and coordinates](docs/guide/05-polynomials-and-basis.md) |
| Assemble blocks or check a Schur identity | [Blocks and Schur complements](docs/guide/06-blocks-and-schur.md) |
| Evaluate a static finite binary tree | [Finite trees](docs/guide/07-finite-trees.md) |
| Understand errors, memory and embedded use | [Errors and resources](docs/guide/08-errors-and-resources.md) |

## Quick start

Install Rust with rustup and Git first. For a reproducible trial, use the merged technical-qualification RC revision below. It contains the same frozen library used by this guide. The PR #13 tree passed complete automated qualification; independent admission and qualification of a later integrated candidate are separate.

```sh
rustup toolchain install 1.85.1 --profile minimal
git clone https://github.com/HMarcusWH/Riemann-Encabulator.git
git -C Riemann-Encabulator checkout --detach 449a1995eaac0a523e8fcb18494e27e827f6c554
cargo +1.85.1 new encabulator-demo --bin
cd encabulator-demo
```

Under the generated Cargo.toml's existing `[dependencies]` section, add:

```toml
riemann-encabulator = { path = "../Riemann-Encabulator", version = "=1.0.0-rc.1" }
```

The manifest name contains a hyphen; the Rust import name contains an underscore. Save the following complete program as `src/main.rs`.

### Your first exact calculation

Add two rational numbers without floating-point rounding.

<!-- recipe: first-calculation -->
```rust
use riemann_encabulator::{rational::Rational, Error};

fn main() -> Result<(), Error> {
    let a = Rational::new(1, 2)?;
    let b = Rational::new(1, 3)?;
    let sum = a.checked_add(b)?;
    assert_eq!(sum, Rational::new(5, 6)?);
    println!("{sum}");
    Ok(())
}
```

Expected output:

```text
5/6
```

Generate the consumer lockfile once, then run:

```sh
cargo +1.85.1 generate-lockfile --offline
cargo +1.85.1 run --offline --locked
```

For other acquisition methods and troubleshooting, see [Getting started](docs/GETTING_STARTED.md). First acquisition of the repository/toolchain requires network access; builds from the local source can be offline.

## Documentation

| Guide | Purpose |
| --- | --- |
| [Documentation home](docs/README.md) | Reading routes and the user guide |
| [Cookbook](docs/COOKBOOK.md) | Complete Rust recipes by problem |
| [API reference](docs/API.md) | Public interface, errors and resource contracts |
| [Mathematical specification](docs/SPEC.md) and [numerics](docs/NUMERICS.md) | Exact domains, representation and behavior |
| [Mathematical foundations](docs/MATHEMATICAL_FOUNDATIONS.md) | Every selected operation's mathematical justification, pinned Lean sources, research papers and fixture IDs |
| [Performance](docs/PERFORMANCE.md) | Fixed benchmark examples and limitations |
| [Provenance](docs/PROVENANCE.md) | Attribution and source history |
| [Limitations](docs/LIMITATIONS.md) | When this library is not appropriate |

## Use the right mathematical object

Rational values are bounded reduced i64 fractions with positive denominators, not arbitrary precision. Matrices borrow row-major data; operations that write arrays require exactly sized caller buffers. The numerical result is exact when every required intermediate is representable.

A failed supplied positivity factor is inconclusive, not a proof of indefiniteness. These checkers concern the exact represented matrix. They do not generate factors, solve systems, enclose measured data, or prove analytic theorems about zeta zeros.

## Development and research

The source repository also contains qualification tooling, independent review procedures and the original humorous technical demonstration. See the [repository](https://github.com/HMarcusWH/Riemann-Encabulator) for maintainer navigation and [the preserved original demonstration](https://github.com/HMarcusWH/Riemann-Encabulator/blob/5715232642c58e092aec90460bb92dbabf36b60d/README.md).

The selected mathematical results are useful independently of the scientific admission status of the original RH research. Formal source correspondence, checked Rust execution and independent review are separate evidence.

## License and citation

Apache-2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE), [citation](CITATION.cff), [provenance](docs/PROVENANCE.md) and [changelog](CHANGELOG.md). Cite the exact source revision.

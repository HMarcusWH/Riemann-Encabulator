# Architecture — bounded finite mathematics and REKG-Lite

The v0.2 crate remains independent of Lean at runtime. The nine source files implement bounded integer and rational operations, borrowed finite matrices, finite algebra, exact-data certificate checks, and rational intervals. The current certificate domain remains exact integer matrices. The [mathematical specification](SPEC.md), [numerical contracts](NUMERICS.md), and [operation-level argument](../verification/soundness/core.md) explain the limits.

REKG-Lite implements the host-only traceability view specified in [BUILD_PLAN v1.3](BUILD_PLAN.md), §6.1. The four authored JSON registries are the sole structural input authority; the receipt schema documents the separate evidence format. The validator reads tracked source and registry identities, not a compiler call graph. Dependencies are conservative review links. A `DIRECT` anchor is a specialization candidate, not a formal Rust proof. Planned or deferred entries are not exported features.

```sh
python3 -B verification/check_graph.py validate
python3 -B verification/check_graph.py build --out target/traceability
python3 -B verification/check_graph.py trace ctr:CERT-INT-PD-001
python3 -B verification/check_graph.py impact src/certificate.rs
python3 -B verification/check_graph.py status --out target/traceability
python3 -B verification/test_graph.py
```

Use Python 3.12+ from the repository root. Generated products are disposable, ignored files under `target/traceability/`. The completion marker binds canonical graph and summary bytes. A clean checkout binds the committed raw bytes of the six specified graph inputs. Dirty graphs are for navigation only. Explicitly staged, selected receipt JSON under ignored `target/receipts/` can be supplied with `status --receipts target/receipts`; do not mix competing current receipts. Read the [qualification procedure](FOUNDATION_QUALIFICATION.md) first. A well-shaped claimed PASS remains UNVERIFIED offline; missing and stale evidence remain separate. Never treat the exit code of a structurally successful report as release admission.

The graph assumes a trusted local working directory with no concurrent malicious filesystem changes. It rejects symlink paths, tracked output and unsafe destinations, and uses an exclusive writer lock and atomic product replacement. If a process crashes with a lock remaining, inspect the named generated directory and remove the stale lock only after confirming that no writer is active; rebuild before consuming products. It is not a security sandbox, a proof layer, a signal-processing engine, or a research routing system. No generated graph or receipt is part of the Rust runtime.

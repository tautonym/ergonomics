# Tests

Run `cargo test --workspace --locked` for the two crates and the reference
workflows. Run `python3 tests/check.py` for the standalone consumers, feature
combinations, examples, and diagnostic tests.

Each program in `ui/src/bin` belongs in exactly one of `ui/cases.json` or
`ui/passing.json`. A rejection must match every `contains` fragment and at
least one alternative in each `contains_any` group.

## Third-party sources

The reference crate and its adaptations use Apache-2.0. The original modules
are pinned for comparison with their macro-based equivalents.

| Source | License and notices |
| --- | --- |
| [Rafter TLS names](upstream/rafter-transport/provenance.json) | [License](upstream/rafter-transport/LICENSE) · [Notice](upstream/rafter-transport/NOTICE) |
| [Rafter timeouts](upstream/rafter-transport-timeouts/provenance.json) | [License](upstream/rafter-transport-timeouts/LICENSE) · [Notice](upstream/rafter-transport-timeouts/NOTICE) |
| [bytebudget](upstream/bytebudget/provenance.json) | [License](upstream/bytebudget/LICENSE) |

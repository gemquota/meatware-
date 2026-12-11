# Meatware-

**Current experimental browser release:** `0.0.2` · [Release notes](RELEASE_NOTES.md)

Alternative, field-first reconstruction of the Meatware research concept.

This implementation intentionally opposes the primary [gemquota/meatware](https://github.com/gemquota/meatware) architecture. It starts from distributed fields, local coupling and flux. Coherent structures are inferred by analysis rather than represented as universal entity/relation objects.

## Design

- Continuous scalar/vector fields instead of object-owned properties.
- Implicit recurrent patterns instead of universal persistent relation objects.
- Local constitutive laws instead of a central generic interaction scheduler.
- Parallel/local execution as the design centre.
- Statistical and ensemble reproducibility instead of assuming bitwise replay.
- Checkpoints and sampled probes instead of mandatory exhaustive microscopic event logs.
- Approximation-aware optimisation from the beginning.

## Root layout

- `src/`: alternative Rust field engine.
- `docs/ALTERNATIVE_DESIGN.md`: architecture and numerical contract.
- `docs/DUAL_TRACK.md`: comparison protocol.

Run tests with `cargo test`.

## Shared constraints

The alternative does not hardcode biology, reproduction, fitness or adaptation. It must report stability, discretisation, resolution sensitivity, uncertainty and causal limitations. A visually interesting pattern is not evidence of evolution.

# Meatware: Alternative Track

**A deliberately opposing field-first implementation of the Meatware research question.**

This repository contains the alternative to the explicit, entity-and-relation-first primary reconstruction in [gemquota/meatware](https://github.com/gemquota/meatware).

## Alternative design

The new implementation begins with distributed continuous fields, local coupling, flux and recurrent patterns. It does not make persistent entities or relations universal simulation primitives. Coherent structures are inferred by read-only analysis.

- [Dual-track design and polarity matrix](docs/DUAL_TRACK_DESIGN.md)
- [Field-first alternative specification](docs/ALTERNATIVE_FIELD_FIRST.md)

## Current alternative implementation

The independent Rust crate in `alternative/` currently implements finite scalar fields on a periodic 2D domain, explicit diffusion with a stability bound, mass-preserving periodic updates, and tests for spreading, conservation and unstable-step rejection.

Run it with:

```sh
cd alternative
cargo test
```

## Historical implementation

The original root-level Rust/WASM MVP remains intact as a historical prototype. It is **not** the new alternative architecture and must not be used as evidence that the field-first implementation is complete.

## Shared scientific constraints

The alternative must not hardcode biology, reproduction, fitness or adaptation. It must report numerical stability, discretisation, resolution sensitivity, uncertainty and causal limitations. Visual patterns alone are not evidence of evolution.

The primary track is developed independently in [gemquota/meatware](https://github.com/gemquota/meatware).

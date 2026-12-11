# Meatware field 0.0.2

**Release type:** experimental engineering release  
**Architecture:** continuous coupled reaction-diffusion fields

## Changes
- Added adjustable substrate coupling to the reaction and growth terms.
- Added mean Field A and Field B range diagnostics.
- Checkpoints now preserve A, B and C, plus all simulation parameters.
- Import validates grid dimensions, array lengths, finite values and normalized field bounds.
- Tightened the explicit integration stability guard and made rejected steps visible.
- Added Chromium smoke tests for seeded replay, full checkpoint round-trip, controls and runtime errors.

## Known limits
- Fixed 220 × 140 grid with periodic boundaries.
- Explicit finite-difference integration with clamped concentrations.
- The substrate coupling is an experimental model parameter, not a calibrated physical constant.

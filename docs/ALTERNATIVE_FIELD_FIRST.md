# Meatware Alternative: Field-First / Continuum Architecture

**Role:** Deliberately opposing research implementation  
**Status:** Design contract; implementation begins in a separate subtree  
**Relationship:** Independent alternative to the explicit graph-first primary implementation.

## Thesis

Where the primary makes configurations explicit as identified entities and relations, this version begins with continuously varying fields, local state and flux. Persistent structures are not universal first-class objects. They are candidate patterns inferred from recurrent organisation in the evolving fields.

The aim is not to make the primary worse. It is to test whether emergence is better explored through a continuum-first model than through explicit object identity and transactional graph updates.

## Core representation

- Spatial or abstract domains carry typed scalar/vector/tensor fields.
- State is distributed over cells, samples, basis functions or adaptive regions.
- Local coupling and boundary fluxes drive change.
- Coherent structures are detected from persistence, topology, recurrence and correlated dynamics.
- Any extracted object/lineage is an analysis result with uncertainty, not an authoritative substrate identity.
- Non-spatial network domains may be represented by coupled fields or sparse operators where meaningful.

## Execution model

- Local updates may proceed asynchronously or in parallel.
- The design prioritises locality and hardware-shaped computation.
- Time may be continuous, adaptive or multi-rate.
- Stochasticity may be generated locally or counter-based.
- Exact replay is not the default promise; reproducibility is defined through recorded parameters, seeds, numerical policy and ensemble/statistical agreement.
- Checkpoints and sampled causal probes replace a mandatory full event for every microscopic update.

## Deliberate contrasts

1. Field state instead of object-owned property maps.
2. Implicit structures instead of universal persistent relation objects.
3. Local laws instead of a central generic interaction scheduler.
4. Asynchronous/parallel execution instead of a sequential reference-first engine.
5. Distributional reproducibility instead of universal bitwise identity.
6. Sparse observation instead of exhaustive event retention.
7. Spatial/temporal pattern analysis instead of object-first lineage analysis.
8. Approximation-aware execution from the beginning instead of optimisation only after a reference implementation.

## Non-negotiable scientific constraints

This architecture still cannot hardcode organisms, reproduction, fitness, adaptation or complexity as privileged outcomes. It must not equate visual patterns with life or evolution. Analysis must not feed back into field state unless an explicitly versioned experiment makes that feedback part of the model.

The model must expose discretisation, boundary conditions, numerical stability, conservation assumptions, solver error, resolution limits and stochastic uncertainty. It must include convergence and resolution studies; a pretty field animation is not evidence.

## Initial prototype

Build a headless two-dimensional field engine with:
- configurable scalar and vector channels;
- local diffusion/coupling and source/sink terms;
- explicit boundary conditions;
- selectable fixed and adaptive stepping;
- seeded local stochastic perturbations;
- checkpoint export/import;
- field statistics and topology/recurrence observations;
- no entity, organism or reproduction type in the simulation kernel.

The first comparison workload must test whether stable, recurrent, transferable patterns emerge and persist under controlled perturbation. The observer may infer candidate pattern continuity across time but must report confidence and ambiguity.

## Rejection conditions

Reject or revise this architecture if:
- numerical artefacts are mistaken for emergent structures;
- resolution changes qualitatively alter the claimed result without a convergence account;
- asynchronous scheduling introduces uncontrolled bias;
- ensemble reproducibility is too weak to support comparisons;
- sparse observation makes causal claims impossible;
- the field representation cannot express relevant nonlocal or relational phenomena without rebuilding an entity graph inside the kernel.

The alternative is valuable even if it loses. Its purpose is to test a genuinely different modelling commitment.

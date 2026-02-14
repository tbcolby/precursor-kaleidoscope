# Kaleidoscope — Build Notes

## What This Is
N-fold kaleidoscope pattern generator for Precursor. Generates seed shapes in one sector, then mirrors and rotates them to create dihedral symmetry.

## Key Decisions
- **LCG PRNG for seeds**: Deterministic pseudo-random from u32 seed, reproducible patterns
- **TRNG for random mode**: Hardware true random seed for unique patterns each time
- **Rotation + mirror**: True kaleidoscope uses dihedral symmetry (rotation AND reflection), not just rotation
- **Sector-based generation**: Seed shapes confined to one angular sector, then replicated N-fold
- **Line segments only**: Simpler than filled shapes, looks good on 1-bit display

## Architecture
- 3 states: Menu, Viewing, Gallery
- mirror.rs handles all symmetry math (rotate, mirror, kaleidoscope)
- 10 presets with named patterns at different fold/shape/seed combos

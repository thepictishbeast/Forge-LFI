# Upstream sync — Forge-LFI ← PlausiDen-LFI

This repo is the **downstream** of
[`PlausiDen-LFI`](https://github.com/thepictishbeast/PlausiDen-LFI).
Upstream changes trickle down here.

## One-time setup

After cloning Forge-LFI:

```bash
git remote add upstream https://github.com/thepictishbeast/PlausiDen-LFI
git fetch upstream
git branch --set-upstream-to=upstream/main upstream
```

## Pulling upstream

```bash
cd Forge-LFI
git fetch upstream
git merge upstream/main

# Conflicts will usually be in:
#   - crates/forge-lfi-critic/src/lib.rs   (Forge proposal adapters
#                                            on top of upstream's
#                                            lfi-critic::Critic trait)
#   - crates/forge-lfi-policies/src/lib.rs (Forge-specific rule
#                                            builders on top of
#                                            upstream's NeuPSL DSL)
#
# Resolve preserving Forge-specific code; rerun:
cargo build && cargo test
```

If upstream changes the `lfi_critic::Critic` trait signature,
the breakage will surface as compile errors in Forge-LFI's
adapter — fix at the boundary, don't propagate the breaking
change upstream (that's coordinated via the PlausiDen-LFI
maintainer).

## Why a separate repo

- **Boundaries**: PlausiDen-LFI stays generic / multi-application
  (Forge, Shield, Sacred.Vote, Engine could all consume it).
  Forge-specific code doesn't leak into the substrate.
- **Cadence**: upstream evolves slowly + cautiously; Forge-LFI
  iterates on Forge-specific policies + corpora at a faster
  rhythm without waiting on upstream review.
- **Audit**: a downstream user can pin to specific PlausiDen-LFI
  + Forge-LFI revisions independently for SLSA-style provenance.

## Pushing upstream

If a change in Forge-LFI is actually substrate-level (not Forge-
specific), open a PR against PlausiDen-LFI instead of merging
it into Forge-LFI. The PlausiDen-LFI maintainer reviews;
Forge-LFI then pulls the merged change via the normal
upstream-sync flow.

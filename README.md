# Forge-LFI

The Forge-tailored downstream of **PlausiDen-LFI**.

## What it is

Forge-specific adapters layered on top of the generic LFI typed
application surface:

| Crate                | Purpose                                                |
|----------------------|--------------------------------------------------------|
| `forge-lfi-critic`   | Implements `forge_critic::Critic` via `lfi_critic::Critic`. Translates Forge's proposal vocabulary (CmsSection / DesignTokens / etc.) to + from the generic `lfi_core::Proposal`. |
| `forge-lfi-policies` | Forge-tailored NeuPSL rule libraries: `wcag-a11y`, `brand-voice`, `typed-cms-invariants`, `loom-primitive-coverage`. |

## Use

Forge-CLI consumes this only when built with the `lfi` Cargo
feature:

```bash
cargo build -p forge-cli                  # LlmCritic / NoopCritic
cargo build -p forge-cli --features lfi   # LfiCritic via Forge-LFI
```

The Critic trait surface stays the same; consumers never know
which evaluator is wired underneath.

## Status

Scaffold. The Critic adapter compiles + delegates to upstream's
`LfiCritic` stub (which currently returns Accept). Real policy
evaluation lands when upstream's NeuPSL solver lands.

## Upstream sync

See [`UPSTREAM.md`](UPSTREAM.md).

## License

MIT OR Apache-2.0.

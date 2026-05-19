//! `forge-lfi-policies` — Forge-tailored NeuPSL rule libraries.
//!
//! Each function in this crate returns a typed `PolicyLibrary`
//! that the `ForgeLfiCritic` can evaluate against. Libraries are
//! versioned + composable — operators pick which to enable per
//! tenant.
//!
//! ## Shipped libraries
//!
//! - [`wcag_a11y`] — WCAG 2.1 AA enforcement (image alt non-empty,
//!   heading-level invariants, color-contrast targets, etc.)
//! - [`typed_cms_invariants`] — closed-enum + serde + slug
//!   invariants for CmsSection.
//! - [`brand_voice_default`] — sensible defaults for tone (avoid
//!   passive voice over a threshold, avoid superlatives, etc.).
//!   Tenants override per their brand.
//! - [`loom_primitive_coverage`] — discourages free-form custom
//!   blocks; encourages composing from typed Loom primitives.
//!
//! ## Status
//!
//! Scaffold. Each function returns an empty library. The typed
//! API + names are stable; the rule content lands when upstream's
//! NeuPSL solver matures.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use lfi_policy::PolicyLibrary;

/// WCAG 2.1 AA rule library.
pub fn wcag_a11y() -> PolicyLibrary {
    PolicyLibrary::new("forge/wcag-a11y", "0.1.0")
}

/// Typed CmsSection invariants library.
pub fn typed_cms_invariants() -> PolicyLibrary {
    PolicyLibrary::new("forge/typed-cms-invariants", "0.1.0")
}

/// Default brand-voice rules. Operators clone + customise per
/// tenant.
pub fn brand_voice_default() -> PolicyLibrary {
    PolicyLibrary::new("forge/brand-voice-default", "0.1.0")
}

/// Discourages free-form custom blocks; encourages typed Loom
/// primitives.
pub fn loom_primitive_coverage() -> PolicyLibrary {
    PolicyLibrary::new("forge/loom-primitive-coverage", "0.1.0")
}

/// Compose a full default-tenant rule set by merging all
/// shipped libraries.
pub fn default_bundle() -> Vec<PolicyLibrary> {
    vec![
        wcag_a11y(),
        typed_cms_invariants(),
        brand_voice_default(),
        loom_primitive_coverage(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_named_correctly() {
        assert_eq!(wcag_a11y().name, "forge/wcag-a11y");
        assert_eq!(typed_cms_invariants().name, "forge/typed-cms-invariants");
        assert_eq!(brand_voice_default().name, "forge/brand-voice-default");
        assert_eq!(loom_primitive_coverage().name, "forge/loom-primitive-coverage");
    }

    #[test]
    fn default_bundle_has_four() {
        assert_eq!(default_bundle().len(), 4);
    }
}

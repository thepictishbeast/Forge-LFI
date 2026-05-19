//! `forge-lfi-critic` — Forge-side LFI adapter.
//!
//! Implements `forge_critic::Critic` (the trait Forge dispatches
//! through) by delegating to `lfi_critic::Critic` (the generic
//! upstream substrate). This is the seam where Forge's
//! application vocabulary (CmsSection, DesignTokens, etc.) meets
//! the generic LFI typed-transport layer.
//!
//! ## Wiring
//!
//! When `forge-cli` is built with `--features lfi`, the binary
//! depends on this crate + uses [`ForgeLfiCritic`] as its
//! Critic impl. Without the feature, `forge-cli` uses
//! `forge_critic::NoopCritic` or `forge_critic::LlmCritic` and
//! this crate is not compiled into the binary at all.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use forge_critic::{
    Critic, Decision, Proposal as ForgeProposal, RuleId, Strength, Violation,
};
use lfi_corpus::Corpus;
use lfi_critic::{Critic as UpstreamCritic, LfiCritic};
use lfi_policy::PolicyLibrary;

/// Forge-side Critic backed by the upstream LFI substrate.
///
/// Holds an upstream `LfiCritic` and translates proposals across
/// the trait boundary.
pub struct ForgeLfiCritic {
    upstream: LfiCritic,
}

impl ForgeLfiCritic {
    /// Construct from a policy library + optional corpus.
    pub fn new(policy: PolicyLibrary, corpus: Option<Corpus>) -> Self {
        let mut up = LfiCritic::from_policy(policy);
        if let Some(c) = corpus {
            up = up.with_corpus(c);
        }
        Self { upstream: up }
    }
}

impl Critic for ForgeLfiCritic {
    fn evaluate(&self, proposal: &ForgeProposal) -> Decision {
        // Translate forge-critic::Proposal → lfi-core::Proposal.
        // Both crates use serde_json::Value payloads + opaque
        // string `kind`, so the bridge is mechanical.
        let upstream_proposal = lfi_core::Proposal {
            kind: proposal.kind.clone(),
            payload: proposal.payload.clone(),
            context: lfi_core::ProposalContext {
                tenant_id: proposal.context.tenant_id.clone(),
                surface: proposal.context.surface.clone(),
                source: translate_source(proposal.context.source),
                user_id: None,
            },
        };
        let decision = self.upstream.evaluate(&upstream_proposal);
        translate_decision(decision)
    }

    fn ident(&self) -> &'static str {
        "forge-lfi"
    }
}

fn translate_source(s: forge_critic::ProposalSource) -> lfi_core::ProposalSource {
    use forge_critic::ProposalSource as F;
    use lfi_core::ProposalSource as L;
    match s {
        F::Operator => L::Operator,
        F::Llm => L::Llm,
        F::Pipeline => L::Pipeline,
        F::Imported => L::Imported,
    }
}

fn translate_decision(d: lfi_core::Decision) -> Decision {
    use lfi_core::Decision as L;
    match d {
        L::Accept {
            confidence,
            traced_rules_fired,
        } => Decision::Accept {
            confidence: Strength::new(confidence.get()),
            traced_rules_fired: traced_rules_fired
                .into_iter()
                .map(|(r, s)| (RuleId::new(r.as_str()), Strength::new(s.get())))
                .collect(),
        },
        L::Reject { violations } => Decision::Reject {
            violations: violations.into_iter().map(translate_violation).collect(),
        },
        L::Refine {
            targeted_regeneration_guidance,
            violated_rules,
        } => Decision::Refine {
            targeted_regeneration_guidance,
            violated_rules: violated_rules.into_iter().map(translate_violation).collect(),
        },
    }
}

fn translate_violation(v: lfi_core::Violation) -> Violation {
    Violation {
        rule: RuleId::new(v.rule.as_str()),
        strength: Strength::new(v.strength.get()),
        explanation: v.explanation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delegates_and_accepts_via_stub() {
        let c = ForgeLfiCritic::new(PolicyLibrary::new("test", "0.1"), None);
        let p = ForgeProposal {
            kind: "cms-section".into(),
            payload: serde_json::json!({"hero": "demo"}),
            context: Default::default(),
        };
        // Upstream LfiCritic returns Accept (stub) — translation
        // should preserve that.
        assert!(c.evaluate(&p).is_accept());
        assert_eq!(c.ident(), "forge-lfi");
    }
}

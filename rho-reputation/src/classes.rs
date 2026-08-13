//! The order.
//!
//! Stellar and Sterling are **not projections**. They are formulae over the
//! community's claim graph, decided by fixed-point computation — no weights, no
//! policy version, no cadence, no snapshot.
//!
//! ```text
//! Sterling(A) ≡ νX. ( ∀c ∈ Claims(A). ¬Refuted(c) ) ∧ [·]X
//! Proven      ≡ μS. { A : ∀c ∈ Claims(A). ∀d ∈ deps(c). author(d) ∈ S }
//! Stellar(A)  ≡ Proven(A) ∧ Sterling(A)
//! ```
//!
//! The choice of **least** fixed point for `Proven` is what excludes the
//! collusive attestation ring, and it is the only thing that does. See
//! [`proven`] and the `ring_*` tests.

use std::collections::BTreeSet;

use crate::ledger::{ClaimId, Ledger, PartyId, Scope};

/// Which fixed point to take. Exposed so the ring result can be *demonstrated*
/// rather than asserted: the same operator, two fixed points, different answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FixedPoint {
    /// Built up from below. A party enters only when its claims ground out in
    /// claims with empty Γ. A mutual-citation ring never enters at any stage.
    Least,
    /// Cut down from above. A ring satisfies the condition vacuously and
    /// survives — which is exactly the vulnerability.
    Greatest,
}

/// Sterling: every claim of the party, in this scope, stands unrefuted.
///
/// Stated in the plan as a greatest fixed point over time — *always*, no claim
/// is refuted. Over an append-only ledger in which refutation is permanent, the
/// temporal ν collapses to the pointwise check, because the property can only
/// ever go from true to false. That collapse is why this function has no
/// iteration in it, and it is worth stating as a small theorem rather than
/// leaving it to look like a simplification.
///
/// The non-emptiness requirement is deliberate: `∀` over an empty claim set is
/// vacuously true, so without it a party who has never claimed anything would
/// be vacuously sterling. Silence is free and must be worth nothing.
pub fn sterling(ledger: &Ledger, party: &str, scope: &Scope) -> bool {
    let cs = ledger.claims_of_in(party, scope);
    !cs.is_empty() && cs.iter().all(|c| !ledger.refuted(c.id))
}

/// The `Proven` fixed point, per scope.
///
/// The operator is
/// ```text
/// F(S) = { A : Claims(A) ≠ ∅
///              ∧ ∀c ∈ Claims(A). ∀d ∈ deps(c). author(d) ∈ S ∧ ¬Refuted(d) }
/// ```
/// monotone in `S`, so both fixed points exist.
///
/// The `¬Refuted(d)` conjunct is the operational content of "Γ is a channel":
/// retract a premise and the dependent claim stops being derivable. Note what
/// it does *not* do — it does not refute the dependent claim. Losing your
/// support and being wrong are different things, and the order distinguishes
/// them: you fall from Stellar to Sterling, not to the tail.
pub fn proven(ledger: &Ledger, scope: &Scope, fp: FixedPoint) -> BTreeSet<PartyId> {
    let all: BTreeSet<PartyId> = ledger
        .parties()
        .into_iter()
        .filter(|p| !ledger.claims_of_in(p, scope).is_empty())
        .collect();

    let step = |s: &BTreeSet<PartyId>| -> BTreeSet<PartyId> {
        all.iter()
            .filter(|a| {
                let cs = ledger.claims_of_in(a, scope);
                !cs.is_empty()
                    && cs.iter().all(|c| {
                        c.deps.iter().all(|d| {
                            ledger
                                .get(*d)
                                .map(|dep| s.contains(&dep.author) && !ledger.refuted(*d))
                                .unwrap_or(false)
                        })
                    })
            })
            .cloned()
            .collect()
    };

    let mut cur: BTreeSet<PartyId> = match fp {
        FixedPoint::Least => BTreeSet::new(),
        FixedPoint::Greatest => all.clone(),
    };
    loop {
        let next = step(&cur);
        if next == cur {
            return cur;
        }
        cur = next;
    }
}

/// Stellar: proven (by the **least** fixed point) and sterling.
pub fn stellar(ledger: &Ledger, party: &str, scope: &Scope) -> bool {
    sterling(ledger, party, scope) && proven(ledger, scope, FixedPoint::Least).contains(party)
}

/// The class a party occupies in a scope.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// Proven and unrefuted.
    Stellar,
    /// Unrefuted, but not everything is grounded in a well-founded derivation.
    Sterling,
    /// At least one claim refuted. Where the long tail lives — and where nearly
    /// everyone worth trusting lives.
    Tail,
    /// Has asserted nothing in this scope. Not a bad standing: no standing.
    None,
}

pub fn standing(ledger: &Ledger, party: &str, scope: &Scope) -> Standing {
    if ledger.claims_of_in(party, scope).is_empty() {
        return Standing::None;
    }
    if !sterling(ledger, party, scope) {
        return Standing::Tail;
    }
    if proven(ledger, scope, FixedPoint::Least).contains(party) {
        Standing::Stellar
    } else {
        Standing::Sterling
    }
}

/// The claims of `party` in `scope` that have been refuted. Used by the tail
/// assessment; never by the class decision, which is binary.
pub fn refuted_claims(ledger: &Ledger, party: &str, scope: &Scope) -> Vec<ClaimId> {
    ledger
        .claims_of_in(party, scope)
        .into_iter()
        .filter(|c| ledger.refuted(c.id))
        .map(|c| c.id)
        .collect()
}

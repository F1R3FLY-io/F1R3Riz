//! The long tail — the only place a number legitimately appears, and the
//! discipline that keeps it from becoming the thing we rejected.
//!
//! Once a party is out of Sterling, the meet says "bottom" for everyone, which
//! is useless. The tail needs grading: how much was exposed, how much fell, how
//! strong the refutations were, and how well-regarded the refuters are.
//!
//! This is also where Kolonin's temporal weighted liquid rank belongs — and it
//! is, by accident, where the vendor put it ("a candidate projection, not the
//! default"). They had the placement right and the referent wrong: it ranks the
//! tail, not the community. Note the circularity honestly: vouch weight depends
//! on standing and standing depends on vouches, so this layer is a fixpoint
//! computation with all of liquid rank's convergence and gaming exposure. That
//! circularity is **confined to the tail**; Stellar and Sterling stay
//! non-circular.

use std::marker::PhantomData;

use crate::classes::{refuted_claims, standing, Standing};
use crate::ledger::{ClaimId, Ledger, Level, Scope};

/// A graded assessment of a party in the tail.
///
/// # The discipline
///
/// This is **not** a scalar reputation. It is a confidence in one specific
/// query, indexed by party and scope, recomputed on demand, and it must never
/// be cached, published, or shipped. The moment it is serialised into a
/// portable value it has become the gameable scalar the whole construction
/// exists to avoid.
///
/// The type enforces this rather than merely asking for it: the `PhantomData`
/// makes the struct `!Send` and `!Sync`, so it cannot be moved to another
/// thread, stored in a shared cache, or handed to an async task. It can be
/// computed, read, and dropped. Nothing else.
#[derive(Debug)]
pub struct TailAssessment {
    /// How much the party put at risk: total claims asserted in this scope.
    pub exposure: usize,
    /// How much of it fell.
    pub refuted: usize,
    /// Meet over the modal-strength order of the refutations that landed —
    /// the *weakest* refutation that still stands, since a chain is only as
    /// strong as its weakest link.
    pub refutation_strength: Option<Level>,
    _not_portable: PhantomData<*const ()>,
}

impl TailAssessment {
    fn new(exposure: usize, refuted: usize, refutation_strength: Option<Level>) -> Self {
        TailAssessment {
            exposure,
            refuted,
            refutation_strength,
            _not_portable: PhantomData,
        }
    }

    /// Survival ratio. Deliberately not a "score": it is one component of a
    /// pair, and it is meaningless without `exposure` alongside it. A party
    /// with 1 claim and 0 refutations and a party with 1000 claims and 0
    /// refutations both ratio to 1.0 and are not remotely comparable.
    pub fn survival(&self) -> f64 {
        if self.exposure == 0 {
            return 0.0;
        }
        (self.exposure - self.refuted) as f64 / self.exposure as f64
    }
}

pub fn assess(ledger: &Ledger, party: &str, scope: &Scope) -> TailAssessment {
    let all = ledger.claims_of_in(party, scope);
    let bad = refuted_claims(ledger, party, scope);
    let strength = bad
        .iter()
        .filter_map(|c| standing_refutation_level(ledger, *c))
        .min(); // the meet
    TailAssessment::new(all.len(), bad.len(), strength)
}

fn standing_refutation_level(ledger: &Ledger, claim: ClaimId) -> Option<Level> {
    ledger
        .all()
        .iter()
        .filter(|r| match &r.kind {
            crate::ledger::ClaimKind::Refutation { target, .. } => {
                *target == claim && !ledger.refuted(r.id)
            }
            _ => false,
        })
        .map(|r| r.level)
        .min()
}

/// The weight a party's vouch lends to another party's claim.
///
/// Between two sterling parties, the thousand-claim vouch is worth more than
/// the three-claim vouch — not because Sterling admits degrees (it does not),
/// but because the number of surviving claims is evidence about the voucher's
/// **discrimination**: their demonstrated ability to assert only what holds.
/// The denominator is the voucher's own claim set, so nobody has to estimate
/// what could have been observed.
///
/// Subject to the same discipline: computed per query, never stored.
pub fn vouch_weight(ledger: &Ledger, voucher: &str, scope: &Scope) -> TailAssessment {
    match standing(ledger, voucher, scope) {
        // A voucher who is themselves tarnished still vouches — it just counts
        // for what their record says it should.
        Standing::None => TailAssessment::new(0, 0, None),
        _ => assess(ledger, voucher, scope),
    }
}

/// What actually crosses the consumer boundary.
///
/// Note what is absent: there is no field here carrying a party-level number.
/// The consumer receives the *class* — a decided formula — plus the claim ids
/// it may inspect for itself and the modal depth the answer was checked to.
/// If it wants a graded view of a tail party it computes one locally, under its
/// own policy, from evidence it has verified. That is the vendor's AD-6, and it
/// is right.
#[derive(Clone, Debug)]
pub struct Envelope {
    pub party: String,
    pub scope: Scope,
    pub class: Standing,
    pub claims: Vec<ClaimId>,
    pub refuted: Vec<ClaimId>,
    /// Coverage: the modal depth the class formula was checked to. The
    /// denominator is the party's own claim set, which the party furnished.
    pub modal_depth: usize,
}

pub fn envelope(ledger: &Ledger, party: &str, scope: &Scope, modal_depth: usize) -> Envelope {
    Envelope {
        party: party.to_string(),
        scope: scope.clone(),
        class: standing(ledger, party, scope),
        claims: ledger
            .claims_of_in(party, scope)
            .into_iter()
            .map(|c| c.id)
            .collect(),
        refuted: refuted_claims(ledger, party, scope),
        modal_depth,
    }
}

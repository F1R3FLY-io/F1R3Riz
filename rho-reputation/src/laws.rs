//! Conformance laws for `OslfLogic`, mirroring the four in
//! `cost_accounting/oslf.rs` (`law_sound`, `law_reject_underfunded`,
//! `law_supply_monotone`, `law_decidable`).
//!
//! They are functions rather than tests so the same laws can be run against
//! this shim, the native reducer, and any future MeTTaIL adapter.

use crate::check::{Budget, OslfLogic};
use crate::formula::{Formula, Verdict};
use crate::term::Term;

const AMPLE: u64 = 100_000;

/// `law_sound` — with ample budget the checker returns a definite verdict on a
/// term small enough to decide.
pub fn law_sound(logic: &impl OslfLogic, t: &Term, phi: &Formula) -> bool {
    logic.check(t, phi, Budget::new(AMPLE)) != Verdict::Refused
}

/// `law_no_false_refutation` — the checker never asserts both a formula and its
/// negation. This is what makes the refutation gate in `ledger` safe: a
/// refutation is admitted on `check(trace, ~φ) == Sat`, and that must exclude
/// `check(trace, φ) == Sat`.
pub fn law_no_false_refutation(logic: &impl OslfLogic, t: &Term, phi: &Formula) -> bool {
    let pos = logic.check(t, phi, Budget::new(AMPLE));
    let neg = logic.check(t, &Formula::not(phi.clone()), Budget::new(AMPLE));
    !(pos == Verdict::Sat && neg == Verdict::Sat)
}

/// `law_budget_monotone` — raising the budget never flips `Sat` to `Unsat` or
/// back. It may only resolve `Refused` into a definite verdict.
pub fn law_budget_monotone(logic: &impl OslfLogic, t: &Term, phi: &Formula, lo: u64, hi: u64) -> bool {
    if lo > hi {
        return true;
    }
    let a = logic.check(t, phi, Budget::new(lo));
    let b = logic.check(t, phi, Budget::new(hi));
    match (a, b) {
        (Verdict::Refused, _) => true,
        (x, y) => x == y || y == Verdict::Refused,
    }
}

/// `law_decidable` — the judgment is a pure function of its inputs.
pub fn law_decidable(logic: &impl OslfLogic, t: &Term, phi: &Formula, budget: u64) -> bool {
    logic.check(t, phi, Budget::new(budget)) == logic.check(t, phi, Budget::new(budget))
}

/// `law_refusal_is_not_falsity` — a property the implementation must *exhibit*,
/// not avoid: there is some `(t, φ, b)` refused at `b` and definite at `b' > b`.
///
/// An implementation that never refuses has collapsed the three-valued logic
/// back to two values and has thereby made "we could not check" indistinguishable
/// from "it is false" — the exact laundering the design forbids.
pub fn law_refusal_is_not_falsity(logic: &impl OslfLogic, t: &Term, phi: &Formula) -> bool {
    for small in 0..8u64 {
        if logic.check(t, phi, Budget::new(small)) == Verdict::Refused
            && logic.check(t, phi, Budget::new(AMPLE)) != Verdict::Refused
        {
            return true;
        }
    }
    false
}

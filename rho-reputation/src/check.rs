//! The `OslfLogic` port and its Rholang instance.
//!
//! Shaped after `f1r3node-rust`'s
//! `rholang/src/rust/interpreter/compiler/normalizer/cost_accounting/oslf.rs`:
//! a trait, one concrete instance, and a set of conformance laws that any
//! implementation (this one, the native reducer, a future MeTTaIL adapter)
//! must satisfy. The laws live in `laws.rs` so they can be run against
//! whatever implements the trait.
//!
//! This is the reducer-side machinery a `where` clause dispatches to. When the
//! modality lands in the parser, `for (t <- c where φ) P` fires iff
//! `check(t, φ, budget) == Sat`.

use crate::formula::{Formula, Verdict};
use crate::term::Term;

/// Inference budget. Every node visit costs one unit; exhaustion yields
/// `Refused`, never `Unsat`.
///
/// This is what stands between a `where` clause and a non-terminating property
/// check over a Turing-complete GSLT. Adequacy and terminating model checking
/// are in structural tension; the budget is where we pay for the latter.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    remaining: u64,
}

impl Budget {
    pub fn new(units: u64) -> Self {
        Budget { remaining: units }
    }
    pub fn remaining(&self) -> u64 {
        self.remaining
    }
    fn spend(&mut self) -> bool {
        if self.remaining == 0 {
            false
        } else {
            self.remaining -= 1;
            true
        }
    }
}

/// The satisfaction judgment. Total and decidable *given a budget*.
pub trait OslfLogic {
    fn check(&self, term: &Term, phi: &Formula, budget: Budget) -> Verdict;
}

pub struct RhoLogic;

impl OslfLogic for RhoLogic {
    fn check(&self, term: &Term, phi: &Formula, budget: Budget) -> Verdict {
        let mut b = budget;
        sat(term, phi, &mut b)
    }
}

/// Largest number of parallel components we will enumerate splits over. Beyond
/// this the split space is refused rather than silently truncated — truncating
/// would turn "we did not look" into "it is not there", which is the exact
/// failure the `Refused` verdict exists to prevent.
const MAX_SPLIT_COMPONENTS: usize = 12;

fn sat(t: &Term, phi: &Formula, b: &mut Budget) -> Verdict {
    if !b.spend() {
        return Verdict::Refused;
    }
    match phi {
        Formula::True => Verdict::Sat,
        Formula::False => Verdict::Unsat,
        Formula::Not(a) => sat(t, a, b).neg(),
        Formula::And(x, y) => {
            let vx = sat(t, x, b);
            if vx == Verdict::Unsat {
                return Verdict::Unsat; // short-circuit is sound under strong Kleene
            }
            vx.and(sat(t, y, b))
        }
        Formula::Or(x, y) => {
            let vx = sat(t, x, b);
            if vx == Verdict::Sat {
                return Verdict::Sat;
            }
            vx.or(sat(t, y, b))
        }
        Formula::Implies(x, y) => {
            let vx = sat(t, x, b);
            if vx == Verdict::Unsat {
                return Verdict::Sat;
            }
            vx.neg().or(sat(t, y, b))
        }

        // Spatial separation: an existential over decompositions of the parallel
        // components. This is where the logic sees structure bisimulation alone
        // would not.
        Formula::Sep(x, y) => {
            let comps = t.components();
            if comps.len() > MAX_SPLIT_COMPONENTS {
                return Verdict::Refused;
            }
            let n = comps.len();
            let mut best = Verdict::Unsat;
            for mask in 0u32..(1u32 << n) {
                if !b.spend() {
                    return Verdict::Refused;
                }
                let mut left = Vec::new();
                let mut right = Vec::new();
                for (i, c) in comps.iter().enumerate() {
                    if mask >> i & 1 == 1 {
                        left.push(c.clone())
                    } else {
                        right.push(c.clone())
                    }
                }
                let v = sat(&Term::par(left), x, b).and(sat(&Term::par(right), y, b));
                match v {
                    Verdict::Sat => return Verdict::Sat,
                    Verdict::Refused => best = Verdict::Refused,
                    Verdict::Unsat => {}
                }
            }
            best
        }

        // `<K>φ` — plug the term into the context, then take a step.
        //
        // This is the whole of the correction: the label is the enabling
        // context, supplied by the formula, not the channel a rendezvous
        // happened on. `K` is a one-holed context, which is why it can be
        // added to the branch cheaply — the congruence machinery the ascent
        // generation already emits IS rewriting-under-a-context; what is
        // missing upstream is only that the context be kept as a label rather
        // than quotiented away.
        Formula::Diamond(k, inner) => {
            let steps = k.plug(t).reducts();
            let mut best = Verdict::Unsat;
            for next in steps {
                match sat(&next, inner, b) {
                    Verdict::Sat => return Verdict::Sat,
                    Verdict::Refused => best = Verdict::Refused,
                    Verdict::Unsat => {}
                }
            }
            best
        }

        // `[K]φ` — universal over the steps `K` enables.
        Formula::Box_(k, inner) => {
            let steps = k.plug(t).reducts();
            let mut best = Verdict::Sat;
            for next in steps {
                match sat(&next, inner, b) {
                    Verdict::Unsat => return Verdict::Unsat,
                    Verdict::Refused => best = Verdict::Refused,
                    Verdict::Sat => {}
                }
            }
            best
        }

        // `@φ` — holds only of a genuinely quoted term. A term that *is* the
        // thing never satisfies `@φ`; a report *about* it does. This is the
        // syntactic separation the hearsay level rests on.
        Formula::Quoted(inner) => match t {
            Term::Quote(content) => sat(content, inner, b),
            _ => Verdict::Unsat,
        },
    }
}

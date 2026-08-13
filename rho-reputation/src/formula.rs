//! The spatial-behavioural formula language, and the three-valued verdict.
//!
//! This is the fragment that appears in a `where` clause. Per the plan's
//! Invariant II, a reputation *type* is one of these — never a string.

use crate::term::{Context, Name};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Formula {
    True,
    False,
    Not(Box<Formula>),
    And(Box<Formula>, Box<Formula>),
    Or(Box<Formula>, Box<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    /// Spatial separation: the term splits into parallel parts satisfying each.
    Sep(Box<Formula>, Box<Formula>),
    /// `<K>φ` — plugged into the one-holed context `K`, some step leads to a
    /// term satisfying φ. The label is the enabling *context*, which is what
    /// makes this a capability claim rather than a statement about traffic.
    Diamond(Context, Box<Formula>),
    /// `[K]φ` — plugged into `K`, every step leads to a term satisfying φ.
    Box_(Context, Box<Formula>),
    /// `@φ` — holds of a *quoted* term whose content satisfies φ.
    /// This is the connective the hearsay level lives under.
    Quoted(Box<Formula>),
}

impl Formula {
    pub fn not(f: Formula) -> Formula {
        Formula::Not(Box::new(f))
    }
    pub fn and(a: Formula, b: Formula) -> Formula {
        Formula::And(Box::new(a), Box::new(b))
    }
    pub fn or(a: Formula, b: Formula) -> Formula {
        Formula::Or(Box::new(a), Box::new(b))
    }
    pub fn implies(a: Formula, b: Formula) -> Formula {
        Formula::Implies(Box::new(a), Box::new(b))
    }
    pub fn sep(a: Formula, b: Formula) -> Formula {
        Formula::Sep(Box::new(a), Box::new(b))
    }
    pub fn diamond(k: Context, f: Formula) -> Formula {
        Formula::Diamond(k, Box::new(f))
    }
    pub fn box_(k: Context, f: Formula) -> Formula {
        Formula::Box_(k, Box::new(f))
    }

    /// The **witnessing radius** of a formula: every name an observer must hold
    /// in order to construct the probes the formula mentions.
    ///
    /// This is the capability-alignment proposition made computable. You can
    /// check `<K>φ` only if you can build `K`, and you can build `K` only if you
    /// hold its names. Nobody grants this and nobody can revoke it; it is a fact
    /// about which names propagated.
    pub fn witnessing_radius(&self) -> Vec<Name> {
        let mut acc = Vec::new();
        self.collect_radius(&mut acc);
        acc.sort();
        acc.dedup();
        acc
    }

    fn collect_radius(&self, acc: &mut Vec<Name>) {
        match self {
            Formula::True | Formula::False => {}
            Formula::Not(a) | Formula::Quoted(a) => a.collect_radius(acc),
            Formula::And(a, b) | Formula::Or(a, b) | Formula::Implies(a, b) | Formula::Sep(a, b) => {
                a.collect_radius(acc);
                b.collect_radius(acc);
            }
            Formula::Diamond(k, a) | Formula::Box_(k, a) => {
                acc.extend(k.names());
                a.collect_radius(acc);
            }
        }
    }
    pub fn quoted(f: Formula) -> Formula {
        Formula::Quoted(Box::new(f))
    }

    /// Nesting depth of modalities. This is the *coverage denominator*: checking
    /// `<a><b>φ` requires observations of depth 2. Contrast the vendor's Q7,
    /// which asks how much of what could have been observed was observed — a
    /// quantity they concede they cannot compute.
    pub fn modal_depth(&self) -> usize {
        match self {
            Formula::True | Formula::False => 0,
            Formula::Not(a) | Formula::Quoted(a) => a.modal_depth(),
            Formula::And(a, b) | Formula::Or(a, b) | Formula::Implies(a, b) | Formula::Sep(a, b) => {
                a.modal_depth().max(b.modal_depth())
            }
            Formula::Diamond(_, a) | Formula::Box_(_, a) => 1 + a.modal_depth(),
        }
    }
}

/// The verdict of a satisfaction check.
///
/// `Refused` is load-bearing and must never be collapsed into `Unsat`. It is
/// the mechanical form of "absence of evidence is not evidence of absence": the
/// checker ran out of inference budget and has *no* opinion. A `where` clause
/// admits on `Sat` only; a refutation channel admits on `Unsat` only — so a
/// budget-exhausted check can never be laundered into an accusation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Sat,
    Unsat,
    Refused,
}

impl Verdict {
    /// Strong Kleene negation. Refusal negates to refusal — not knowing whether
    /// φ holds is exactly not knowing whether ¬φ holds.
    pub fn neg(self) -> Verdict {
        match self {
            Verdict::Sat => Verdict::Unsat,
            Verdict::Unsat => Verdict::Sat,
            Verdict::Refused => Verdict::Refused,
        }
    }

    /// Strong Kleene conjunction. `Unsat` absorbs even `Refused`: if one
    /// conjunct is definitely false the conjunction is false regardless of what
    /// the other would have been.
    pub fn and(self, other: Verdict) -> Verdict {
        match (self, other) {
            (Verdict::Unsat, _) | (_, Verdict::Unsat) => Verdict::Unsat,
            (Verdict::Refused, _) | (_, Verdict::Refused) => Verdict::Refused,
            _ => Verdict::Sat,
        }
    }

    /// Strong Kleene disjunction; `Sat` absorbs.
    pub fn or(self, other: Verdict) -> Verdict {
        match (self, other) {
            (Verdict::Sat, _) | (_, Verdict::Sat) => Verdict::Sat,
            (Verdict::Refused, _) | (_, Verdict::Refused) => Verdict::Refused,
            _ => Verdict::Unsat,
        }
    }

    pub fn is_sat(self) -> bool {
        self == Verdict::Sat
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::Sat => write!(f, "Sat"),
            Verdict::Unsat => write!(f, "Unsat"),
            Verdict::Refused => write!(f, "Refused"),
        }
    }
}

impl fmt::Display for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Formula::True => write!(f, "true"),
            Formula::False => write!(f, "false"),
            Formula::Not(a) => write!(f, "~{a}"),
            Formula::And(a, b) => write!(f, "({a} & {b})"),
            Formula::Or(a, b) => write!(f, "({a} \\/ {b})"),
            Formula::Implies(a, b) => write!(f, "({a} => {b})"),
            Formula::Sep(a, b) => write!(f, "({a} | {b})"),
            Formula::Diamond(k, a) => write!(f, "<{k}>{a}"),
            Formula::Box_(k, a) => write!(f, "[|{k}|]{a}"),
            Formula::Quoted(a) => write!(f, "@{a}"),
        }
    }
}

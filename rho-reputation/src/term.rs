//! A rho-lite process model.
//!
//! Enough of the rho calculus to carry the two things the reputation
//! construction needs: a labelled transition relation (so `<K>φ` means
//! something) and reflection (so a *quoted* report is a different object from
//! the thing reported — which is what makes the hearsay level structural
//! rather than declared).
//!
//! Deliberately small. `Send`/`Recv` carry no payload binding; a comm on `n`
//! rewrites `n!(P) | for(_ <- n) K` to `P | K`. That is enough for the
//! transition labels to be real without dragging in substitution.

use std::fmt;

pub type Name = String;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Term {
    Nil,
    /// `n!(P)`
    Send(Name, Box<Term>),
    /// `for(_ <- n) K`
    Recv(Name, Box<Term>),
    Par(Vec<Term>),
    /// `@P` — reflection. A quoted term is a *datum about* a term, one level up.
    Quote(Box<Term>),
    /// The hole. Legal only inside a [`Context`]; a `Term` reachable from the
    /// ledger never contains one.
    Hole,
}

impl Term {
    pub fn send(n: &str, p: Term) -> Term {
        Term::Send(n.to_string(), Box::new(p))
    }
    pub fn recv(n: &str, k: Term) -> Term {
        Term::Recv(n.to_string(), Box::new(k))
    }
    pub fn quote(p: Term) -> Term {
        Term::Quote(Box::new(p))
    }
    pub fn par(ps: Vec<Term>) -> Term {
        let flat = flatten(ps);
        match flat.len() {
            0 => Term::Nil,
            1 => flat.into_iter().next().unwrap(),
            _ => Term::Par(flat),
        }
    }

    /// Parallel components, in a canonical order (so `|` is commutative here).
    pub fn components(&self) -> Vec<Term> {
        match self {
            Term::Nil => vec![],
            Term::Par(ps) => {
                let mut v = flatten(ps.clone());
                v.sort();
                v
            }
            other => vec![other.clone()],
        }
    }

    /// One-step reducts: every term reachable by one comm at the top level.
    ///
    /// Unlabelled on purpose. In a context-labelled transition system the label
    /// is the enabling context, which is supplied by the modality, not read off
    /// the rendezvous. `t --K--> t\'` holds when `K[t]` has `t\'` among its
    /// reducts.
    pub fn reducts(&self) -> Vec<Term> {
        let comps = self.components();
        let mut out = Vec::new();
        for (i, a) in comps.iter().enumerate() {
            let Term::Send(n, p) = a else { continue };
            for (j, b) in comps.iter().enumerate() {
                if i == j {
                    continue;
                }
                let Term::Recv(m, k) = b else { continue };
                if n != m {
                    continue;
                }
                let mut rest: Vec<Term> = comps
                    .iter()
                    .enumerate()
                    .filter(|(x, _)| *x != i && *x != j)
                    .map(|(_, t)| t.clone())
                    .collect();
                rest.push((**p).clone());
                rest.push((**k).clone());
                let _ = n;
                out.push(Term::par(rest));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Every channel name mentioned anywhere in the term. Used by the evidence-
    /// level derivation in `ledger::level_of` — *not* by the checker.
    pub fn names(&self) -> Vec<Name> {
        let mut acc = Vec::new();
        self.collect_names(&mut acc);
        acc.sort();
        acc.dedup();
        acc
    }

    fn collect_names(&self, acc: &mut Vec<Name>) {
        match self {
            Term::Nil => {}
            Term::Hole => {}
            Term::Send(n, p) | Term::Recv(n, p) => {
                acc.push(n.clone());
                p.collect_names(acc);
            }
            Term::Par(ps) => ps.iter().for_each(|p| p.collect_names(acc)),
            Term::Quote(p) => p.collect_names(acc),
        }
    }

    /// Strip reflection layers, returning the underlying term and the number of
    /// layers removed. `@@P` and `@P` and `P` all bottom out at `P`.
    ///
    /// This is the whole of hearsay non-amplification: three relays of one
    /// report are three quotations of one term, and `unquote` recovers it.
    /// De-duplication is by term identity, not by lineage bookkeeping.
    pub fn unquote(&self) -> (&Term, usize) {
        let mut t = self;
        let mut depth = 0;
        while let Term::Quote(inner) = t {
            t = inner;
            depth += 1;
        }
        (t, depth)
    }
}

fn flatten(ps: Vec<Term>) -> Vec<Term> {
    let mut out = Vec::new();
    for p in ps {
        match p {
            Term::Nil => {}
            Term::Par(inner) => out.extend(flatten(inner)),
            other => out.push(other),
        }
    }
    out
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::Nil => write!(f, "0"),
            Term::Send(n, p) => match **p {
                Term::Nil => write!(f, "{n}!()"),
                _ => write!(f, "{n}!({p})"),
            },
            Term::Recv(n, k) => match **k {
                Term::Nil => write!(f, "for(_<-{n})0"),
                _ => write!(f, "for(_<-{n}){k}"),
            },
            Term::Par(ps) => {
                let s: Vec<String> = ps.iter().map(|p| p.to_string()).collect();
                write!(f, "({})", s.join(" | "))
            }
            Term::Quote(p) => write!(f, "@{p}"),
            Term::Hole => write!(f, "[]"),
        }
    }
}

/// A **one-holed context** — a term with exactly one occurrence of [`Term::Hole`].
///
/// This is what sits between the modality brackets. `<K>φ` is *context-labelled*:
/// the label on a transition is the minimal environment that enables it, not the
/// name a rendezvous happened on. Labelling by name is a barbed-bisimulation
/// move, and barbed bisimulation does not work for all interactive GSLTs; the
/// context-labelled transition relation is the one for which bisimulation is a
/// congruence.
///
/// Two things follow that matter to the reputation construction:
///
/// * A claim `<K>φ` is a **capability** claim in the plain sense — "plugged into
///   environment K, I do φ" — rather than a statement about traffic on a channel.
/// * To *check* `<K>φ` you must be able to **build** K, which means holding the
///   names in it. The witnessing radius is therefore visible in the formula
///   itself: see [`Context::names`] and `ledger::witnessing_radius`. This is the
///   capability-alignment proposition, in the logic rather than approximated
///   alongside it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Context(Term);

impl Context {
    /// Build a context, checking the one-hole condition.
    pub fn new(shape: Term) -> Option<Context> {
        if count_holes(&shape) == 1 {
            Some(Context(shape))
        } else {
            None
        }
    }

    /// The empty context `[]` — an unassisted internal step.
    pub fn empty() -> Context {
        Context(Term::Hole)
    }

    /// `K = probe | []` — the common shape: an environment offered alongside.
    pub fn beside(probe: Term) -> Context {
        Context(Term::par(vec![probe, Term::Hole]))
    }

    pub fn shape(&self) -> &Term {
        &self.0
    }

    /// `K[t]`.
    pub fn plug(&self, t: &Term) -> Term {
        plug_into(&self.0, t)
    }

    /// The names an observer must hold to construct this probe. This IS the
    /// witnessing radius for any formula mentioning the context.
    pub fn names(&self) -> Vec<Name> {
        self.0.names()
    }

    pub fn is_empty(&self) -> bool {
        self.0 == Term::Hole
    }
}

fn count_holes(t: &Term) -> usize {
    match t {
        Term::Hole => 1,
        Term::Nil => 0,
        Term::Send(_, p) | Term::Recv(_, p) | Term::Quote(p) => count_holes(p),
        Term::Par(ps) => ps.iter().map(count_holes).sum(),
    }
}

fn plug_into(shape: &Term, t: &Term) -> Term {
    match shape {
        Term::Hole => t.clone(),
        Term::Nil => Term::Nil,
        Term::Send(n, p) => Term::Send(n.clone(), Box::new(plug_into(p, t))),
        Term::Recv(n, p) => Term::Recv(n.clone(), Box::new(plug_into(p, t))),
        Term::Quote(p) => Term::Quote(Box::new(plug_into(p, t))),
        Term::Par(ps) => Term::par(ps.iter().map(|p| plug_into(p, t)).collect()),
    }
}

impl fmt::Display for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

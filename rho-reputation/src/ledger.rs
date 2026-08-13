//! The claim ledger — the canonical record.
//!
//! Invariant III: the canonical unit is the **claim**, not the evidence event.
//! A party's standing is a property of what it has *asserted* and how that has
//! held up. Evidence is not the substrate; it is refutation material.
//!
//! Everything a party does that bears on reputation — asserting, vouching,
//! refuting — is a `Claim` in that party's own subject position, and therefore
//! exposes that party. That is the whole content of "vouching is claiming" and
//! "refuting is claiming".

use std::collections::{BTreeMap, BTreeSet};

use crate::check::{Budget, OslfLogic};
use crate::formula::{Formula, Verdict};
use crate::term::{Name, Term};

pub type PartyId = String;
pub type ClaimId = u64;
/// A namespace, standing in for the spatial-behavioural formula `@ψ`.
pub type Scope = String;

/// Evidence level, **derived** from where the claimant stood — never declared.
///
/// The ordering is the modal-strength order; refutation strength is the meet
/// over it, which is why a weaker level cannot topple a stronger claim.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    /// The claimant holds only `@(…)` — a quoted report, one reflection level up.
    Hearsay = 0,
    /// The claimant holds a name occurring in the term but did not participate.
    Witnessed = 1,
    /// The claimant is a component of the enabling context — it participated.
    Direct = 2,
}

/// Derive the evidence level of `claimant` with respect to `term`.
///
/// SIMPLIFICATION (documented, not hidden): the real criterion is membership in
/// the minimal enabling context (IPO) of the transition, per BIHOL. Here we
/// approximate: reflection depth > 0 is hearsay; otherwise, if the claimant's
/// own channel appears in the term it participated (direct), else it merely
/// held a name (witnessed). The *shape* of the result — derived, not
/// declarable — is the point, and it is what the real implementation must
/// preserve.
pub fn level_of(claimant: &str, term: &Term) -> Level {
    let (_, depth) = term.unquote();
    if depth > 0 {
        return Level::Hearsay;
    }
    if term.names().iter().any(|n| n == claimant) {
        Level::Direct
    } else {
        Level::Witnessed
    }
}

#[derive(Clone, Debug)]
pub enum ClaimKind {
    /// "This term of mine satisfies φ."
    Assertion { subject: Term, phi: Formula },
    /// A higher-order conditional claim: I assert *that claim's* content in my
    /// own subject position. Nothing transfers; what moves is a conditional I
    /// authored. When the target falls, this falls with it.
    Vouch { target: ClaimId },
    /// "This trace falsifies that claim's formula." Itself a claim, hence
    /// itself refutable — which is what dissolves negative-evidence
    /// weaponisation by symmetry rather than by rate limits.
    Refutation { target: ClaimId, trace: Term },
}

#[derive(Clone, Debug)]
pub struct Claim {
    pub id: ClaimId,
    pub author: PartyId,
    pub scope: Scope,
    pub kind: ClaimKind,
    /// Γ — the environmental dependencies this claim leans on. In the rholang
    /// realisation these are not a field at all: they are the channels the
    /// claim process must rendezvous on before it can reduce.
    pub deps: Vec<ClaimId>,
    pub level: Level,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Rejected {
    NoSuchTarget,
    /// The submitted trace does not falsify the target's formula. The comm does
    /// not fire; nothing is recorded — not even as "disputed".
    NotAFalsification(Verdict),
    /// Budget exhausted. `Refused` is not `Unsat`: "we could not check in time"
    /// may not become an accusation.
    Refused,
    /// Refute the vouched claim, not the vouch. A vouch asserts its target's
    /// content, so it falls automatically when the target does.
    RefuteTheTargetInstead(ClaimId),
    ScopeMismatch,
    /// A claim may only depend on, vouch for, or refute an earlier claim.
    NotEarlier,
    /// The submitter cannot construct the probes the formula mentions, because
    /// it does not hold their names. This is not a permission check — there is
    /// no list it failed to be on. It simply cannot perform the observation.
    CannotConstructProbe { missing: Vec<Name> },
}

pub struct Ledger {
    claims: Vec<Claim>,
    by_author: BTreeMap<PartyId, Vec<ClaimId>>,
    refutations_of: BTreeMap<ClaimId, Vec<ClaimId>>,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

impl Ledger {
    pub fn new() -> Self {
        Ledger {
            claims: Vec::new(),
            by_author: BTreeMap::new(),
            refutations_of: BTreeMap::new(),
        }
    }

    pub fn get(&self, id: ClaimId) -> Option<&Claim> {
        self.claims.get(id as usize)
    }
    pub fn all(&self) -> &[Claim] {
        &self.claims
    }
    pub fn parties(&self) -> BTreeSet<PartyId> {
        self.by_author.keys().cloned().collect()
    }
    pub fn claims_of(&self, party: &str) -> Vec<&Claim> {
        self.by_author
            .get(party)
            .map(|ids| ids.iter().filter_map(|i| self.get(*i)).collect())
            .unwrap_or_default()
    }
    pub fn claims_of_in(&self, party: &str, scope: &str) -> Vec<&Claim> {
        self.claims_of(party)
            .into_iter()
            .filter(|c| c.scope == scope)
            .collect()
    }

    // ───────────────────────────── submission ─────────────────────────────

    pub fn assert(
        &mut self,
        author: &str,
        scope: &str,
        subject: Term,
        phi: Formula,
        deps: Vec<ClaimId>,
    ) -> Result<ClaimId, Rejected> {
        let id = self.claims.len() as ClaimId;
        if deps.iter().any(|d| *d >= id) {
            return Err(Rejected::NotEarlier);
        }
        let level = level_of(author, &subject);
        self.push(Claim {
            id,
            author: author.to_string(),
            scope: scope.to_string(),
            kind: ClaimKind::Assertion { subject, phi },
            deps,
            level,
        });
        Ok(id)
    }

    pub fn vouch(&mut self, author: &str, target: ClaimId) -> Result<ClaimId, Rejected> {
        let id = self.claims.len() as ClaimId;
        if target >= id {
            return Err(Rejected::NotEarlier);
        }
        let t = self.get(target).ok_or(Rejected::NoSuchTarget)?;
        let scope = t.scope.clone();
        let subject = self.content(target).ok_or(Rejected::NoSuchTarget)?.0;
        // A voucher's own level is derived the same way as anyone else's: how
        // close it stood to the thing it is now staking itself on.
        let level = level_of(author, &subject);
        self.push(Claim {
            id,
            author: author.to_string(),
            scope,
            kind: ClaimKind::Vouch { target },
            deps: vec![target],
            level,
        });
        Ok(id)
    }

    /// Submit a refutation. This is the `where ~φ` gate.
    ///
    /// The comm fires only if the supplied material genuinely falsifies what
    /// the target asserts. Otherwise nothing is recorded at all — the vendor's
    /// "disputed" state never arises, because an irrelevant accusation is not
    /// an accusation.
    ///
    /// The goal formula is wrapped once per reflection layer of the material.
    /// This matters: a quoted report is not the behaviour, so it cannot falsify
    /// a behavioural formula directly — it has no transitions at all, and
    /// without the wrapping it would vacuously "refute" everything. A hearsay
    /// submission must satisfy `@(~φ)`: its *content* falsifies. The `Quoted`
    /// connective is what keeps the reflection levels from collapsing.
    pub fn refute(
        &mut self,
        logic: &impl OslfLogic,
        author: &str,
        target: ClaimId,
        material: Term,
        holds: &[Name],
        budget: Budget,
    ) -> Result<ClaimId, Rejected> {
        let id = self.claims.len() as ClaimId;
        if target >= id {
            return Err(Rejected::NotEarlier);
        }
        let t = self.get(target).ok_or(Rejected::NoSuchTarget)?;
        if let ClaimKind::Vouch { target: inner } = t.kind {
            return Err(Rejected::RefuteTheTargetInstead(inner));
        }
        let scope = t.scope.clone();
        let (_, phi) = self.content(target).ok_or(Rejected::NoSuchTarget)?;

        // Witnessing radius. To check `<K>φ` you must be able to build `K`, and
        // to build `K` you must hold its names. Note what this is NOT: nobody
        // granted these names and nobody can revoke them centrally. Holding a
        // name is possession, Invariant I's first mechanism — the capability
        // is the observation, not a permission to make it.
        let missing: Vec<Name> = phi
            .witnessing_radius()
            .into_iter()
            .filter(|n| !holds.contains(n))
            .collect();
        if !missing.is_empty() {
            return Err(Rejected::CannotConstructProbe { missing });
        }

        let level = level_of(author, &material);
        let (_, depth) = material.unquote();
        let mut goal = Formula::not(phi);
        for _ in 0..depth {
            goal = Formula::quoted(goal);
        }

        match logic.check(&material, &goal, budget) {
            Verdict::Sat => {}
            Verdict::Refused => return Err(Rejected::Refused),
            v @ Verdict::Unsat => return Err(Rejected::NotAFalsification(v)),
        }

        self.push(Claim {
            id,
            author: author.to_string(),
            scope,
            kind: ClaimKind::Refutation {
                target,
                trace: material,
            },
            // A refutation's Γ is empty: *targeting* a claim is not *depending*
            // on it. Only a vouch depends on its target, because only a vouch
            // asserts the target's content.
            deps: vec![],
            level,
        });
        self.refutations_of.entry(target).or_default().push(id);
        Ok(id)
    }

    fn push(&mut self, c: Claim) {
        self.by_author.entry(c.author.clone()).or_default().push(c.id);
        self.claims.push(c);
    }

    // ───────────────────────── content and standing ─────────────────────────

    /// What a claim asserts: the term it is about, and the formula it claims of
    /// it. Uniform across kinds — which is what makes the refutation gate
    /// uniform, and what makes a vouch fall with its target.
    pub fn content(&self, id: ClaimId) -> Option<(Term, Formula)> {
        let c = self.get(id)?;
        match &c.kind {
            ClaimKind::Assertion { subject, phi } => Some((subject.clone(), phi.clone())),
            ClaimKind::Vouch { target } => self.content(*target),
            // A refutation asserts something about the *target's* subject:
            // "that subject does not satisfy φ". The supplied trace is the
            // material offered in support, not the thing claimed about. Keeping
            // these apart is what makes a refutation refutable in turn — you
            // rebut it by showing the same subject does satisfy φ.
            ClaimKind::Refutation { target, .. } => {
                let (subject, phi) = self.content(*target)?;
                Some((subject, Formula::not(phi)))
            }
        }
    }

    /// Is this claim refuted?
    ///
    /// A refutation counts only if it is itself standing — so refuting a bad
    /// refutation *revives* the original claim and tarnishes the bad refuter.
    /// The recursion terminates because a claim may only target an earlier one.
    pub fn refuted(&self, id: ClaimId) -> bool {
        let Some(c) = self.get(id) else { return false };
        // A vouch asserts its target's content, so it falls exactly when the
        // target does. Falls-together, with no propagation machinery.
        if let ClaimKind::Vouch { target } = c.kind {
            return self.refuted(target);
        }
        self.refutations_of
            .get(&id)
            .map(|rs| rs.iter().any(|r| !self.refuted(*r)))
            .unwrap_or(false)
    }

    /// The material a claim offers: the trace for a refutation, the subject for
    /// an assertion, the target's material for a vouch.
    pub fn material(&self, id: ClaimId) -> Option<Term> {
        let c = self.get(id)?;
        match &c.kind {
            ClaimKind::Assertion { subject, .. } => Some(subject.clone()),
            ClaimKind::Vouch { target } => self.material(*target),
            ClaimKind::Refutation { trace, .. } => Some(trace.clone()),
        }
    }

    /// Distinct *sources* among a set of claims, after stripping reflection.
    ///
    /// Three trusters relaying one monitoring report are three quotations of one
    /// term; `unquote` recovers it and de-duplication is by term identity. The
    /// vendor states this rule and then enforces it with projection-policy
    /// bookkeeping; here it is arithmetic on the terms.
    pub fn distinct_sources(&self, ids: &[ClaimId]) -> usize {
        let mut set: BTreeSet<Term> = BTreeSet::new();
        for id in ids {
            if let Some(m) = self.material(*id) {
                let (root, _) = m.unquote();
                set.insert(root.clone());
            }
        }
        set.len()
    }
}

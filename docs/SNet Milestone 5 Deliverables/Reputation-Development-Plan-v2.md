# Development Plan — Reputation as Spatial-Behavioural Claims

**Revision 2.** Reorganised around the claim ledger: reputation arises from claims adjudicated against countervailing evidence, not from evidence accumulated about a subject.

**Substrate:** `F1R3FLY-io/f1r3node-rust`, branch `feature/cost-accounting-transpiler` (HEAD `0f6ee98`).
**Assumed landing:** the `where`-clause modality, with fixed-point operators — see §2.
**Counter-proposal to:** SNet Milestone 5 design package.

---

## 0. The three invariants

Everything below is downstream of three rules. They are the acceptance criteria for the whole programme.

### Invariant I — No access-control list, anywhere

No contract consults a table of who may do what. Mechanically auditable: search the deployed rholang and the Rust support crates for any structure mapping a principal to permitted actions. If one exists, the design has regressed.

Every admission decision resolves to one of three mechanisms, all of which exist or are scheduled:

| Mechanism | What it decides | Where it lives |
|---|---|---|
| **Possession** | whether you can address a channel at all | rho, unmodified |
| **Satisfaction** | whether a submitted term bears the property claimed of it | `for (t <- c where φ) P` |
| **Funding** | whether the action is paid for | `normalizer/cost_accounting/oslf.rs` |

No truster manifest, no issuer-capability registry, no `authorization version`, no per-action role check. Those are the vendor's answer to R3 (truster cartel capture) and they are the attack surface they were meant to defend.

### Invariant II — A reputation type is a formula, not a string

Every reputation type is a formula φ in the OSLF-generated logic for the shard's GSLT. If a proposed type cannot be written as a formula it is not a type; it may still be an observation, but it earns no judgment and admits no refutation.

`equivocation/slashing` as a string supports one operation: equality. As a formula it supports negation (checkable refutation), conjunction and implication (entailment, hence a principled account of cross-scope reuse), and modal depth (a coverage denominator).

### Invariant III — The canonical unit is the claim, not the evidence event

This is the change from revision 1, and it reverses the direction of fit.

The vendor's canonical record is evidence *about* a subject; reputation is a function of the pile. Under the identity-indexed construction, the canonical record is the set of claims a party has **asserted**, and evidence is not the substrate at all — it is refutation material, the adversary rather than the ground.

Three consequences that reshape the whole design:

- **Reputation is a liability structure, not an asset pile.** You do not accumulate it; you expose surface and survive. Making more claims can only lower or maintain your standing.
- **A party who has never claimed anything has no standing** — not a bad one. Silence is free and worth nothing.
- **The denominator problem dissolves.** The vendor's Q7 asks how much of what *should* have been observed was observed, which is unbounded and which they concede they cannot compute. Under the claim model the denominator is the party's own claim set, furnished by the party in the act of asserting.

This is also why reputation is constitutive rather than possessive: it sits in subject position and cannot transfer, because it is a record of exposure survived rather than a stock of anything.

---

## 1. The order

Reputation is not a scalar and, at the top, is not a projection either. It is membership in classes defined by formulae, decidable by model checking.

### 1.1 The two classes

Let `Claims(A)` be the claims A has asserted, and let a claim be *refuted* when a well-formed refutation stands against it (§5).

**Sterling** — no claim of A has ever been refuted. As a formula over the community's transition system this is a **safety property**, a greatest fixed point:

```
Sterling(A)  ≡  νX. ( ∀c ∈ Claims(A). ¬Refuted(c) ) ∧ [·]X
```

*Always, no claim of A is refuted.* It holds coinductively — it stands until a counterexample arrives, and then dies.

**Stellar** — additionally, every claim of A is *proven*: it has a well-founded derivation whose premises are claims of parties who are themselves stellar. That recursion is a **least** fixed point:

```
Proven(A)   ≡  μS. { A : ∀c ∈ Claims(A). c has a well-founded derivation
                          whose premises are claims of parties in S }
Stellar(A)  ≡  Proven(A) ∧ Sterling(A)
```

So `Stellar ⊆ Sterling`, and the two classes have genuinely different logical characters: stellar demands positive construction (μ), sterling demands only that nothing has gone wrong (ν).

### 1.2 Why stellar must be μ and not ν

This is not a technicality. It is the collusive attestation ring dissolved.

A closed clique of parties whose claims cite only each other satisfies the *coinductive* condition vacuously — under ν the ring is admitted as stellar. Under μ the derivations must be well-founded, grounding out in claims with empty Γ, and the ring never enters at any stage of the construction.

Their **R1** ("collusive attestation ring," Critical, blocks incentive activation, mitigated by correlated-cluster analysis and metamorphic tests) is answered by choosing the right fixed point. It also lines up with the well-foundedness discipline already established in the extension note — E1 lean representatives, E2 hereditary with μ decreasing.

### 1.3 One refutation, and what it does not mean

Both classes are universally quantified over the claim set, so a single counterexample falsifies. That brittleness is correct and should not be weakened, but it needs stating precisely:

**Sterling is a guarantee, not a rank.** It says: rely on any claim of this party without checking, because none has ever failed. One failure voids the guarantee — correctly, since the guarantee was universally quantified. **A void guarantee is not absent standing.**

A party with a thousand surviving claims and one refutation sits at the top of the tail. A party with three claims and one refutation sits near the bottom. Both are out of sterling. The classes are narrow and rare by design; nearly everyone worth trusting lives in the tail, and being tarnished is the normal condition of a productive career.

Much of "the eminent can be wrong" is also *wrong outside their scope* — sterling in ψ₁, tarnished in ψ₂. Namespace indexing (§6) handles that directly, which is their **R6** (scope laundering) solved by construction rather than by blanket prohibition.

### 1.4 The meet, at two levels

Standing over a claim set is a **meet**, not a sum or an average — which is why one bottom element drags the whole thing down. Note that the meet appears twice:

- within a single claim, over the evidence-level order, giving refutation strength;
- across claims, over a party's claim set, giving standing.

Same operation at two levels. Worth stating as such in the accompanying note.

### 1.5 Two open decisions

**(a) The empty claim set.** `∀` over an empty set is vacuously true, so a party who has never claimed is vacuously *sterling*. The recommended fix is to make standing a **pair** — what you exposed, and what survived — so a silent party sits at the bottom of the first component rather than the top of the second. The risk is that this smuggles a magnitude back into what is otherwise a purely logical order; §5.3's discipline applies.

**(b) Retraction.** Recommended: a claim withdrawn *before* refutation drops you out of stellar (which demands a proof) while leaving sterling intact (which demands only that nothing countervailed). Withdrawal *after* refutation restores nothing. This gives retraction a real but partial cost without introducing a decay parameter.

---

## 2. Phase 0 — Land the modality (hard dependency)

The `where` clause is not in the parser. `rholang-parser` is pinned at `github.com/F1R3FLY-io/rholang-rs` rev `c163755`, and there is no `WhereClause` node in the AST this branch consumes. Nothing starts until Phase 0 ships.

### 2.1 Grammar

```
for( p_11 <- c_11 & … & p_m1 <- c_m1 ; … ; p_1n <- c_1n & … & p_mn <- c_mn
     where φ ) P

φ, ψ ::= true | false | ground-formula-from-language-def
       | ~φ | φ & ψ | φ \/ ψ | φ => ψ
       | spatial-connectives-from-language-def
       | <K>φ
```

`&` joins within a group, `;` separates groups; the binds scope the variables φ may mention.

### 2.2 Fixed points are a requirement, not an option

§1 puts μ and ν in the classes, so the `logic:` stanza of the reputation language definition must admit fixed-point operators — HML with fixed points, i.e. the modal μ-calculus over the community's transition system. This is a specific and consequential demand on the target logic specification, and it carries a cost (§7). It should be decided at the top of Phase 1 rather than discovered later.

### 2.3 The checker port

Mirror the shape already established by `cost_accounting/oslf.rs` — a trait with conformance laws and an Anti-Corruption Layer against the native crate:

```rust
pub enum Verdict { Sat, Unsat, Refused }   // budget exhausted ≠ false

pub trait OslfLogic {
    fn check(&self, term: &Par, phi: &Formula, budget: Tokens) -> Verdict;
}
```

**`Refused` is load-bearing and must not be collapsed.** It is the mechanical form of "absence of evidence is not evidence of absence." A `where` clause admits on `Sat` only; a *refutation* channel admits on `Unsat` only, so a budget-exhausted check can never be laundered into a refutation. The vendor states this as policy in four documents; here it is a variant in an enum.

### 2.4 Reference implementation

The Gillespie prototype (`publications/rho-life/Gillespie`) already assumes the behavioural connective and ships `logic/{formula,check,partition}.rs` — `Sep`, `ListAt`, `PosQuant`, budgeted satisfaction — plus `redex.rs`, where a redex is a **selection, not a term up to congruence**. Preserve that decision: derivation multiplicity is what separates "one event attested three times" from "three events."

### 2.5 Conformance laws

By analogy with `law_sound` / `law_reject_underfunded` / `law_supply_monotone` / `law_decidable` in `oslf.rs`:

- `law_sound` — a term built from φ's characteristic formula satisfies φ.
- `law_no_false_refutation` — `check(t,φ) = Sat` ⟹ `check(t,~φ) ≠ Sat`.
- `law_budget_monotone` — more budget never flips `Sat`↔`Unsat`; it may only resolve `Refused`.
- `law_refusal_is_not_falsity` — there exist `(t,φ,b)` with `Refused` at `b` and `Sat` at `b' > b`. A property the implementation must **exhibit**, not avoid.

**Exit:** a for-comprehension whose firing is decided by `<K>φ` on a real node, against the `space` and `rhocalc` language definitions already shipped in `mettail-rust/languages/src/`.

---

## 3. Phase 1 — The claim ledger

### 3.1 The reputation GSLT

Define the reputation object language as a `language!` block (mettail-rust macro syntax: `LanguageDef { name, options, types, literals, terms, equations, rewrites, logic }`):

```
language! {
  name: Reputation,
  types: { Party, Formula, Claim, Trace },
  terms: {
    Claim . claim(by: Party, phi: Formula, deps: Bag(Claim)) ,
    Claim . vouch(by: Party, tgt: Claim) ,        // §5 — a claim about a claim
    Claim . refute(by: Party, tgt: Claim, tr: Trace) ,
    …
  },
  equations: { … },
  rewrites: {
    discharge . claim(a, phi, {c, ...rest}) ~> claim(a, phi, rest)  when c stands ,
    …
  },
  logic: { … }        // must include fixed points — §2.2, §7
}
```

Note that `vouch` and `refute` are **constructors of `Claim`**. This is the structural core of the revision: everything a party does that bears on reputation is a claim in that party's own subject position, and therefore exposes that party.

### 3.2 Γ is a channel, not a field

The judgment

```
@B : ψ_store,  @C : ψ_auth   ⊢   @A : φ_db
```

deploys as a process that **cannot reduce** until B's and C's standing claims are supplied. Discharge is rendezvous:

```rholang
new claimA in {
  for ( pB <- standing(@B) & pC <- standing(@C)
        where <K>ψ_store & <K>ψ_auth )
  { standing(@A)!(φ_db) }
}
```

Three consequences, none requiring a schema field:

1. **The dependency is real.** The vendor has no representation of one party's capability depending on another's; their provenance graph relates records, not capabilities.
2. **Invalidation cascades for free.** Retract B's standing and A's judgment stops being re-derivable — no reverse-dependency index, no Q26 fanout benchmark, no policy-bounded affected-context set. Their Introduction promises this cascade; their Evidence and Claims Model §7 delivers prospective-by-default, which is no cascade at all.
3. **Composition is proof composition**, so the μ of §1.1 is exactly the well-founded discharge of Γ.

### 3.3 Deliverable

Reputation `language!` definition with the logic fragment chosen; discharge rewrite; a two-level dependency chain on a local shard where retracting a premise demonstrably stops the dependent claim re-deriving.

---

## 4. Phase 2 — Deciding the classes

Stellar and sterling are **not projections**. They are formulae, checkable in a `where` clause, with no weights, no policy version, no cadence, and no snapshot. This removes the greater part of the vendor's projection machinery from the top of the order.

```rholang
for ( _ <- query(@A) where Sterling(@A) ) { … }
```

`Sterling` and `Stellar` expand to the μ/ν formulae of §1.1 in the generated logic. Budget exhaustion returns `Refused` — which, correctly, is neither "sterling" nor "tarnished" but "not determined within budget."

### 4.1 What this replaces

| Vendor construct | Here |
|---|---|
| Projection policy versioning for the primary answer | none — the class is a formula |
| Deterministic projection engine + replay-equivalence audit harness | none at this level |
| Epoch cadence, snapshot certification, immutable published results | none at this level (retained for the tail, §6) |
| Coverage percentage over an uncomputable denominator | the party's own claim set |
| "Disputed" as a terminal answer state | `Sat` / `Unsat` / `Refused` |

### 4.2 Deliverable

`Sterling` and `Stellar` as formulae in the generated logic; class membership decided on a real shard; the ring fixture — a closed clique of mutually-citing parties — demonstrably admitted by ν and **rejected by μ**. That fixture is the RG1/R1 evidence, discharged as a structural property rather than a cluster-analysis heuristic.

---

## 5. Phase 3 — Claiming about claims

### 5.1 Refutation is a claim

A refutation of `@A : φ` is admitted only if the submitted trace actually falsifies φ:

```rholang
contract refute(@c, @trace) = {
  for ( _ <- gate(c) where ~φ_of(c) )
  { standing(c)!("refuted", trace) }
}
```

- A trace that does not falsify φ **never fires the comm** — not recorded as disputed, not recorded at all.
- Budget exhaustion returns `Refused`, which does not admit. "We could not check in time" cannot become an accusation.
- **The refutation is itself a claim by the refuter.** A refutation later shown to rest on falsified material refutes the refuter, dropping *them* out of stellar and sterling.

Their **R8** (negative-evidence weaponisation, mitigated by rate limits, deadlines, response rights and abuse consequences) dissolves by symmetry rather than by governance. Funding remains the second line, not the first: `oslf.rs`'s `is_funded` already prices the action and `law_reject_underfunded` already guarantees no fuel is conjured.

**"Disputed" stops being the modal answer.** In the vendor's design, claiming is cheap and tagging `refutes` is cheap, so equilibrium is that every interesting query returns `disputed` with two piles and no adjudication (their Q10, open). Here a claim and a well-formed refutation of it cannot both stand. Genuine simultaneous support and refutation still occurs — the dual structure is real — but is confined to cases where the *evidence levels* differ, which is where the meet over the level order gives a graded answer.

### 5.2 Vouching is a higher-order conditional claim

This is how a growing body of proven, unrefuted claims lends weight — not as a scalar accruing to the voucher, but as the usefulness of the voucher's endorsement to others.

A cannot assert `@C : φ`; C occupies the subject position and reputation does not transfer. What A can do is assert, in A's own subject position, a claim whose subject matter is C's claim and whose refutation condition is tied to it:

```rholang
new v in {
  standing(@A)!( vouch(@A, @c_C) ) |
  for ( _ <= refuted(@c_C) ) { refuted(v)!(*v) }     // C falls ⇒ A's vouch falls
}
```

**Vouching is claiming.** You cannot lend weight to anyone without staking yourself, and what moves between parties is a conditional you authored, not a quantity that left you. This is precisely the derived higher-order conditional operation of the position paper, and it is why the calculus must be reflective: a vouch is a judgment whose subject matter is a judgment, so `@(claim)` has to be first-class.

Evidence levels find their real home here. A vouch grounded in your own participation is a different object from a vouch relaying another's report, and the level is read off your position rather than declared (§5.4).

**A vouching ring is a shared fate, not shared credit.** A vouches for B, B for A: neither becomes sterling by it, and when either fails both fall. Collusion increases correlated exposure while adding nothing to standing, so a ring is fragile in proportion to its size — the inverse of the usual Sybil dynamic. That is **R1 and R5 together**, structurally, and it composes with §1.2: the ring is excluded from stellar by μ and made brittle in sterling by shared fate.

### 5.3 Where the magnitude legitimately comes from — and its discipline

Between two sterling parties, the thousand-claim vouch is worth more than the three-claim vouch. Not because sterling admits degrees — it does not. Because the number of surviving claims is evidence about the voucher's **discrimination**: their demonstrated ability to assert only what holds. That measure has the same honest denominator as everything else — the voucher's own claim set.

**Discipline (mandatory).** This weight is a number, and the framework's complaint about scalars is that they are gameable. It survives only under a rule:

> The vouch weight is not a scalar *reputation*. It is a confidence in one specific derivation, indexed by voucher, claim, type and scope, recomputed per query, and **never cached, published, or shipped**. The moment it is serialised into a portable value it has become the thing we rejected.

Enforce it in the interfaces: there is no field anywhere in a response envelope that carries a party-level number.

### 5.4 Evidence levels, derived rather than declared

Using BIHOL's labels — minimal enabling contexts, IPO — for a transition `t --c--> t'`:

| Level | Criterion |
|---|---|
| **Direct** | the claimant *is* a component of the minimal enabling context `c` |
| **Witnessed** | the claimant holds a name occurring in `c` |
| **Hearsay** | the claimant holds only `@(…)` — a quoted report, one reflection level up |

Nobody self-declares. Two things fall out:

**Hearsay non-amplification is a theorem.** `@@P` dereferences to the same `P`, so the source is recoverable by `*` and de-duplication is by name identity. The vendor states the rule correctly in their §5 and then enforces it by projection-policy bookkeeping (Q10, open).

**The cross-chain import question answers itself.** Their package classifies Alice's import of a chain-x slashing event as *witnessed* because she verified the finalised record herself — a definitional call made by committee, load-bearing for the entire V1 evidence base, and probably wrong. Structurally there is nothing to decide: Alice holds no name in the minimal enabling context of chain-x's transition, only a quoted report. **It is hearsay**, and the calculus says so before anyone has an incentive about the answer. The honest consequence is that V1's external-import evidence base is hearsay-grade, and that should shape what is claimed on it.

### 5.5 The unforgeability requirement

A *reflected* name `@[*subj, @φ]` is derivable by anyone who knows the components: **unguessable but forgeable**, so it cannot carry authority. A `new`-bound name is unforgeable. Observation and vouch channels must be `new`-bound and handed out, never reconstructible from public identity data. `sig.rs`'s `DOMAIN_BOUND` ring-fencing already implements exactly this distinction for signatures and is the model to follow.

### 5.6 Deliverable

Refutation contract with the `where ~φ` guard and the refuter-stakes-themselves link; vouch as a `Claim` constructor with the falls-together wiring; level assignment as a function of transition label and held names. Adversarial fixtures: irrelevant, malformed and budget-exhausting refutations must all fail to record; a false voucher must lose standing; three relays of one source must dedup to one. This is most of RG2, discharged as proof obligation rather than simulation.

---

## 6. Phase 4 — The tail, scope, and where projections legitimately live

### 6.1 The tail is where policy belongs

Once out of stellar and sterling, the meet says "bottom" for everyone, which is useless. The tail needs a graded treatment: ratio of refuted to total, weighted by the modal strength of the refutation, the standing of the refuter, and how long the claim stood before falling.

**This is where Kolonin's temporal weighted liquid rank actually belongs** — and it is, by accident, where the vendor put it (P3, "a candidate projection, not the default"). They had the placement right and the referent wrong: it ranks the tail, not the community.

Note the circularity honestly. Vouch weight depends on standing, standing depends on vouches: the tail's weighting is a fixpoint computation and inherits liquid rank's convergence and gaming exposure in full. **That circularity is confined to the tail.** Stellar and sterling remain non-circular — μ and ν over the claim relation, decidable, no weights.

So the vendor's projection apparatus is retained here and only here: policy versioning, deterministic replay, epoch cadence, immutable snapshots. Express the projection as a catamorphism over the history (`H`'s record of rewrite events, priced by `C`) and incremental-vs-full agreement becomes fold fusion rather than the replay-equivalence audit harness of their Architecture §7.2. Two cautions carry over from the extension note: transition-vs-derivation multiplicity for any weighted lift (the Gillespie `redex.rs` selection discipline is the fix, already implemented), and cost as bounds, not identity.

### 6.2 Scope is a namespace

A scope is a namespace, and a namespace is a spatial-behavioural formula `@ψ` — a class of names, not a string. Then:

- **No-carry-over** is a theorem about name disjointness, not a validation rule (their PRD-F15, AD-3, R6).
- **Legitimate carry-over becomes expressible**: a claim in `@ψ₁` licenses a claim in `@ψ₂` when there is a funded reduction at the join. The vendor must ban all reuse because they can license none.
- **Sterling is scope-indexed**, so eminence in ψ₁ confers nothing in ψ₂ — the anti-halo property, by construction.
- **Shard topology and scope structure are the same object.**
- The funding judgment indexed by a namespace formula, `Δ → Δ(φ)`, gives cross-namespace cost as a function of tree distance — which is what their Q17 (how local projections combine without a large shard dominating) actually needs.

### 6.3 The consumer boundary is theirs

Keep it unchanged. Their **AD-6** (a result becomes consumer state only after independent verification and an ordinary consumer-local deploy) and **AD-4** (evidence queries and projection queries use distinct response contracts) are good architecture. AD-4 acquires extra force here: the class query and the tail projection are now genuinely different kinds of object, so the distinct-contract rule is no longer a convention but a type distinction.

---

## 7. What this costs — the adequacy dial

State it up front rather than discovering it in review.

Adequacy is a property of the **target logic specification**, not of the generating machinery: a generated logic lacking something like both negation and conjunction is not adequate. And a logic whose model checking terminates is necessarily not adequate for the whole of a Turing-complete GSLT. Decidable `where`-clause checks and formulae that separate exactly what interaction separates are in structural tension.

§2.2 raises the price: fixed-point operators are now required, and μ-calculus model checking is decidable for finite-state systems and not in general. So the `logic:` stanza is a real decision with a real cost:

- **Restrict the GSLT fragment** — necessarily restricts the spatial and behavioural connectives, since they are generated from it.
- **Restrict the connectives** — collection-semantics connectives can cause non-termination independently.
- **Budget** — the general case is handled by an inference token budget, which is why `Refused` exists.

Recommendation: choose a fragment in which the first reputation types and the class formulae are decidable, and price everything else with budgets, accepting `Refused` as a first-class answer. A system that says "not determined within budget" is strictly more honest than one returning a coverage percentage over a denominator it cannot compute.

---

## 8. What genuinely remains political

This plan does not dissolve governance. It moves the decisions from *lists of people* to *published formulae*.

1. **Which φ.** Writing "block-production reliability" as a formula is a social act — but the result is public, checkable, and falsifiable by anyone holding the relevant names, unlike a truster manifest, which is public and *unfalsifiable*.
2. **The logic fragment** (§7). Which connectives are admitted, and therefore what is decidable.
3. **The budget schedule.** How much inference a check may consume before `Refused`, and who pays.
4. **The tail weighting** (§6.1). Genuinely a policy, genuinely versioned — and now confined to the tail.

Against the vendor's thirty: Q1, Q3, Q7, Q10, Q15 and most of Q26 are subsumed by items 1, 2 and 4. Q2, Q6, Q12, Q28 — the authority questions — are dissolved by Invariant I. Q5 (what "stored in F1R3FLY" means, currently driven by an AI-generated summary of an unavailable document) is answered by the funding judgment.

---

## 9. Sequencing

| Stage | Content | Exit evidence |
|---|---|---|
| **0** | `where`-clause modality with fixed points; `OslfLogic` port; three-valued verdict | Four conformance laws green; `where`-gated comm firing on a real node |
| **1** | Reputation `language!` def; logic fragment chosen; claim ledger; Γ-as-channel | Two-level dependency chain where retracting a premise stops the dependent claim re-deriving |
| **2** | `Sterling` / `Stellar` as μ/ν formulae; class membership by model check | Mutual-citation ring admitted by ν and **rejected by μ**. Replaces R1's cluster analysis |
| **3** | Refutation with `where ~φ` and refuter-stakes-self; vouch as higher-order conditional; levels derived | False refuter loses standing; false voucher loses standing; relays dedup by name identity; cross-chain import classifies as hearsay with no policy decision. Replaces most of RG2 |
| **4** | Tail projection as catamorphism; namespace-as-`@ψ`; funding judgment `Δ(φ)` | Fold fusion replaces the replay-equivalence harness; no-carry-over by disjointness; **no party-level number in any response envelope** |
| **5** | Consumer boundary | Unchanged — keep their RG5 |

---

## 10. Open problems to state, not hide

1. **Reflection and congruence.** BIHOL's congruence theorem for rho covers `out(n,-)`, `in(n,-)`, `-|-`, `*(@(-))`, but reflection breaks congruence for contexts with a hole under `@`, since communication turns on name *equality* rather than bisimilarity. Both the hearsay level and the vouch construction live under `@`. Keep hearsay out of load-bearing entailment until this closes; this is the counterpart of `op_@` in the extension note's open problems, and it is now more central than in revision 1 because vouching depends on it.
2. **Redex-RPO existence.** The label discipline inherits BIHOL's hypotheses, stated as hypotheses in the extension note and open goals in the BIHOL draft.
3. **Adequacy vs. termination** (§7), now with fixed points raising the price. Not resolvable, only dialled; the dial setting is a deliverable.
4. **Binding**, scoped out of the extension note as the largest gap. The reputation language uses binders.
5. **Whether the vouching market clears.** If vouching costs standing, a rational sterling party never vouches. The dial that should save it is claim strength — `<K>φ` (I saw one instance) stakes far less than a universally quantified claim and is worth correspondingly less, so **the weight of a vouch and its cost are the same quantity: how strong a statement you made.** That principle also governs a party's own claims, which suggests it is load-bearing rather than a patch. But whether vouching actually occurs at a useful rate is empirical and the design cannot settle it.

None of these is a reason to prefer the manifest-based design. A manifest has no open problems because it makes no claims.

---

## 11. The one-line summary

The vendor's package states, correctly and repeatedly, that a signature proves attribution and not truth — and then builds every safeguard out of signatures and lists of who may sign. Here nobody is granted anything. You speak where you hold a name; your claim is admitted only if the term satisfies the formula; every claim you make, including every vouch and every refutation, is exposure you have chosen to take on. Standing is what survives that exposure, and it cannot be transferred, purchased, or conferred — only staked and kept.

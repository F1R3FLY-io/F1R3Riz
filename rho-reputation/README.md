# rho-reputation — prototype

Reputation as spatial-behavioural claims. Implements
`Reputation-Development-Plan-v2.md`.

What lives in rholang lives in `rholang/reputation.rho`. What does not lives in
Rust, here.

```
cargo test          # 22 tests: 5 conformance laws, 17 structural results
cargo run --bin demo
```

No dependencies. Builds on rustc 1.75.

---

## The split

| Layer | Where | Runs today |
|---|---|---|
| Language definition, claim/vouch/refute contracts, `where` gates, Γ-discharge joins, class queries | `rholang/reputation.rho` | **No** — needs the `where` clause; `rholang-parser` is pinned at `rholang-rs` rev `c163755` with no `WhereClause` node |
| Formula language, satisfaction checker, budget, three-valued verdict | `src/formula.rs`, `src/check.rs` | Yes |
| Claim ledger, refutation gate, standing recursion, evidence levels | `src/ledger.rs` | Yes |
| The order: Sterling (ν), Proven (μ), Stellar | `src/classes.rs` | Yes |
| Tail grading, vouch weight, consumer envelope | `src/tail.rs` | Yes |
| Conformance laws | `src/laws.rs`, `tests/laws.rs` | Yes |

The Rust half is the reducer-side machinery a `where` clause dispatches to.
`check(term, φ, budget) == Sat` is exactly what makes
`for (t <- c where φ) P` fire.

## The three invariants, and where each is enforced

**I — no ACL anywhere.** There is no map from a party to a set of permitted
actions in this crate. Two tests hold the line from both directions:
`an_unknown_party_can_refute_if_the_material_falsifies` (a party with no
history at all can refute a Stellar party's claim) and
`standing_does_not_buy_admission` (a Stellar party cannot refute with material
that does not falsify). Admission is possession, satisfaction, or funding —
nothing else.

**II — a type is a formula.** `formula::Formula`, never a string. `modal_depth`
is the coverage denominator: checking `<a><b>φ` requires observations of depth
two. Contrast the vendor's Q7, which asks how much of what could have been
observed was observed — a quantity they concede they cannot compute.

**III — the canonical unit is the claim.** `ledger::Ledger` is a claim ledger.
Asserting, vouching and refuting are all `ClaimKind` variants, so every one of
them exposes its author. Evidence appears only as refutation material.

## What the tests establish

Each of these replaces something the vendor package proposes to establish by
simulation, fixture campaign, or governance process.

| Test | Replaces |
|---|---|
| `the_ring_survives_nu_and_is_excluded_by_mu` | **R1**, collusive attestation ring. Same operator, two fixed points; ν admits the ring, μ excludes it |
| `a_vouching_ring_is_shared_fate` | **R1/R5** again, independently: one failure takes the whole ring, so collusion buys correlated exposure and nothing else |
| `irrelevant_accusations_leave_no_trace`, `refuting_the_refutation_revives_and_tarnishes` | **R8**, negative-evidence weaponisation. Dissolved by the `where ~φ` gate and by symmetry, not by rate limits and deadlines |
| `scope_does_not_launder` | **R6**, scope laundering, by construction rather than by blanket prohibition |
| `relays_do_not_multiply_a_source`, `a_relay_cannot_refute_by_being_a_relay` | Hearsay non-amplification, as arithmetic on terms rather than projection-policy bookkeeping (their Q10) |
| `refusal_is_not_an_accusation`, `refusal_is_exhibited_not_avoided` | "Unknown must not silently become good" — a policy in four of their documents, a variant in an enum here |
| `a_retracted_premise_unproves_without_refuting` | Their promised invalidation cascade, which their §7 delivers prospective-by-default, i.e. not at all |
| `silence_buys_nothing` | `∀` over an empty claim set is vacuously true; without the non-emptiness requirement a party who never claimed would be vacuously Sterling |
| `one_refutation_voids_the_guarantee` | Sterling is a guarantee, not a rank. Forty surviving claims buy no exemption |
| `tail_assessment_is_not_portable` | The never-serialise discipline, enforced by `!Send + !Sync` rather than by code review |

## Three results worth reading the code for

**`classes::proven` takes the fixed point as a parameter.** That is deliberate:
the ring result is *demonstrated* rather than asserted. One operator, two fixed
points, different answers, and the difference is the whole anti-collusion story.

**`ledger::refuted` is mutually recursive with standing.** A refutation counts
only if it is itself standing, so refuting a bad refutation revives the original
claim and tarnishes the bad refuter. Termination is free: a claim may only
target an earlier one.

**`check::sat` wraps the goal once per reflection layer.** A quoted report has
no transitions, so checked naively against `~φ` it comes back `Sat` and would
refute anything at all. `a_relay_cannot_refute_by_being_a_relay` exhibits the
trap and the fix.

## Known simplifications, stated not hidden

- **`level_of` approximates.** The real criterion is membership in the minimal
  enabling context (IPO), per BIHOL. Here: reflection depth > 0 is hearsay;
  otherwise the claimant's own channel appearing in the term counts as
  participation. The *shape* — derived, not declarable — is what the real
  implementation must preserve.
- **`Sterling` has no temporal iteration.** Over an append-only ledger with
  permanent refutation the temporal ν collapses to a pointwise check, since the
  property can only go from true to false. Stated as a theorem in
  `classes::sterling`, not left to look like an optimisation.
- **The term model has no binders and no substitution.** `Send`/`Recv` carry no
  payload binding. Binding is open problem 4 in the plan and the reputation
  language uses binders, so this gap is real.
- **`MAX_SPLIT_COMPONENTS` refuses rather than truncates.** Truncating the
  split space would turn "we did not look" into "it is not there", which is the
  exact failure `Refused` exists to prevent.
- **Reflection and congruence.** BIHOL's congruence theorem does not cover
  contexts with a hole under `@`, because communication turns on name equality
  rather than bisimilarity. Both the hearsay level and the vouch construction
  live there. Open problem 1 in the plan, and more load-bearing here than in
  revision 1 of it.

## What is still theirs

The consumer boundary. Their **AD-6** (a result becomes consumer state only
after independent verification and an ordinary consumer-local deploy) and
**AD-4** (evidence queries and projection queries use distinct response
contracts) are good architecture. AD-4 gains force here: a class query and a
tail grading are now different kinds of object, so the distinct-contract rule
is a type distinction rather than a convention.

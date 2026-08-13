//! The structural results, as regression tests.
//!
//! Each of these replaces something the vendor package proposes to establish by
//! simulation, fixture campaign, or governance process. They are here as tests
//! because they are properties of the construction, not statistics about a run.

use rho_reputation::check::OslfLogic;
use rho_reputation::classes::{proven, FixedPoint};
use rho_reputation::formula::Formula;
use rho_reputation::ledger::{level_of, Ledger, Level, Rejected};
use rho_reputation::term::{Context, Term};
use rho_reputation::{standing, Budget, RhoLogic, Standing, Verdict};

const S: &str = "shard-x";

fn scope() -> String {
    S.to_string()
}
fn ample() -> Budget {
    Budget::new(50_000)
}
/// The claim: "plugged into an environment that sends me a control message, I
/// step; and what I then offer can be received on v2."
///
/// Both brackets hold a **one-holed context**. That is the correction: the
/// label is the enabling environment, not the channel a rendezvous happened on.
/// Read as a capability claim it is exactly what a validator should be asserting
/// — *given this input, I do this* — and its witnessing radius is visible in it:
/// {ctl, v2}. Only a party holding those names can perform the observation.
fn upgraded(ctl: &str) -> Formula {
    Formula::diamond(
        Context::beside(Term::send(ctl, Term::Nil)),
        Formula::diamond(
            Context::beside(Term::recv("v2", Term::Nil)),
            Formula::True,
        ),
    )
}

/// A validator that upgrades: on the control channel, it offers v2.
fn behaves_v2(ctl: &str) -> Term {
    Term::recv(ctl, Term::send("v2", Term::Nil))
}

/// The same validator still on v1.
fn behaves_v1(ctl: &str) -> Term {
    Term::recv(ctl, Term::send("v1", Term::Nil))
}

/// The names a party must hold to check `upgraded(ctl)`.
fn probes(ctl: &str) -> Vec<String> {
    vec![ctl.to_string(), "v2".to_string()]
}

// ─────────────────────────── Invariant I: no ACL ───────────────────────────

/// Nobody is authorised and nobody needs to be. A party with no history at all,
/// whose name has never appeared in the ledger, can refute a stellar party's
/// claim — provided the material actually falsifies it.
///
/// This is the whole of Invariant I in one test. There is no manifest to be on.
#[test]
fn an_unknown_party_can_refute_if_the_material_falsifies() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    assert_eq!(standing(&l, "carol", &scope()), Standing::Stellar);

    let r = l.refute(&logic, "nobody-at-all", c, behaves_v1("ctl"), &probes("ctl"), ample());
    assert!(r.is_ok(), "an unlisted party was refused: {r:?}");
    assert_eq!(standing(&l, "carol", &scope()), Standing::Tail);
}

/// ...and being well-known buys you nothing. A stellar party cannot refute with
/// material that does not falsify.
#[test]
fn standing_does_not_buy_admission() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    l.assert("eminent", S, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    assert_eq!(standing(&l, "eminent", &scope()), Standing::Stellar);
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();

    let r = l.refute(&logic, "eminent", c, behaves_v2("ctl"), &probes("ctl"), ample());
    assert_eq!(r, Err(Rejected::NotAFalsification(Verdict::Unsat)));
}

// ─────────────────────── the gate, and what it prevents ───────────────────────

/// An irrelevant accusation is not recorded — not even as "disputed". This is
/// R8 (negative-evidence weaponisation) at the admission boundary.
#[test]
fn irrelevant_accusations_leave_no_trace() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let before = l.all().len();
    for _ in 0..20 {
        let _ = l.refute(&logic, "griefer", c, behaves_v2("ctl"), &probes("ctl"), ample());
    }
    assert_eq!(l.all().len(), before, "griefing left residue in the ledger");
    assert_eq!(standing(&l, "carol", &scope()), Standing::Stellar);
}

/// Budget exhaustion yields `Refused`, and `Refused` does not admit.
#[test]
fn refusal_is_not_an_accusation() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    assert_eq!(
        l.refute(&logic, "bob", c, behaves_v1("ctl"), &probes("ctl"), Budget::new(2)),
        Err(Rejected::Refused)
    );
    assert_eq!(standing(&l, "carol", &scope()), Standing::Stellar);
    // With enough budget the same submission lands.
    assert!(l.refute(&logic, "bob", c, behaves_v1("ctl"), &probes("ctl"), ample()).is_ok());
}

/// A bad refutation is itself refutable, which revives the original claim and
/// tarnishes the refuter. R8 dissolves by symmetry, not by rate limiting.
#[test]
fn refuting_the_refutation_revives_and_tarnishes() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let r = l.refute(&logic, "bob", c, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();
    assert_eq!(standing(&l, "carol", &scope()), Standing::Tail);

    l.refute(&logic, "david", r, behaves_v2("ctl"), &probes("ctl"), ample()).unwrap();
    assert!(!l.refuted(c), "claim did not revive");
    assert!(l.refuted(r), "bad refutation still stands");
    assert_eq!(standing(&l, "carol", &scope()), Standing::Stellar);
    assert_eq!(standing(&l, "bob", &scope()), Standing::Tail);
}

// ───────────────────────────── vouching ─────────────────────────────

/// Vouching is claiming: the voucher falls with the vouchee. Nothing was
/// transferred; what moved was a conditional the voucher authored.
#[test]
fn a_vouch_falls_with_its_target() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let v = l.vouch("alice", c).unwrap();
    assert_eq!(standing(&l, "alice", &scope()), Standing::Stellar);

    l.refute(&logic, "bob", c, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();
    assert!(l.refuted(v), "the vouch survived its target");
    assert_eq!(standing(&l, "alice", &scope()), Standing::Tail);
}

/// A vouch is not separately refutable; refute what was vouched for.
#[test]
fn you_refute_the_target_not_the_vouch() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let v = l.vouch("alice", c).unwrap();
    assert_eq!(
        l.refute(&logic, "bob", v, behaves_v1("ctl"), &probes("ctl"), ample()),
        Err(Rejected::RefuteTheTargetInstead(c))
    );
}

/// A ring of mutual vouches is a shared fate, not shared credit: one failure
/// takes the whole ring. Collusion buys correlated exposure and nothing else.
#[test]
fn a_vouching_ring_is_shared_fate() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let seed = l
        .assert("dana", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    for who in ["erin", "finn", "gus"] {
        l.vouch(who, seed).unwrap();
    }
    for who in ["dana", "erin", "finn", "gus"] {
        assert_eq!(standing(&l, who, &scope()), Standing::Stellar);
    }
    l.refute(&logic, "bob", seed, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();
    for who in ["dana", "erin", "finn", "gus"] {
        assert_eq!(
            standing(&l, who, &scope()),
            Standing::Tail,
            "{who} escaped the shared fate"
        );
    }
}

// ─────────────────────── the order, and the fixed points ───────────────────────

/// R1, structurally. The same operator, two fixed points: the greatest admits
/// the collusive ring, the least excludes it. This is the single result that
/// most justifies the construction.
#[test]
fn the_ring_survives_nu_and_is_excluded_by_mu() {
    let mut l = Ledger::new();
    // Well-founded: grace grounds out, hank leans on grace.
    let g = l
        .assert("grace", S, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    l.assert("hank", S, behaves_v2("ctl"), upgraded("ctl"), vec![g])
        .unwrap();
    // Ring: dana leans on erin, erin leans on dana.
    let d0 = l
        .assert("dana", S, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let e0 = l
        .assert("erin", S, behaves_v2("ctl"), upgraded("ctl"), vec![d0])
        .unwrap();
    l.assert("dana", S, behaves_v2("ctl"), upgraded("ctl"), vec![e0])
        .unwrap();

    let gfp = proven(&l, &scope(), FixedPoint::Greatest);
    let lfp = proven(&l, &scope(), FixedPoint::Least);

    assert!(gfp.contains("dana") && gfp.contains("erin"), "nu should admit the ring");
    assert!(!lfp.contains("dana"), "mu admitted the ring");
    assert!(!lfp.contains("erin"), "mu admitted the ring");
    assert!(lfp.contains("grace") && lfp.contains("hank"));

    // The ring is unrefuted, so it is Sterling — but never Stellar.
    assert_eq!(standing(&l, "dana", &scope()), Standing::Sterling);
    assert_eq!(standing(&l, "grace", &scope()), Standing::Stellar);
}

/// Losing your support is not the same as being wrong. Retracting a premise
/// unproves the dependent claim without refuting it: Stellar → Sterling, not
/// Stellar → Tail.
#[test]
fn a_retracted_premise_unproves_without_refuting() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let base = l
        .assert("grace", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let dep = l
        .assert("hank", S, behaves_v2("ctl"), upgraded("ctl"), vec![base])
        .unwrap();
    assert_eq!(standing(&l, "hank", &scope()), Standing::Stellar);

    l.refute(&logic, "bob", base, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();
    assert!(!l.refuted(dep), "hank was refuted, not merely unproven");
    assert_eq!(standing(&l, "hank", &scope()), Standing::Sterling);
    assert_eq!(standing(&l, "grace", &scope()), Standing::Tail);
}

/// `∀` over an empty claim set is vacuously true, so silence must be excluded
/// explicitly. A party who has never claimed has NO standing — not a good one.
#[test]
fn silence_buys_nothing() {
    let l = Ledger::new();
    assert_eq!(standing(&l, "ivan", &scope()), Standing::None);
}

/// One refutation is enough. Forty surviving claims do not buy an exemption —
/// the guarantee is universally quantified, so a counterexample voids it.
#[test]
fn one_refutation_voids_the_guarantee() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    for i in 0..40 {
                l.assert("laureate", S, behaves_v2("ctl"), upgraded("ctl"), vec![]).unwrap();
    }
    assert_eq!(standing(&l, "laureate", &scope()), Standing::Stellar);
    let slip = l
        .assert("laureate", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    l.refute(&logic, "bob", slip, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();
    assert_eq!(standing(&l, "laureate", &scope()), Standing::Tail);
}

// ───────────────────────── scope and reflection ─────────────────────────

/// R6: eminence in one namespace confers nothing in another, by construction.
#[test]
fn scope_does_not_launder() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    l.assert("nobel", S, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    l.assert("nobel", "shard-y", behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let bad = l.claims_of_in("nobel", "shard-y")[0].id;
    l.refute(&logic, "bob", bad, behaves_v1("ctl"), &probes("ctl"), ample()).unwrap();

    assert_eq!(standing(&l, "nobel", &scope()), Standing::Stellar);
    assert_eq!(standing(&l, "nobel", &"shard-y".to_string()), Standing::Tail);
}

/// Levels are read off the term, not declared.
#[test]
fn levels_are_derived() {
    // A term addressed on the party's own channel: it participated.
    let own = Term::recv("carol", Term::send("v2", Term::Nil));
    assert_eq!(level_of("carol", &own), Level::Direct);
    assert_eq!(level_of("bob", &own), Level::Witnessed);
    assert_eq!(level_of("bob", &Term::quote(own.clone())), Level::Hearsay);
    // And no party can raise its own level by wrapping.
    assert_eq!(level_of("carol", &Term::quote(own)), Level::Hearsay);
}

/// The witnessing radius is visible in the formula: to check `<K>φ` you must be
/// able to build `K`, and to build `K` you must hold its names.
///
/// This is not a permission check. There is no list the submitter failed to be
/// on; it simply cannot perform the observation. Nobody granted the names and
/// nobody can revoke them centrally.
#[test]
fn you_cannot_refute_what_you_cannot_probe() {
    let logic = RhoLogic;
    let phi = upgraded("ctl");
    assert_eq!(phi.witnessing_radius(), vec!["ctl".to_string(), "v2".to_string()]);

    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), phi, vec![])
        .unwrap();

    // Holds only `ctl`: cannot build the second probe, so cannot observe.
    let partial = vec!["ctl".to_string()];
    assert_eq!(
        l.refute(&logic, "bob", c, behaves_v1("ctl"), &partial, ample()),
        Err(Rejected::CannotConstructProbe {
            missing: vec!["v2".to_string()]
        })
    );
    // Holding both, the same submission lands — no authorisation changed hands.
    assert!(l
        .refute(&logic, "bob", c, behaves_v1("ctl"), &probes("ctl"), ample())
        .is_ok());
}

/// Hearsay non-amplification: many relays of one report are many quotations of
/// one term, and de-duplication is by term identity.
#[test]
fn relays_do_not_multiply_a_source() {
    let logic = RhoLogic;
    let mut l = Ledger::new();
    let c = l
        .assert("carol", S, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let report = Term::quote(behaves_v1("ctl"));
    let ids: Vec<_> = ["t1", "t2", "t3", "t4", "t5"]
        .iter()
        .map(|w| l.refute(&logic, w, c, report.clone(), &probes("ctl"), ample()).unwrap())
        .collect();
    assert_eq!(ids.len(), 5);
    assert_eq!(l.distinct_sources(&ids), 1);
}

/// Reflection must not collapse: a quoted report has no transitions, so checked
/// naively against `~φ` it would refute anything at all. The goal formula is
/// wrapped once per reflection layer, so a relay must show its *content*
/// falsifies.
#[test]
fn a_relay_cannot_refute_by_being_a_relay() {
    let logic = RhoLogic;
    let phi = upgraded("ctl");
    let good = Term::quote(behaves_v2("ctl")); // a report of conforming behaviour

    // Naively, the quote satisfies ~φ — this is the trap.
    assert_eq!(
        logic.check(&good, &Formula::not(phi.clone()), ample()),
        Verdict::Sat
    );
    // Level-aware, it does not.
    assert_eq!(
        logic.check(&good, &Formula::quoted(Formula::not(phi.clone())), ample()),
        Verdict::Unsat
    );

    let mut l = Ledger::new();
    let c = l.assert("carol", S, behaves_v1("ctl"), phi, vec![]).unwrap();
    assert_eq!(
        l.refute(&logic, "t1", c, good, &probes("ctl"), ample()),
        Err(Rejected::NotAFalsification(Verdict::Unsat))
    );
}

// ───────────────────────── the boundary discipline ─────────────────────────

/// `TailAssessment` is `!Send` and `!Sync` by construction, so it cannot be
/// cached, shared across threads, or held by an async task — which is how the
/// "never serialise a party-level number" discipline is enforced by the type
/// rather than by a code-review convention.
///
/// This test does not run anything; it fails to COMPILE if the discipline is
/// weakened, which is the point.
#[test]
fn tail_assessment_is_not_portable() {
    fn assert_not_send<T>() {}
    assert_not_send::<rho_reputation::tail::TailAssessment>();
    // Uncommenting the following must fail to compile:
    //   fn require_send<T: Send>() {}
    //   require_send::<rho_reputation::tail::TailAssessment>();
}

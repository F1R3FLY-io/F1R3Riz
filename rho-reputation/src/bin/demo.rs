//! End-to-end scenario.
//!
//! Runs the package's recurring cast — Alice, Bob, Carol, David — plus a
//! collusive ring, and shows each structural result actually happening.

use rho_reputation::check::OslfLogic;
use rho_reputation::classes::{proven, refuted_claims, FixedPoint};
use rho_reputation::formula::Formula;
use rho_reputation::ledger::{level_of, Ledger, Rejected};
use rho_reputation::tail::{assess, envelope, vouch_weight};
use rho_reputation::term::{Context, Term};
use rho_reputation::{standing, Budget, RhoLogic, Standing, Verdict};

const SHARD: &str = "shard-x";
const OTHER: &str = "shard-y";

fn hr(title: &str) {
    println!(
        "\n== {title} {}",
        "=".repeat(60usize.saturating_sub(title.len()))
    );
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

fn main() {
    let logic = RhoLogic;
    let ample = || Budget::new(50_000);
    let shard = SHARD.to_string();
    let other = OTHER.to_string();
    let mut l = Ledger::new();

    hr("1. Carol claims. Bob refutes with material that actually falsifies");

    let phi = upgraded("ctl");
    let c_carol = l
        .assert("carol", SHARD, behaves_v1("ctl"), phi.clone(), vec![])
        .unwrap();
    println!("  carol asserts #{c_carol}: {phi}");
    println!("  standing(carol) = {:?}", standing(&l, "carol", &shard));

    let bad_try = l.refute(&logic, "bob", c_carol, behaves_v2("ctl"), &probes("ctl"), ample());
    println!("\n  bob offers material that does NOT falsify -> {bad_try:?}");
    assert!(matches!(
        bad_try,
        Err(Rejected::NotAFalsification(Verdict::Unsat))
    ));
    println!(
        "  ledger length still {} - nothing recorded, not even 'disputed'",
        l.all().len()
    );

    let r_bob = l
        .refute(&logic, "bob", c_carol, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();
    println!("\n  bob refutes   #{r_bob} with a v1 trace -> admitted");
    println!("  standing(carol) = {:?}", standing(&l, "carol", &shard));

    hr("2. A vouch falls with its target - vouching is claiming");

    let mut l2 = Ledger::new();
    let c2 = l2
        .assert("carol", SHARD, behaves_v1("ctl"), phi.clone(), vec![])
        .unwrap();
    let v_alice = l2.vouch("alice", c2).unwrap();
    println!("  alice vouches #{v_alice} for carol's #{c2}");
    println!(
        "  before: alice = {:?}, carol = {:?}",
        standing(&l2, "alice", &shard),
        standing(&l2, "carol", &shard)
    );
    l2.refute(&logic, "bob", c2, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();
    println!(
        "  after:  alice = {:?}, carol = {:?}",
        standing(&l2, "alice", &shard),
        standing(&l2, "carol", &shard)
    );
    println!("  alice staked herself and fell. Nothing was transferred.");

    hr("3. Refuting a refutation revives the claim and tarnishes the refuter");

    let r_david = l
        .refute(&logic, "david", r_bob, behaves_v2("ctl"), &probes("ctl"), ample())
        .unwrap();
    println!("  david refutes bob's #{r_bob} with #{r_david}");
    println!("  bob's refutation refuted = {}", l.refuted(r_bob));
    println!("  carol's claim refuted    = {} (revived)", l.refuted(c_carol));
    println!(
        "  standing: carol = {:?}, bob = {:?}, david = {:?}",
        standing(&l, "carol", &shard),
        standing(&l, "bob", &shard),
        standing(&l, "david", &shard)
    );
    println!("  R8 dissolves by symmetry: the bad refuter is tarnished, not the accused.");

    hr("4. The collusive ring: admitted by nu, rejected by mu");

    let mut r = Ledger::new();
    let g = r
        .assert("grace", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    r.assert("hank", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![g])
        .unwrap();
    let d0 = r
        .assert("dana", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let e0 = r
        .assert("erin", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![d0])
        .unwrap();
    r.assert("dana", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![e0])
        .unwrap();

    let lfp = proven(&r, &shard, FixedPoint::Least);
    let gfp = proven(&r, &shard, FixedPoint::Greatest);
    println!("  Proven, greatest fixed point (nu): {gfp:?}");
    println!("  Proven, least fixed point   (mu): {lfp:?}");
    println!("  the ring survives nu and is excluded by mu - R1, structurally");
    for p in ["grace", "hank", "dana", "erin"] {
        println!("    standing({p:>5}) = {:?}", standing(&r, p, &shard));
    }

    hr("4b. Losing your support is not the same as being wrong");

    let mut d = Ledger::new();
    let base = d
        .assert("grace", SHARD, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    d.assert("hank", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![base])
        .unwrap();
    println!(
        "  before: grace = {:?}, hank = {:?}",
        standing(&d, "grace", &shard),
        standing(&d, "hank", &shard)
    );
    d.refute(&logic, "bob", base, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();
    println!(
        "  grace's premise refuted -> grace = {:?}, hank = {:?}",
        standing(&d, "grace", &shard),
        standing(&d, "hank", &shard)
    );
    println!("  hank falls Stellar -> Sterling: unproven, not refuted. Gamma is a");
    println!("  channel, so the supply stopped; nobody showed hank was wrong.");

    hr("5. Silence is worth nothing, not something");

    println!(
        "  standing(ivan, never claimed) = {:?}",
        standing(&r, "ivan", &shard)
    );
    println!("  forall over an empty claim set is vacuously true - hence the");
    println!("  non-emptiness requirement in `sterling`. Silence buys nothing.");

    hr("6. Hearsay: derived, not declared - and it cannot multiply");

    let report = behaves_v1("ctl");
    let relayed = Term::quote(report.clone());
    println!(
        "  level_of(bob,   direct material) = {:?}",
        level_of("bob", &report)
    );
    println!(
        "  level_of(bob,   quoted report)   = {:?}",
        level_of("bob", &relayed)
    );
    println!(
        "  level_of(carol, her own term)    = {:?}",
        level_of("carol", &report)
    );

    let mut h = Ledger::new();
    let c3 = h
        .assert("carol", SHARD, behaves_v1("ctl"), phi.clone(), vec![])
        .unwrap();
    let mut relays = vec![];
    for who in ["t1", "t2", "t3"] {
        relays.push(h.refute(&logic, who, c3, relayed.clone(), &probes("ctl"), ample()).unwrap());
    }
    println!("\n  three trusters relay the same report -> {} claims", relays.len());
    println!(
        "  distinct sources after unquoting  -> {}",
        h.distinct_sources(&relays)
    );
    println!("  hearsay non-amplification is arithmetic on terms, not bookkeeping.");

    // A relayed report of behaviour that DOES satisfy phi. Checked naively
    // against ~phi it comes back Sat - because a quoted term has no
    // transitions, so every behavioural formula fails on it and every negation
    // succeeds. Reflection would let hearsay refute anything at all.
    let good_relay = Term::quote(behaves_v2("ctl"));
    let naive = logic.check(&good_relay, &Formula::not(phi.clone()), ample());
    let correct = logic.check(
        &good_relay,
        &Formula::quoted(Formula::not(phi.clone())),
        ample(),
    );
    println!("\n  a relayed report of behaviour that DOES satisfy phi:");
    println!("    check(@ok, ~phi)    = {naive}     <- would 'refute' anything");
    println!("    check(@ok, @(~phi)) = {correct}   <- the level-aware goal, correctly");
    let rejected = h
        .refute(&logic, "t4", c3, good_relay, &probes("ctl"), ample())
        .err()
        .unwrap();
    println!("    submitting it as a refutation -> {rejected:?}");

    hr("6b. The witnessing radius is visible in the formula");

    println!("  phi = {phi}");
    println!("  witnessing radius = {:?}", phi.witnessing_radius());
    let mut w = Ledger::new();
    let c5 = w
        .assert("carol", SHARD, behaves_v1("ctl"), phi.clone(), vec![])
        .unwrap();
    let partial = vec!["ctl".to_string()];
    println!(
        "\n  a party holding only [ctl] tries to refute -> {:?}",
        w.refute(&logic, "bob", c5, behaves_v1("ctl"), &partial, ample())
    );
    println!(
        "  the same party holding [ctl, v2]           -> {:?}",
        w.refute(&logic, "bob", c5, behaves_v1("ctl"), &probes("ctl"), ample())
            .map(|id| format!("admitted as #{id}"))
    );
    println!("  no authorisation changed hands. To check <K>phi you must BUILD K,");
    println!("  and to build K you must hold its names. That is the capability-");
    println!("  alignment proposition, in the logic rather than beside it.");

    hr("7. Budget exhaustion is Refused, and Refused is not an accusation");

    let mut b = Ledger::new();
    let c4 = b
        .assert("carol", SHARD, behaves_v1("ctl"), phi.clone(), vec![])
        .unwrap();
    let tight = b.refute(&logic, "bob", c4, behaves_v1("ctl"), &probes("ctl"), Budget::new(2));
    println!("  refute with budget 2 -> {tight:?}");
    assert!(matches!(tight, Err(Rejected::Refused)));
    println!(
        "  standing(carol) = {:?}  (unchanged)",
        standing(&b, "carol", &shard)
    );
    println!("  'we could not check in time' cannot become 'you are guilty'.");

    hr("8. Scope: eminence in one namespace confers nothing in another");

    let mut s = Ledger::new();
    s.assert("nobel", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    s.assert("nobel", OTHER, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    let bad = s.claims_of_in("nobel", OTHER)[0].id;
    s.refute(&logic, "bob", bad, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();
    println!("  standing(nobel, {SHARD}) = {:?}", standing(&s, "nobel", &shard));
    println!("  standing(nobel, {OTHER}) = {:?}", standing(&s, "nobel", &other));
    println!("  R6 (scope laundering) by construction, not by prohibition.");

    hr("9. The tail: the eminent and the newcomer, both out of Sterling");

    let mut t = Ledger::new();
    for _i in 0..40 {
                t.assert("laureate", SHARD, behaves_v2("ctl"), upgraded("ctl"), vec![])
            .unwrap();
    }
    let slip = t
        .assert("laureate", SHARD, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    t.refute(&logic, "bob", slip, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();

    let n0 = t
        .assert("newcomer", SHARD, behaves_v1("ctl"), upgraded("ctl"), vec![])
        .unwrap();
    t.refute(&logic, "bob", n0, behaves_v1("ctl"), &probes("ctl"), ample())
        .unwrap();

    for p in ["laureate", "newcomer"] {
        let a = assess(&t, p, &shard);
        println!(
            "  {p:>9}: class {:?}, exposure {}, refuted {}, survival {:.3}, strength {:?}",
            standing(&t, p, &shard),
            a.exposure,
            a.refuted,
            a.survival(),
            a.refutation_strength
        );
    }
    println!("  both are out of Sterling - the guarantee is void for both.");
    println!("  they are nowhere near each other in the tail, which is where grading lives.");

    hr("10. Vouch weight, and what crosses the boundary");

    let w = vouch_weight(&t, "laureate", &shard);
    println!(
        "  vouch_weight(laureate): exposure {}, survival {:.3}",
        w.exposure,
        w.survival()
    );
    println!("  computed per query. TailAssessment is !Send + !Sync by construction,");
    println!("  so it cannot be cached, shared, or shipped. The discipline is the type.");

    let env = envelope(&t, "laureate", &shard, phi.modal_depth());
    println!("\n  Envelope crossing the consumer boundary:");
    println!("    party       {}", env.party);
    println!("    scope       {}", env.scope);
    println!("    class       {:?}", env.class);
    println!("    claims      {} ids", env.claims.len());
    println!("    refuted     {:?}", env.refuted);
    println!("    modal_depth {}", env.modal_depth);
    println!("  note what is absent: no party-level number. The consumer gets a decided");
    println!("  class plus ids it may inspect, and grades the tail itself under its policy.");

    hr("summary");
    println!(
        "  laureate refuted claims: {:?}",
        refuted_claims(&t, "laureate", &shard)
    );
    assert_eq!(standing(&r, "ivan", &shard), Standing::None);
    println!("  All structural results demonstrated. No ACL was consulted at any point.");
}

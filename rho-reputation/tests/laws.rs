//! The `OslfLogic` conformance laws, run over a sample corpus.
//!
//! Same shape as the `oslf_laws_hold_over_the_shim_algebra` test in
//! f1r3node's `cost_accounting/oslf.rs`: the laws are functions, so the same
//! suite runs against any implementation of the port.

use rho_reputation::formula::Formula;
use rho_reputation::laws::*;
use rho_reputation::term::{Context, Term};
use rho_reputation::RhoLogic;

fn corpus() -> Vec<(Term, Formula)> {
    // Contexts, not names: `<K>φ` labels a transition by the environment that
    // enables it.
    let ping = Context::beside(Term::send("ctl", Term::Nil));
    let hear_v2 = Context::beside(Term::recv("v2", Term::Nil));
    let idle = Context::empty();

    let v2 = Term::recv("ctl", Term::send("v2", Term::Nil));
    let v1 = Term::recv("ctl", Term::send("v1", Term::Nil));
    let phi = Formula::diamond(ping.clone(), Formula::diamond(hear_v2.clone(), Formula::True));

    vec![
        (Term::Nil, Formula::True),
        (Term::Nil, Formula::False),
        (Term::Nil, Formula::diamond(idle.clone(), Formula::True)),
        (v2.clone(), phi.clone()),
        (v1.clone(), phi.clone()),
        (v1.clone(), Formula::not(phi.clone())),
        (Term::quote(v2.clone()), Formula::quoted(phi.clone())),
        (Term::quote(v1.clone()), Formula::quoted(phi.clone())),
        (
            v2.clone(),
            Formula::sep(Formula::True, Formula::box_(idle.clone(), Formula::True)),
        ),
        (
            v2.clone(),
            Formula::and(phi.clone(), Formula::not(Formula::False)),
        ),
        (
            v1.clone(),
            Formula::or(phi.clone(), Formula::diamond(ping.clone(), Formula::True)),
        ),
        (v2, Formula::implies(phi.clone(), Formula::True)),
        (v1, Formula::box_(ping, Formula::diamond(idle, Formula::True))),
    ]
}

#[test]
fn law_sound_holds() {
    let l = RhoLogic;
    for (t, f) in corpus() {
        assert!(law_sound(&l, &t, &f), "law_sound: {t} |= {f}");
    }
}

#[test]
fn law_no_false_refutation_holds() {
    let l = RhoLogic;
    for (t, f) in corpus() {
        assert!(
            law_no_false_refutation(&l, &t, &f),
            "law_no_false_refutation: {t} |= {f}"
        );
    }
}

#[test]
fn law_budget_monotone_holds() {
    let l = RhoLogic;
    for (t, f) in corpus() {
        for lo in [0u64, 1, 2, 3, 5, 8, 13] {
            assert!(
                law_budget_monotone(&l, &t, &f, lo, 100_000),
                "law_budget_monotone at {lo}: {t} |= {f}"
            );
        }
    }
}

#[test]
fn law_decidable_holds() {
    let l = RhoLogic;
    for (t, f) in corpus() {
        assert!(law_decidable(&l, &t, &f, 1_000), "law_decidable: {t} |= {f}");
    }
}

/// The implementation must EXHIBIT refusal, not avoid it. An implementation
/// that never refuses has collapsed three values into two and thereby made
/// "we could not check" indistinguishable from "it is false".
#[test]
fn refusal_is_exhibited_not_avoided() {
    let l = RhoLogic;
    let exhibits = corpus()
        .into_iter()
        .filter(|(t, f)| law_refusal_is_not_falsity(&l, t, f))
        .count();
    assert!(
        exhibits > 0,
        "no corpus entry ever refuses — the third verdict is dead code"
    );
}

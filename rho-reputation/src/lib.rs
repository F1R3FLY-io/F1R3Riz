//! Reputation as spatial-behavioural claims — prototype.
//!
//! Implements the Rust half of `Reputation-Development-Plan-v2.md`. What lives
//! in rholang (the coordination layer: submitting claims, gating comms with
//! `where`, wiring vouches to fall with their targets) is in `rholang/`; what
//! does not live in rholang is here.
//!
//! The three invariants, and where each is enforced:
//!
//! * **I — no ACL anywhere.** Grep this crate: there is no map from a party to
//!   a set of permitted actions. Admission is possession (holding a name),
//!   satisfaction ([`check`]), or funding (`oslf.rs` in f1r3node, not
//!   duplicated here).
//! * **II — a type is a formula.** [`formula::Formula`], never a string.
//! * **III — the canonical unit is the claim.** [`ledger::Ledger`] is a claim
//!   ledger; evidence appears only as refutation material.

pub mod check;
pub mod classes;
pub mod formula;
pub mod laws;
pub mod ledger;
pub mod tail;
pub mod term;

pub use check::{Budget, OslfLogic, RhoLogic};
pub use classes::{proven, standing, sterling, stellar, FixedPoint, Standing};
pub use formula::{Formula, Verdict};
pub use ledger::{Claim, ClaimId, ClaimKind, Ledger, Level, PartyId, Rejected};
pub use term::{Context, Term};

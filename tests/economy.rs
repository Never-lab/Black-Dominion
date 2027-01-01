//! 52-week scenarios for the `economy` zone (docs/03-test.md §2) on the real balance
//! values of `assets/data/m2/scenario.ron`. Fixed seeds, no clock, no network.

use black_dominion::economy::{
    settle_week, BusinessDef, BusinessKind, Funds, HeatRules, Rng, MAX_HEAT,
};
use serde::Deserialize;

const SCENARIO: &str = include_str!("../assets/data/m2/scenario.ron");
const WEEKS: u32 = 52;

#[derive(Deserialize)]
struct Balance {
    heat: HeatRules,
    businesses: Vec<BusinessDef>,
}

fn balance() -> Balance {
    ron::from_str(SCENARIO).expect("scenario.ron must parse")
}

fn def(kind: BusinessKind) -> BusinessDef {
    balance()
        .businesses
        .into_iter()
        .find(|b| b.kind == kind)
        .expect("business listed in scenario.ron")
}

/// Same business with no police raids, so the outcome can be worked out by hand.
fn unraided(kind: BusinessKind) -> BusinessDef {
    BusinessDef {
        raid_chance: 0,
        ..def(kind)
    }
}

/// The real heat rules with the random police actions switched off.
fn quiet_police() -> HeatRules {
    HeatRules {
        seizure_chance: 0,
        district_loss_chance: 0,
        ..balance().heat
    }
}

#[test]
fn economy_racket_with_laundry_over_52_weeks() {
    let racket = unraided(BusinessKind::Racket);
    let laundry = unraided(BusinessKind::Laundry);
    let open = [(&racket, 100), (&laundry, 100)];
    let mut rng = Rng::new(1);
    let (mut funds, mut heat) = (Funds::default(), 0);
    let (mut washed, mut commission) = (0, 0);
    for _ in 0..WEEKS {
        let r = settle_week(&open, funds, heat, &quiet_police(), &mut rng);
        (funds, heat) = (r.funds, r.heat);
        washed += r.washed;
        commission += r.commission;
    }
    // Each week: 50 dirty in, all washed, 12 commission, 38 clean minus 5 + 8 upkeep.
    assert_eq!(
        funds,
        Funds {
            clean: 25 * WEEKS,
            dirty: 0
        }
    );
    assert_eq!((washed, commission), (50 * WEEKS, 12 * WEEKS));
    // Heat +4 a week, cooled by 5.
    assert_eq!(heat, 0);
}

#[test]
fn economy_unlaundered_rackets_pile_up_heat_and_dirty_money() {
    let casino = unraided(BusinessKind::Casino);
    let drugs = unraided(BusinessKind::Drugs);
    let open = [(&casino, 100), (&drugs, 100)];
    let mut rng = Rng::new(1);
    let (mut funds, mut heat) = (
        Funds {
            clean: 2000,
            dirty: 0,
        },
        0,
    );
    let mut heats = Vec::new();
    for _ in 0..WEEKS {
        let r = settle_week(&open, funds, heat, &quiet_police(), &mut rng);
        (funds, heat) = (r.funds, r.heat);
        heats.push(heat);
    }
    assert_eq!(heats[..5], [23, 46, 69, 92, MAX_HEAT]);
    assert!(heats[4..].iter().all(|&h| h == MAX_HEAT));
    // Rent 95 + 140 a week, upkeep 15 + 20.
    assert_eq!(
        funds,
        Funds {
            clean: 2000 - 35 * WEEKS,
            dirty: 235 * WEEKS
        }
    );
}

#[test]
fn economy_seeded_52_weeks_with_police_is_reproducible() {
    let rules = balance().heat;
    let run = |seed: u64| {
        let mut open: Vec<BusinessDef> = [
            BusinessKind::Racket,
            BusinessKind::Casino,
            BusinessKind::Drugs,
            BusinessKind::Laundry,
        ]
        .into_iter()
        .map(def)
        .collect();
        let mut rng = Rng::new(seed);
        let mut funds = Funds {
            clean: 300,
            dirty: 0,
        };
        let (mut heat, mut seized, mut at_risk) = (0, 0, 0);
        for _ in 0..WEEKS {
            let sites: Vec<(&BusinessDef, u32)> = open.iter().map(|b| (b, 100)).collect();
            let r = settle_week(&sites, funds, heat, &rules, &mut rng);
            (funds, heat) = (r.funds, r.heat);
            assert!(heat <= MAX_HEAT);
            at_risk += u32::from(r.district_at_risk);
            if let Some(k) = r.seized {
                open.remove(k);
                seized += 1;
            }
        }
        (funds, heat, seized, at_risk, open.len())
    };
    let first = run(52);
    assert_eq!(first, run(52));
    assert_eq!(
        first.2 + first.4 as u32,
        4,
        "every lost business is counted"
    );
    // With three illegal businesses the police eventually act.
    assert!((0..20).any(|s| run(s).2 > 0), "no seizure over 20 seeds");
    assert!(
        (0..20).any(|s| run(s).3 > 0),
        "no district risk over 20 seeds"
    );
}

#[test]
fn economy_every_earning_business_pays_for_itself_once_laundered() {
    let commission = def(BusinessKind::Laundry).commission;
    for kind in [
        BusinessKind::Racket,
        BusinessKind::Casino,
        BusinessKind::Drugs,
    ] {
        let b = def(kind);
        let clean = b.rent - b.rent * commission / 100;
        assert!(clean > b.upkeep, "{} loses money every week", b.name);
    }
}

//! M4 acceptance tests: 100 weeks with 4 gangs on the real map (docs/02-piano-sviluppo.md §3 M4).
//! Data: assets/data/m2/factions.ron, assets/data/m2/factions_sim.ron, assets/data/districts.ron.
//! Fixed seed, no clock, no network.

use black_dominion::factions::parse_rules;
use black_dominion::factions::sim::{parse_scenario, Cause, Event, Owner, World};
use black_dominion::world::parse_districts;

const RULES: &str = include_str!("../assets/data/m2/factions.ron");
const SIM: &str = include_str!("../assets/data/m2/factions_sim.ron");
const DISTRICTS: &str = include_str!("../assets/data/districts.ron");

/// Runs the shipped scenario for its own number of weeks, optionally with another seed.
fn run(seed: Option<u64>) -> World {
    let rules = parse_rules(RULES).expect("factions.ron must parse");
    let mut scenario = parse_scenario(SIM).expect("factions_sim.ron must parse");
    if let Some(s) = seed {
        scenario.seed = s;
    }
    let districts = parse_districts(DISTRICTS).expect("districts.ron must parse");
    let mut world = World::from_scenario(&scenario, &districts).expect("scenario must build");
    world.run(scenario.weeks, &rules);
    world
}

#[test]
fn scenario_runs_one_hundred_weeks_with_four_gangs() {
    let scenario = parse_scenario(SIM).unwrap();
    assert_eq!(scenario.weeks, 100);
    assert_eq!(scenario.gangs.len(), 4);
    let world = run(None);
    assert_eq!(world.week, 100);
}

#[test]
fn every_gang_changes_control_at_least_once() {
    let world = run(None);
    let changes = world.control_changes();
    for (g, gang) in world.gangs.iter().enumerate() {
        assert!(
            changes[g] >= 1,
            "{} never gained or lost a district in 100 weeks",
            gang.name
        );
    }
}

#[test]
fn no_gang_disappears_without_a_cause() {
    let world = run(None);
    for g in 0..world.gangs.len() {
        let dissolved: Vec<_> = world
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Dissolved { gang, cause, .. } if *gang == g => Some(*cause),
                _ => None,
            })
            .collect();
        if world.active[g] {
            assert!(
                dissolved.is_empty(),
                "active gang {g} has a dissolution event"
            );
        } else {
            assert_eq!(
                dissolved,
                vec![Cause::NoTerritory],
                "gang {g} left without a cause"
            );
            assert_eq!(
                world.held(g),
                0,
                "gang {g} is gone but still holds districts"
            );
        }
    }
}

#[test]
fn same_seed_gives_the_same_hundred_weeks() {
    let a = run(None);
    let b = run(None);
    assert_eq!(a.events, b.events);
    assert_eq!(a.turf, b.turf);
    assert_eq!(a, b);
}

#[test]
fn a_different_seed_gives_a_different_history() {
    let a = run(Some(2027));
    let b = run(Some(1));
    assert_ne!(a.events, b.events, "the seed must matter");
}

#[test]
fn ownership_stays_inside_the_map() {
    let world = run(None);
    assert_eq!(world.turf.len(), 20);
    for t in &world.turf {
        if let Owner::Gang(g) = t.owner {
            assert!(g < world.gangs.len());
            assert!(t.defense >= 1, "a held district keeps a garrison");
        }
    }
}

//! Save zone: round trip, version 1 fixture and error cases.

use std::path::{Path, PathBuf};

use black_dominion::campaign::{Campaign, DATA_DIR};
use black_dominion::economy::BusinessKind;
use black_dominion::encounters::{Action, Stage};
use black_dominion::save::{
    capture, decode, decode_campaign, encode, load_from, save_to, SaveError, CURRENT_VERSION,
    DEFAULT_SAVE_PATH,
};
use black_dominion::world::Controller;

const V1: &str = include_str!("fixtures/save_v1.ron");
const V2: &str = include_str!("fixtures/save_v2.ron");

// Indices follow the order in assets/data/m2/city.ron.
const MOLO: usize = 0;
const SOTTOPONTE: usize = 3;
const RIONE: usize = 4;

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(DATA_DIR)
}

/// A file inside `target/`, one per test so tests can run in parallel.
fn temp(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// A campaign with businesses, moved gangs, spent dice and a log. The seed is the scenario's.
fn played() -> Campaign {
    let mut c = Campaign::load(&data_dir()).unwrap();
    c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
    c.open_business(MOLO, BusinessKind::Laundry).unwrap();
    c.recruit().unwrap();
    for _ in 0..3 {
        c.end_week().unwrap();
    }
    c
}

#[test]
fn save_round_trip_of_a_full_state_is_identical() {
    let original = played();
    let path = temp("round_trip/campaign.ron");
    save_to(&original, &path).unwrap();
    let loaded = load_from(&path, &data_dir()).unwrap();

    assert_eq!(capture(&loaded), capture(&original));
    assert_eq!(encode(&loaded).unwrap(), encode(&original).unwrap());
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("version: 2,"));
}

#[test]
fn save_loaded_game_rolls_the_same_weeks() {
    let mut original = played();
    let mut loaded = decode_campaign(&encode(&original).unwrap(), &data_dir()).unwrap();
    for _ in 0..20 {
        assert_eq!(loaded.end_week(), original.end_week());
    }
    assert_eq!(capture(&loaded), capture(&original));
}

#[test]
fn save_keeps_an_encounter_and_its_dialogue_progress() {
    let mut original = played();
    original.challenge_boss(RIONE).unwrap();
    original.choose(0).unwrap();
    let loaded = decode_campaign(&encode(&original).unwrap(), &data_dir()).unwrap();

    assert_eq!(loaded.encounter, original.encounter);
    assert_eq!(loaded.current_node(), original.current_node());
    assert!(loaded.current_node().is_some());
}

#[test]
fn save_replaces_an_older_file_at_the_same_path() {
    let path = temp("overwrite.ron");
    let mut c = played();
    save_to(&c, &path).unwrap();
    c.end_week().unwrap();
    save_to(&c, &path).unwrap();
    assert_eq!(load_from(&path, &data_dir()).unwrap().week, c.week);
}

#[test]
fn save_default_path_is_under_saves() {
    assert!(Path::new(DEFAULT_SAVE_PATH).starts_with("saves"));
}

#[test]
fn save_version_1_fixture_loads_and_migrates() {
    let migrated = decode(V1).unwrap();
    assert_eq!(migrated.version, CURRENT_VERSION);

    let c = decode_campaign(V1, &data_dir()).unwrap();
    assert_eq!((c.week, c.cash, c.dirty), (7, 412, 35));
    assert_eq!((c.respect, c.heat, c.men), (12, 27, 3));
    assert_eq!(c.sites[MOLO].business, Some(BusinessKind::Laundry));
    assert_eq!(c.sites[SOTTOPONTE].state.controller, Controller::Player);
    assert_eq!(c.sites[SOTTOPONTE].state.defense, 6);
    assert_eq!(c.gang("faro").unwrap().relation, -5);
    assert_eq!(c.gang("faro").unwrap().budget, 4);
    assert_eq!(c.current_node().unwrap().id, "affari");
    assert_eq!(capture(&c), migrated);
}

#[test]
fn save_newer_version_is_a_clear_error() {
    // A newer layout may have any fields: the version alone must decide.
    let err = decode("(version: 3, something_new: true)").unwrap_err();
    assert!(matches!(
        err,
        SaveError::NewerVersion {
            found: 3,
            supported: CURRENT_VERSION
        }
    ));
    let msg = err.to_string();
    assert!(msg.contains("più recente") && msg.contains("versione 3"));
}

#[test]
fn save_unknown_version_is_a_clear_error() {
    let err = decode(&V1.replace("version: 1,", "version: 0,")).unwrap_err();
    assert!(matches!(err, SaveError::UnknownVersion(0)));
    assert!(err.to_string().contains("sconosciuta: 0"));
}

#[test]
fn save_corrupt_file_is_a_readable_error() {
    let truncated = &V1[..V1.len() / 2];
    let wrong_type = V1.replace("cash: 412", "cash: \"tanti\"");
    let no_version = V1.replace("version: 1,", "");
    for text in ["", "\0\u{1}garbage", truncated, &wrong_type, &no_version] {
        let path = temp("corrupt.ron");
        std::fs::write(&path, text).unwrap();
        let err = load_from(&path, &data_dir()).unwrap_err();
        assert!(matches!(err, SaveError::Corrupt(_)), "{text:?}: {err:?}");
        assert!(err.to_string().contains("corrotto"));
    }
}

#[test]
fn save_missing_file_is_a_readable_error() {
    let err = load_from(&temp("does_not_exist.ron"), &data_dir()).unwrap_err();
    assert!(matches!(err, SaveError::Io { .. }));
    assert!(err.to_string().contains("does_not_exist.ron"));
}

#[test]
fn save_that_does_not_match_the_game_data_is_rejected() {
    for (from, to) in [
        ("district: \"corte_ferri\"", "district: \"atlantide\""),
        ("Gang(\"faro\")", "Gang(\"corvi\")"),
        ("id: \"faro\"", "id: \"corvi\""),
        (
            "district: \"rione_basso\", node",
            "district: \"atlantide\", node",
        ),
        ("Some(\"affari\")", "Some(\"nessuno\")"),
    ] {
        let text = V1.replacen(from, to, 1);
        assert_ne!(text, V1, "{from}");
        let err = decode_campaign(&text, &data_dir()).unwrap_err();
        assert!(matches!(err, SaveError::Invalid(_)), "{from}: {err:?}");
    }
}

#[test]
fn save_version_1_with_a_beaten_boss_migrates_to_the_list() {
    let text = V1
        .replace("boss_defeated: false", "boss_defeated: true")
        .replace(
            "Some((district: \"rione_basso\", node: Some(\"affari\")))",
            "None",
        );
    assert_eq!(decode(&text).unwrap().defeated_bosses, ["vanni"]);
    let c = decode_campaign(&text, &data_dir()).unwrap();
    assert_eq!(c.guardian(RIONE), None);
}

#[test]
fn save_version_2_fixture_keeps_beaten_bosses_and_the_turn() {
    let c = decode_campaign(V2, &data_dir()).unwrap();
    let e = c.encounter.as_ref().unwrap();
    assert_eq!((e.battle.turn, e.battle.stage), (2, Stage::Acting));
    assert_eq!(c.opponent().unwrap().id, "vanni");
    assert!(c.foes.iter().any(|f| f.boss.id == "ferrante" && f.defeated));
    assert_eq!(capture(&c), decode(V2).unwrap());
}

#[test]
fn save_keeps_the_turn_of_a_running_fight() {
    let mut original = played();
    original.challenge_boss(RIONE).unwrap();
    while original.current_node().is_some() {
        original.choose(0).unwrap();
    }
    // A boss out of reach: the first attempt fails and the fight goes on.
    original.foes[0].boss.strength = 1000;
    original.respect = 30;
    original.act(Action::Intimidate).unwrap();
    let loaded = decode_campaign(&encode(&original).unwrap(), &data_dir()).unwrap();
    let (a, b) = (loaded.encounter.unwrap(), original.encounter.unwrap());
    assert_eq!(
        (a.battle.turn, a.battle.stage),
        (b.battle.turn, b.battle.stage)
    );
}

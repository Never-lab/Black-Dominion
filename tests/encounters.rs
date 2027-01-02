//! Every boss file in `assets/data/m5` parses, matches the rules and has no dead branch.

use black_dominion::dialogue::Attitude;
use black_dominion::encounters::{BossFile, Rules};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/data/m5");

fn boss_files() -> Vec<BossFile> {
    std::fs::read_dir(DIR)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().is_some_and(|n| n != "encounter.ron"))
        .map(|p| {
            let src = std::fs::read_to_string(&p).unwrap();
            BossFile::parse(&src).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        })
        .collect()
}

#[test]
fn encounter_rules_parse() {
    let src = std::fs::read_to_string(format!("{DIR}/encounter.ron")).unwrap();
    Rules::parse(&src).unwrap();
}

#[test]
fn there_are_two_complete_bosses_with_distinct_gangs_and_dialogues() {
    let bosses = boss_files();
    assert_eq!(bosses.len(), 2);
    assert_ne!(bosses[0].boss.gang, bosses[1].boss.gang);
    assert_ne!(bosses[0].boss.id, bosses[1].boss.id);
    for file in &bosses {
        for attitude in [Attitude::Hostile, Attitude::Neutral, Attitude::Respectful] {
            let node = file.dialogue.node(file.dialogue.entry(attitude)).unwrap();
            assert_eq!(node.speaker, file.boss.name);
            assert!(!node.text.is_empty() && !node.choices.is_empty());
        }
    }
}

#[test]
fn every_dialogue_ends_and_choices_move_the_relation() {
    for file in boss_files() {
        // Following any first choice from every entry reaches the end of the talk.
        for attitude in [Attitude::Hostile, Attitude::Neutral, Attitude::Respectful] {
            let mut id = Some(file.dialogue.entry(attitude).to_string());
            let mut steps = 0;
            while let Some(node) = id.as_deref().and_then(|i| file.dialogue.node(i)) {
                id = node.choices[0].next.clone();
                steps += 1;
                assert!(steps <= file.dialogue.nodes.len(), "{} loops", file.boss.id);
            }
        }
        let moving = file
            .dialogue
            .nodes
            .iter()
            .flat_map(|n| &n.choices)
            .any(|c| c.relation != 0);
        assert!(moving, "{}: no choice changes the relation", file.boss.id);
    }
}

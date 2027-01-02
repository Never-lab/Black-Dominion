//! Dialogue zone: a small branching graph with one entry node per boss attitude.
//!
//! Pure data and rules, no Bevy (docs/05-game-design.md §7).

use std::collections::HashSet;

use serde::Deserialize;

/// Boss dialogue state (docs/05-game-design.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attitude {
    Hostile,
    Neutral,
    Respectful,
}

impl Attitude {
    /// Below -10 the boss is hostile, above 10 respectful.
    pub fn from_relation(relation: i32) -> Self {
        match relation {
            r if r < -10 => Attitude::Hostile,
            r if r > 10 => Attitude::Respectful,
            _ => Attitude::Neutral,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Start {
    pub hostile: String,
    pub neutral: String,
    pub respectful: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Choice {
    pub text: String,
    /// `None` ends the conversation.
    pub next: Option<String>,
    pub relation: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Node {
    pub id: String,
    pub speaker: String,
    pub text: String,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Dialogue {
    pub start: Start,
    pub nodes: Vec<Node>,
}

impl Dialogue {
    /// Parses and validates a dialogue file.
    pub fn parse(src: &str) -> Result<Self, String> {
        let d: Dialogue = ron::from_str(src).map_err(|e| format!("dialogue parse error: {e}"))?;
        d.validate()?;
        Ok(d)
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn entry(&self, attitude: Attitude) -> &str {
        match attitude {
            Attitude::Hostile => &self.start.hostile,
            Attitude::Neutral => &self.start.neutral,
            Attitude::Respectful => &self.start.respectful,
        }
    }

    fn starts(&self) -> [&str; 3] {
        [
            &self.start.hostile,
            &self.start.neutral,
            &self.start.respectful,
        ]
    }

    /// Rejects duplicate ids, missing targets, unreachable nodes and nodes that cannot end.
    pub fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        for n in &self.nodes {
            if !ids.insert(n.id.as_str()) {
                return Err(format!("duplicate node id: {}", n.id));
            }
            if n.choices.is_empty() {
                return Err(format!("node without choices: {}", n.id));
            }
        }
        let targets = self
            .nodes
            .iter()
            .flat_map(|n| n.choices.iter().filter_map(|c| c.next.as_deref()));
        for id in self.starts().into_iter().chain(targets) {
            if !ids.contains(id) {
                return Err(format!("missing node: {id}"));
            }
        }

        let mut reached = HashSet::new();
        let mut stack = self.starts().to_vec();
        while let Some(id) = stack.pop() {
            if reached.insert(id) {
                let node = self.node(id).expect("targets checked above");
                stack.extend(node.choices.iter().filter_map(|c| c.next.as_deref()));
            }
        }
        if let Some(n) = self.nodes.iter().find(|n| !reached.contains(n.id.as_str())) {
            return Err(format!("unreachable node: {}", n.id));
        }

        // Grow the set of nodes that can reach an ending until nothing changes.
        let mut ends: HashSet<&str> = HashSet::new();
        loop {
            let before = ends.len();
            for n in &self.nodes {
                if n.choices
                    .iter()
                    .any(|c| c.next.as_deref().is_none_or(|id| ends.contains(id)))
                {
                    ends.insert(&n.id);
                }
            }
            if ends.len() == before {
                break;
            }
        }
        match self.nodes.iter().find(|n| !ends.contains(n.id.as_str())) {
            Some(n) => Err(format!("dead end loop at node: {}", n.id)),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOSSES: [&str; 2] = [
        include_str!("../../assets/data/m5/vanni.ron"),
        include_str!("../../assets/data/m5/ferrante.ron"),
    ];

    #[test]
    fn every_boss_dialogue_parses_with_three_distinct_entries() {
        for src in BOSSES {
            // Parsing a boss file also validates the graph: no dead branches.
            let d = crate::encounters::BossFile::parse(src).unwrap().dialogue;
            let entries: HashSet<_> = d.starts().into_iter().collect();
            assert_eq!(entries.len(), 3);
        }
    }

    #[test]
    fn attitude_thresholds() {
        assert_eq!(Attitude::from_relation(-11), Attitude::Hostile);
        assert_eq!(Attitude::from_relation(-10), Attitude::Neutral);
        assert_eq!(Attitude::from_relation(10), Attitude::Neutral);
        assert_eq!(Attitude::from_relation(11), Attitude::Respectful);
    }

    fn broken(nodes: &str) -> String {
        Dialogue::parse(&format!(
            "(start: (hostile: \"a\", neutral: \"a\", respectful: \"a\"), nodes: [{nodes}])"
        ))
        .unwrap_err()
    }

    #[test]
    fn missing_target_unreachable_node_and_endless_loop_are_rejected() {
        let node = |id: &str, next: &str| {
            format!("(id: \"{id}\", speaker: \"s\", text: \"t\", choices: [(text: \"c\", next: {next}, relation: 0)])")
        };
        assert!(broken(&node("a", "Some(\"z\")")).contains("missing"));
        let two = format!("{},{}", node("a", "None"), node("b", "None"));
        assert!(broken(&two).contains("unreachable"));
        assert!(broken(&node("a", "Some(\"a\")")).contains("dead end"));
    }
}

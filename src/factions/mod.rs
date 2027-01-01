//! Factions zone: rival gangs and how they react to the player moving in.
//!
//! Pure and deterministic rules, no Bevy (docs/05-game-design.md §6).

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Personality {
    Cautious,
    Aggressive,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Gang {
    pub id: String,
    pub name: String,
    pub personality: Personality,
    pub strength: u32,
    /// Relationship with the player, -100..=100.
    #[serde(default)]
    pub relation: i32,
}

impl Gang {
    pub fn change_relation(&mut self, delta: i32) {
        self.relation = (self.relation + delta).clamp(-100, 100);
    }

    /// War needs a force of at least 1.5 times the target (docs/05-game-design.md §6).
    pub fn can_wage_war(&self, target_defense: u32) -> bool {
        u64::from(self.strength) * 2 >= u64::from(target_defense) * 3
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    /// The gang takes the district.
    Attack,
    /// The gang hits the business: cash and heat, no loss of territory.
    Raid,
    /// The gang strengthens its own districts next to the player.
    Fortify,
}

/// Reaction of `gang` to the player operating in a neighbouring district with `defense`.
///
/// Aggressive gangs attack whenever they have the numbers, otherwise they raid.
/// Cautious gangs attack only if they also already distrust the player, otherwise they fortify.
pub fn react(gang: &Gang, defense: u32) -> Reaction {
    let war = gang.can_wage_war(defense);
    match gang.personality {
        Personality::Aggressive if war => Reaction::Attack,
        Personality::Aggressive => Reaction::Raid,
        Personality::Cautious if war && gang.relation < 0 => Reaction::Attack,
        Personality::Cautious => Reaction::Fortify,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gang(personality: Personality, relation: i32) -> Gang {
        Gang {
            id: "g".into(),
            name: "G".into(),
            personality,
            strength: 6,
            relation,
        }
    }

    #[test]
    fn war_needs_one_and_a_half_times_the_defense() {
        let g = gang(Personality::Aggressive, 0);
        assert!(g.can_wage_war(4));
        assert!(!g.can_wage_war(5));
    }

    #[test]
    fn aggressive_attacks_or_raids() {
        let g = gang(Personality::Aggressive, 50);
        assert_eq!(react(&g, 4), Reaction::Attack);
        assert_eq!(react(&g, 5), Reaction::Raid);
    }

    #[test]
    fn cautious_attacks_only_when_it_distrusts_the_player() {
        assert_eq!(react(&gang(Personality::Cautious, 0), 2), Reaction::Fortify);
        assert_eq!(react(&gang(Personality::Cautious, -5), 2), Reaction::Attack);
        assert_eq!(
            react(&gang(Personality::Cautious, -5), 9),
            Reaction::Fortify
        );
    }

    #[test]
    fn relation_is_clamped() {
        let mut g = gang(Personality::Cautious, 90);
        g.change_relation(50);
        assert_eq!(g.relation, 100);
        g.change_relation(-300);
        assert_eq!(g.relation, -100);
    }
}

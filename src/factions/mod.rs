//! Factions zone: rival gangs, their personalities and the weekly game between them.
//!
//! Pure and deterministic rules, no Bevy (docs/05-game-design.md §6).
//! Numbers live in `assets/data/m2/factions.ron` (rules) and `assets/data/m2/factions_sim.ron` (simulation).

pub mod sim;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Personality {
    Cautious,
    Aggressive,
    Diplomatic,
    Opportunist,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Gang {
    pub id: String,
    pub name: String,
    pub personality: Personality,
    pub strength: u32,
    /// Relationship with the player, -100..=100.
    #[serde(default)]
    pub relation: i32,
    /// Money for expansion and wars. Starts at zero unless the scenario says otherwise.
    #[serde(default)]
    pub budget: u32,
}

impl Gang {
    pub fn change_relation(&mut self, delta: i32) {
        self.relation = (self.relation + delta).clamp(-100, 100);
    }

    /// War needs strength of at least `ratio_pct` percent of the target defense.
    /// With 150 (docs/05-game-design.md §6) the gang needs 1.5 times the target.
    pub fn can_wage_war(&self, target_defense: u32, ratio_pct: u32) -> bool {
        u64::from(self.strength) * 100 >= u64::from(target_defense) * u64::from(ratio_pct)
    }
}

/// What one personality does with its budget and its week (`factions.ron`, `profiles`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Profile {
    pub personality: Personality,
    /// Budget the gang keeps back and never spends on expansion or war.
    pub reserve: u32,
    /// Money per week on top of the common income.
    pub income_bonus: u32,
    /// Percent chance per week that the gang acts at all.
    pub act_chance: u32,
}

/// Balance of the faction rules (`assets/data/m2/factions.ron`). Validated by [`parse_rules`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FactionRules {
    /// Strength needed for war, in percent of the target defense (150 = 1.5x).
    pub war_ratio_pct: u32,
    /// Budget spent to declare a war.
    pub war_cost: u32,
    /// Budget spent to take an unclaimed district.
    pub expand_cost: u32,
    /// Budget every gang gets each week.
    pub weekly_income: u32,
    /// Budget per district held, each week.
    pub income_per_district: u32,
    /// Men recruited each week, flat for every gang, so a big gang does not refill faster.
    pub recruits_per_week: u32,
    /// Highest strength recruitment can reach (never cuts a stronger gang down).
    pub strength_cap: u32,
    /// Cautious gangs expand only into districts with at most this defense.
    pub cautious_max_defense: u32,
    /// A diplomatic gang proposes an alliance at this relation or above.
    pub alliance_form_at: i32,
    /// An alliance breaks when the relation falls to this value or below.
    pub alliance_keep_above: i32,
    /// Relation change each week between allies (negative: alliances are temporary).
    pub ally_relation_change: i32,
    /// Relation gain each week between bordering gangs, when one of them is diplomatic.
    pub border_trust: i32,
    /// Relation lost by both sides when a war is won.
    pub war_relation_loss: i32,
    /// One profile per personality.
    pub profiles: Vec<Profile>,
}

impl FactionRules {
    /// The profile of `personality`. Always present: [`parse_rules`] checks every personality.
    pub fn profile(&self, personality: Personality) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.personality == personality)
            .expect("parse_rules guarantees one profile per personality")
    }
}

/// Parses and validates `factions.ron`.
pub fn parse_rules(src: &str) -> Result<FactionRules, String> {
    let rules: FactionRules =
        ron::from_str(src).map_err(|e| format!("factions.ron parse error: {e}"))?;
    let all = [
        Personality::Cautious,
        Personality::Aggressive,
        Personality::Diplomatic,
        Personality::Opportunist,
    ];
    for p in all {
        let n = rules.profiles.iter().filter(|x| x.personality == p).count();
        if n != 1 {
            return Err(format!(
                "factions.ron: {p:?} needs exactly one profile, found {n}"
            ));
        }
    }
    if rules.war_ratio_pct < 100 {
        return Err("factions.ron: war_ratio_pct below 100 lets a weaker gang start wars".into());
    }
    if rules.alliance_keep_above >= rules.alliance_form_at {
        return Err("factions.ron: alliance_keep_above must be below alliance_form_at".into());
    }
    Ok(rules)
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
/// Aggressive and opportunist gangs attack whenever they have the numbers, otherwise they raid.
/// Cautious gangs attack only if they also already distrust the player, otherwise they fortify.
/// Diplomatic gangs never attack: they fortify.
pub fn react(gang: &Gang, defense: u32, rules: &FactionRules) -> Reaction {
    let war = gang.can_wage_war(defense, rules.war_ratio_pct);
    match gang.personality {
        Personality::Aggressive if war => Reaction::Attack,
        Personality::Aggressive => Reaction::Raid,
        Personality::Opportunist if war => Reaction::Attack,
        Personality::Opportunist => Reaction::Raid,
        Personality::Cautious if war && gang.relation < 0 => Reaction::Attack,
        Personality::Cautious => Reaction::Fortify,
        Personality::Diplomatic => Reaction::Fortify,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = include_str!("../../assets/data/m2/factions.ron");

    fn rules() -> FactionRules {
        parse_rules(RULES).expect("factions.ron must parse")
    }

    fn gang(personality: Personality, relation: i32) -> Gang {
        Gang {
            id: "g".into(),
            name: "G".into(),
            personality,
            strength: 6,
            relation,
            budget: 0,
        }
    }

    #[test]
    fn war_needs_one_and_a_half_times_the_defense() {
        let g = gang(Personality::Aggressive, 0);
        assert!(g.can_wage_war(4, 150));
        assert!(!g.can_wage_war(5, 150));
    }

    #[test]
    fn aggressive_attacks_or_raids() {
        let g = gang(Personality::Aggressive, 50);
        assert_eq!(react(&g, 4, &rules()), Reaction::Attack);
        assert_eq!(react(&g, 5, &rules()), Reaction::Raid);
    }

    #[test]
    fn cautious_attacks_only_when_it_distrusts_the_player() {
        let r = rules();
        assert_eq!(
            react(&gang(Personality::Cautious, 0), 2, &r),
            Reaction::Fortify
        );
        assert_eq!(
            react(&gang(Personality::Cautious, -5), 2, &r),
            Reaction::Attack
        );
        assert_eq!(
            react(&gang(Personality::Cautious, -5), 9, &r),
            Reaction::Fortify
        );
    }

    #[test]
    fn opportunist_attacks_when_it_can_otherwise_raids() {
        let r = rules();
        assert_eq!(
            react(&gang(Personality::Opportunist, 0), 4, &r),
            Reaction::Attack
        );
        assert_eq!(
            react(&gang(Personality::Opportunist, 0), 5, &r),
            Reaction::Raid
        );
    }

    #[test]
    fn diplomatic_never_attacks() {
        let r = rules();
        assert_eq!(
            react(&gang(Personality::Diplomatic, -90), 1, &r),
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

    #[test]
    fn shipped_rules_parse_and_have_four_profiles() {
        let r = rules();
        assert_eq!(r.profiles.len(), 4);
        assert_eq!(
            r.profile(Personality::Diplomatic).personality,
            Personality::Diplomatic
        );
    }

    #[test]
    fn missing_personality_profile_is_rejected() {
        let src = RULES_WITHOUT_OPPORTUNIST;
        assert!(parse_rules(src).unwrap_err().contains("Opportunist"));
    }

    #[test]
    fn alliance_thresholds_must_leave_room_to_break() {
        let src = RULES.replace("alliance_keep_above: 15", "alliance_keep_above: 40");
        assert!(parse_rules(&src)
            .unwrap_err()
            .contains("alliance_keep_above"));
    }

    const RULES_WITHOUT_OPPORTUNIST: &str = r#"(
        war_ratio_pct: 150, war_cost: 4, expand_cost: 2, weekly_income: 2,
        income_per_district: 1,
        cautious_max_defense: 3, alliance_form_at: 40,
        alliance_keep_above: 15, ally_relation_change: -1, border_trust: 2,
        war_relation_loss: 25, recruits_per_week: 1, strength_cap: 8,
        profiles: [
            (personality: cautious, reserve: 4, income_bonus: 1, act_chance: 40),
            (personality: aggressive, reserve: 0, income_bonus: 0, act_chance: 70),
            (personality: diplomatic, reserve: 2, income_bonus: 1, act_chance: 50),
        ],
    )"#;
}

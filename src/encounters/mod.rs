//! Encounters zone: the turn-based fight against a boss (docs/05-game-design.md §7).
//!
//! Pure and deterministic given the rolls: no Bevy. The talk comes first (`dialogue`),
//! then one action per turn. Every number comes from RON: `assets/data/m5/encounter.ron`
//! for the rules, one file per boss for the boss and its dialogue.

use serde::Deserialize;

use crate::dialogue::{Attitude, Dialogue};

/// A boss with loyalty below this takes bribes (docs/05-game-design.md §7).
pub const BRIBABLE_BELOW: u32 = 50;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Boss {
    pub id: String,
    pub name: String,
    pub gang: String,
    pub strength: u32,
    pub loyalty: u32,
    pub bribe_cost: u32,
}

impl Boss {
    /// A respectful boss asks for half the money.
    pub fn price(&self, attitude: Attitude) -> u32 {
        match attitude {
            Attitude::Respectful => self.bribe_cost / 2,
            _ => self.bribe_cost,
        }
    }
}

/// One boss file: the boss, and its dialogue (validated on parse).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BossFile {
    pub boss: Boss,
    pub dialogue: Dialogue,
}

impl BossFile {
    pub fn parse(src: &str) -> Result<Self, String> {
        let f: BossFile = ron::from_str(src).map_err(|e| format!("boss parse error: {e}"))?;
        f.dialogue.validate()?;
        Ok(f)
    }
}

/// Balance of the fight, from `assets/data/m5/encounter.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Rules {
    /// Active actions the player gets before the boss holds the district.
    pub max_turns: u32,
    /// Respect lost by every failed active action (the boss answers back).
    pub failed_respect: u32,
    pub intimidate: Intimidation,
    pub bribe: Bribery,
    pub fight: Fight,
    pub retreat: Retreat,
}

/// Intimida: costs respect. Needs respect above the boss strength, then a roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Intimidation {
    pub cost: u32,
    /// Percent chance of success once the respect check passes.
    pub chance: u32,
}

/// Corrompi: costs the price of the boss (`Boss::price`). Needs low loyalty, then a roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Bribery {
    pub chance: u32,
}

/// Combatti: costs men. The chance grows by `per_man` for each man above the boss strength.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Fight {
    pub chance: u32,
    pub per_man: u32,
    /// Percent of the boss strength lost in men when the fight is won.
    pub win_loss_pct: u32,
    /// Percent of the men lost when the fight is lost.
    pub lose_loss_pct: u32,
}

/// Ritirata: always available, costs respect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Retreat {
    pub cost: u32,
}

impl Rules {
    pub fn parse(src: &str) -> Result<Self, String> {
        let r: Rules =
            ron::from_str(src).map_err(|e| format!("encounter rules parse error: {e}"))?;
        if r.max_turns == 0 {
            return Err("max_turns must be at least 1".into());
        }
        for (name, pct) in [
            ("intimidate", r.intimidate.chance),
            ("bribe", r.bribe.chance),
            ("fight", r.fight.chance),
            ("win_loss_pct", r.fight.win_loss_pct),
            ("lose_loss_pct", r.fight.lose_loss_pct),
        ] {
            if pct > 100 {
                return Err(format!("{name} above 100"));
            }
        }
        Ok(r)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Intimidate,
    Bribe,
    Fight,
    Retreat,
}

/// What the player brings to the encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forces {
    pub respect: u32,
    pub cash: u32,
    pub men: u32,
}

/// How the encounter ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The boss hands over the district.
    Defeated,
    /// The boss keeps the district after the last turn.
    Held,
    /// The player left.
    Retreated,
}

/// Where the encounter is. Only `Over` is final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// The conversation is still going: only retreat is possible.
    Talking,
    /// The player picks an action each turn.
    Acting,
    Over(Outcome),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncounterError {
    /// The action does not fit the current stage (e.g. nothing happens after the end).
    WrongStage,
    /// The player cannot pay the cost of the action.
    CannotAfford,
}

/// Effects of one action on the player, applied by the campaign.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Effects {
    pub cash_spent: u32,
    pub men_lost: u32,
    pub respect_lost: u32,
}

/// Inputs of one action: the situation and one roll in `0..100`.
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    pub forces: Forces,
    pub boss: &'a Boss,
    pub attitude: Attitude,
    pub rules: &'a Rules,
    pub roll: u32,
}

/// Result of a resolved action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub effects: Effects,
    /// Whether the player's attack landed (the boss reacts with a hit pose).
    pub success: bool,
}

/// State machine of one encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battle {
    pub stage: Stage,
    /// Turn number, from 1 to `max_turns`.
    pub turn: u32,
    pub max_turns: u32,
    /// The last active action failed or landed, used for the boss pose.
    pub last: Option<Turn>,
}

impl Battle {
    pub fn new(rules: &Rules) -> Self {
        Battle {
            stage: Stage::Talking,
            turn: 1,
            max_turns: rules.max_turns,
            last: None,
        }
    }

    /// Talking → Acting: the conversation is over.
    pub fn finish_talk(&mut self) -> Result<(), EncounterError> {
        match self.stage {
            Stage::Talking => {
                self.stage = Stage::Acting;
                Ok(())
            }
            _ => Err(EncounterError::WrongStage),
        }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        match self.stage {
            Stage::Over(o) => Some(o),
            _ => None,
        }
    }

    /// Resolves one action. Retreat is allowed in any open stage; the active actions only
    /// after the talk. A failed active action costs respect, and the boss holds the
    /// district once `max_turns` are used up.
    pub fn act(&mut self, action: Action, ctx: Ctx) -> Result<Turn, EncounterError> {
        if matches!(self.stage, Stage::Over(_)) {
            return Err(EncounterError::WrongStage);
        }
        let turn = match action {
            Action::Retreat => Turn {
                effects: Effects {
                    // Ritirata is always possible, even with no respect left: it costs what is there.
                    respect_lost: ctx.rules.retreat.cost.min(ctx.forces.respect),
                    ..Effects::default()
                },
                success: false,
            },
            _ => {
                if self.stage != Stage::Acting {
                    return Err(EncounterError::WrongStage);
                }
                resolve_active(action, &ctx)?
            }
        };

        self.last = Some(turn);
        self.stage = if action == Action::Retreat {
            Stage::Over(Outcome::Retreated)
        } else if turn.success {
            Stage::Over(Outcome::Defeated)
        } else if self.turn >= self.max_turns {
            Stage::Over(Outcome::Held)
        } else {
            self.turn += 1;
            Stage::Acting
        };
        Ok(turn)
    }
}

/// Percent chance that `action` succeeds now. 0 when a condition fails (respect not above
/// the strength, boss too loyal). Retreat always works.
pub fn chance(action: Action, forces: Forces, boss: &Boss, rules: &Rules) -> u32 {
    match action {
        Action::Intimidate if forces.respect > boss.strength => rules.intimidate.chance,
        Action::Bribe if boss.loyalty < BRIBABLE_BELOW => rules.bribe.chance,
        Action::Intimidate | Action::Bribe => 0,
        Action::Fight => {
            let edge = i64::from(forces.men) - i64::from(boss.strength);
            (i64::from(rules.fight.chance) + edge * i64::from(rules.fight.per_man)).clamp(5, 95)
                as u32
        }
        Action::Retreat => 100,
    }
}

/// Costs and roll of Intimida, Corrompi and Combatti.
fn resolve_active(action: Action, ctx: &Ctx) -> Result<Turn, EncounterError> {
    let Forces { respect, cash, men } = ctx.forces;
    let boss = ctx.boss;
    let rules = ctx.rules;
    let mut effects = Effects::default();
    let success = ctx.roll < chance(action, ctx.forces, boss, rules);
    match action {
        Action::Intimidate => {
            if respect < rules.intimidate.cost {
                return Err(EncounterError::CannotAfford);
            }
            effects.respect_lost = rules.intimidate.cost;
        }
        Action::Bribe => {
            let price = boss.price(ctx.attitude);
            if cash < price {
                return Err(EncounterError::CannotAfford);
            }
            effects.cash_spent = price;
        }
        Action::Fight => {
            if men == 0 {
                return Err(EncounterError::CannotAfford);
            }
            effects.men_lost = if success {
                boss.strength * rules.fight.win_loss_pct / 100
            } else {
                (men * rules.fight.lose_loss_pct).div_ceil(100)
            };
        }
        Action::Retreat => unreachable!("retreat is handled by Battle::act"),
    }
    if !success {
        effects.respect_lost += rules.failed_respect;
    }
    Ok(Turn { effects, success })
}

/// Frames of the boss idle animation.
pub const IDLE_FRAMES: usize = 4;
/// Idle frames per second.
pub const IDLE_FPS: f32 = 6.0;

/// What the boss sprite shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    /// Idle frame `0..IDLE_FRAMES`.
    Idle(usize),
    /// The boss has just been attacked.
    Hit,
    Defeat,
}

/// Picks the pose: defeat wins over hit, hit over idle.
pub fn pose(defeated: bool, hit: bool, elapsed_secs: f32) -> Pose {
    if defeated {
        Pose::Defeat
    } else if hit {
        Pose::Hit
    } else {
        Pose::Idle((elapsed_secs.max(0.0) * IDLE_FPS) as usize % IDLE_FRAMES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = include_str!("../../assets/data/m5/encounter.ron");

    fn rules() -> Rules {
        Rules::parse(RULES).unwrap()
    }

    fn boss() -> Boss {
        Boss {
            id: "b".into(),
            name: "B".into(),
            gang: "g".into(),
            strength: 7,
            loyalty: 40,
            bribe_cost: 200,
        }
    }

    const RICH: Forces = Forces {
        respect: 20,
        cash: 500,
        men: 20,
    };

    fn ctx<'a>(forces: Forces, boss: &'a Boss, rules: &'a Rules, roll: u32) -> Ctx<'a> {
        Ctx {
            forces,
            boss,
            attitude: Attitude::Neutral,
            rules,
            roll,
        }
    }

    /// A battle past the talk, ready for actions.
    fn acting(r: &Rules) -> Battle {
        let mut b = Battle::new(r);
        b.finish_talk().unwrap();
        b
    }

    // --- transitions -------------------------------------------------------------------

    #[test]
    fn talk_then_act_moves_to_acting() {
        let r = rules();
        let mut b = Battle::new(&r);
        assert_eq!(b.stage, Stage::Talking);
        b.finish_talk().unwrap();
        assert_eq!(b.stage, Stage::Acting);
        assert_eq!(b.finish_talk(), Err(EncounterError::WrongStage));
    }

    #[test]
    fn active_actions_are_refused_while_talking() {
        let r = rules();
        let boss = boss();
        let mut b = Battle::new(&r);
        for a in [Action::Intimidate, Action::Bribe, Action::Fight] {
            assert_eq!(
                b.act(a, ctx(RICH, &boss, &r, 0)),
                Err(EncounterError::WrongStage),
                "{a:?}"
            );
        }
        assert_eq!(b.stage, Stage::Talking);
    }

    #[test]
    fn success_ends_the_encounter_as_defeated() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let t = b.act(Action::Fight, ctx(RICH, &boss, &r, 0)).unwrap();
        assert!(t.success);
        assert_eq!(b.stage, Stage::Over(Outcome::Defeated));
    }

    #[test]
    fn a_failed_action_keeps_the_turn_open_and_costs_respect() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let weak = Forces {
            respect: 20,
            cash: 0,
            men: 1,
        };
        let t = b.act(Action::Fight, ctx(weak, &boss, &r, 99)).unwrap();
        assert!(!t.success);
        assert_eq!(t.effects.respect_lost, r.failed_respect);
        assert_eq!((b.stage, b.turn), (Stage::Acting, 2));
    }

    #[test]
    fn the_boss_holds_after_the_last_turn() {
        let r = rules();
        let boss = boss();
        let weak = Forces {
            respect: 20,
            cash: 0,
            men: 1,
        };
        let mut b = acting(&r);
        for _ in 0..r.max_turns - 1 {
            b.act(Action::Fight, ctx(weak, &boss, &r, 99)).unwrap();
            assert_eq!(b.stage, Stage::Acting);
        }
        b.act(Action::Fight, ctx(weak, &boss, &r, 99)).unwrap();
        assert_eq!(b.stage, Stage::Over(Outcome::Held));
    }

    #[test]
    fn retreat_is_always_available_even_while_talking_or_broke() {
        let r = rules();
        let boss = boss();
        let none = Forces {
            respect: 0,
            cash: 0,
            men: 0,
        };
        let mut talking = Battle::new(&r);
        let t = talking
            .act(Action::Retreat, ctx(none, &boss, &r, 0))
            .unwrap();
        assert_eq!(talking.stage, Stage::Over(Outcome::Retreated));
        // With no respect it costs what is left, never below zero.
        assert_eq!(t.effects.respect_lost, 0);

        let mut fighting = acting(&r);
        fighting
            .act(Action::Retreat, ctx(RICH, &boss, &r, 0))
            .unwrap();
        assert_eq!(fighting.stage, Stage::Over(Outcome::Retreated));
    }

    #[test]
    fn retreat_costs_the_rules_respect() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let t = b.act(Action::Retreat, ctx(RICH, &boss, &r, 0)).unwrap();
        assert_eq!(t.effects.respect_lost, r.retreat.cost);
    }

    #[test]
    fn nothing_happens_after_the_end() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        b.act(Action::Retreat, ctx(RICH, &boss, &r, 0)).unwrap();
        assert_eq!(
            b.act(Action::Retreat, ctx(RICH, &boss, &r, 0)),
            Err(EncounterError::WrongStage)
        );
        assert_eq!(b.finish_talk(), Err(EncounterError::WrongStage));
    }

    // --- every path ends validly -------------------------------------------------------

    #[test]
    fn every_action_sequence_ends_within_the_turn_limit() {
        let r = rules();
        let boss = boss();
        let actions = [Action::Intimidate, Action::Bribe, Action::Fight];
        let forces = [
            RICH,
            Forces {
                respect: 1,
                cash: 1,
                men: 1,
            },
        ];
        for &f in &forces {
            for &first in &actions {
                for roll in [0, 50, 99] {
                    let mut b = acting(&r);
                    let mut steps = 0;
                    while b.outcome().is_none() {
                        let a = if steps == 0 { first } else { Action::Fight };
                        match b.act(a, ctx(f, &boss, &r, roll)) {
                            Ok(_) | Err(EncounterError::CannotAfford) => {}
                            Err(e) => panic!("unexpected {e:?}"),
                        }
                        if b.outcome().is_none() && steps >= r.max_turns {
                            b.act(Action::Retreat, ctx(f, &boss, &r, roll)).unwrap();
                        }
                        steps += 1;
                    }
                    assert!(steps <= r.max_turns + 1, "{first:?} {f:?} {roll}");
                    assert!(matches!(
                        b.outcome(),
                        Some(Outcome::Defeated | Outcome::Held | Outcome::Retreated)
                    ));
                }
            }
        }
    }

    // --- costs and odds ----------------------------------------------------------------

    #[test]
    fn intimidate_needs_respect_above_strength_and_the_roll() {
        let r = rules();
        let boss = boss();
        let above = Forces {
            respect: boss.strength + 1,
            cash: 0,
            men: 0,
        };
        let equal = Forces {
            respect: boss.strength,
            cash: 0,
            men: 0,
        };
        let lucky = r.intimidate.chance - 1;
        let unlucky = r.intimidate.chance;
        let mut b = acting(&r);
        assert!(
            b.act(Action::Intimidate, ctx(above, &boss, &r, lucky))
                .unwrap()
                .success
        );
        let mut b = acting(&r);
        assert!(
            !b.act(Action::Intimidate, ctx(equal, &boss, &r, lucky))
                .unwrap()
                .success
        );
        let mut b = acting(&r);
        assert!(
            !b.act(Action::Intimidate, ctx(above, &boss, &r, unlucky))
                .unwrap()
                .success
        );
    }

    #[test]
    fn intimidate_costs_respect_and_is_refused_when_broke() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let none = Forces {
            respect: r.intimidate.cost - 1,
            cash: 0,
            men: 0,
        };
        assert_eq!(
            b.act(Action::Intimidate, ctx(none, &boss, &r, 0)),
            Err(EncounterError::CannotAfford)
        );
        assert_eq!(b.turn, 1, "a refused action does not use the turn");
    }

    #[test]
    fn bribe_pays_the_price_and_works_only_on_low_loyalty() {
        let r = rules();
        let mut b_boss = boss();
        let price = b_boss.price(Attitude::Neutral);
        let mut b = acting(&r);
        let t = b.act(Action::Bribe, ctx(RICH, &b_boss, &r, 0)).unwrap();
        assert_eq!(t.effects.cash_spent, price);
        assert!(t.success);

        b_boss.loyalty = BRIBABLE_BELOW;
        let mut b = acting(&r);
        let t = b.act(Action::Bribe, ctx(RICH, &b_boss, &r, 0)).unwrap();
        assert!(!t.success, "a loyal boss does not take the money");
        assert_eq!(t.effects.cash_spent, price);
    }

    #[test]
    fn respect_halves_the_bribe() {
        assert_eq!(boss().price(Attitude::Respectful), 100);
        assert_eq!(boss().price(Attitude::Hostile), 200);
    }

    #[test]
    fn bribe_is_refused_without_the_money() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let poor = Forces { cash: 199, ..RICH };
        assert_eq!(
            b.act(Action::Bribe, ctx(poor, &boss, &r, 0)),
            Err(EncounterError::CannotAfford)
        );
    }

    #[test]
    fn fight_chance_grows_with_the_men_above_the_boss_strength() {
        let r = rules();
        let boss = boss();
        let roll = r.fight.chance; // just over the base chance
        let even = Forces {
            men: boss.strength,
            ..RICH
        };
        let more = Forces {
            men: boss.strength + 10,
            ..RICH
        };
        let mut b = acting(&r);
        assert!(
            !b.act(Action::Fight, ctx(even, &boss, &r, roll))
                .unwrap()
                .success
        );
        let mut b = acting(&r);
        assert!(
            b.act(Action::Fight, ctx(more, &boss, &r, roll))
                .unwrap()
                .success
        );
    }

    #[test]
    fn fight_losses_are_proportional_to_strength_when_won_and_to_men_when_lost() {
        let r = rules();
        let boss = boss();
        let won = Forces { men: 50, ..RICH };
        let mut b = acting(&r);
        let t = b.act(Action::Fight, ctx(won, &boss, &r, 0)).unwrap();
        assert_eq!(
            t.effects.men_lost,
            boss.strength * r.fight.win_loss_pct / 100
        );

        let lost = Forces { men: 9, ..RICH };
        let mut b = acting(&r);
        let t = b.act(Action::Fight, ctx(lost, &boss, &r, 99)).unwrap();
        assert_eq!(
            t.effects.men_lost,
            (9 * r.fight.lose_loss_pct).div_ceil(100)
        );
    }

    #[test]
    fn fight_is_refused_without_men() {
        let r = rules();
        let boss = boss();
        let mut b = acting(&r);
        let none = Forces { men: 0, ..RICH };
        assert_eq!(
            b.act(Action::Fight, ctx(none, &boss, &r, 0)),
            Err(EncounterError::CannotAfford)
        );
    }

    #[test]
    fn shown_chance_matches_the_rules() {
        let r = rules();
        let mut boss = boss();
        assert_eq!(
            chance(Action::Intimidate, RICH, &boss, &r),
            r.intimidate.chance
        );
        boss.loyalty = 90;
        assert_eq!(chance(Action::Bribe, RICH, &boss, &r), 0);
        assert_eq!(chance(Action::Retreat, RICH, &boss, &r), 100);
        let few = Forces { men: 0, ..RICH };
        assert_eq!(chance(Action::Fight, few, &boss, &r), 5);
        let many = Forces { men: 200, ..RICH };
        assert_eq!(chance(Action::Fight, many, &boss, &r), 95);
    }

    #[test]
    fn idle_cycles_four_frames_then_hit_and_defeat_take_over() {
        let frames: Vec<Pose> = (0..5)
            .map(|i| pose(false, false, (i as f32 + 0.5) / IDLE_FPS))
            .collect();
        assert_eq!(frames, [0, 1, 2, 3, 0].map(Pose::Idle).to_vec());
        assert_eq!(pose(false, true, 1.0), Pose::Hit);
        assert_eq!(pose(true, true, 1.0), Pose::Defeat);
    }

    #[test]
    fn rules_file_parses_and_rejects_nonsense() {
        assert!(Rules::parse(RULES).is_ok());
        let bad = RULES.replace("max_turns: 3", "max_turns: 0");
        assert!(Rules::parse(&bad).unwrap_err().contains("max_turns"));
    }
}

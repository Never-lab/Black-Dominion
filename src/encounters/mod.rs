//! Encounters zone: how each action against a boss resolves.
//!
//! Pure and deterministic rules, no Bevy (docs/05-game-design.md §7).

use serde::Deserialize;

use crate::dialogue::Attitude;

/// Respect lost by running away.
pub const RETREAT_RESPECT_COST: u32 = 3;
/// A boss with loyalty below this takes bribes.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolution {
    pub won: bool,
    pub cash_spent: u32,
    pub men_lost: u32,
    pub respect_lost: u32,
}

/// Resolves one action; the encounter is over after it.
pub fn resolve(action: Action, forces: Forces, boss: &Boss, attitude: Attitude) -> Resolution {
    let mut r = Resolution {
        won: false,
        cash_spent: 0,
        men_lost: 0,
        respect_lost: 0,
    };
    match action {
        Action::Intimidate => {
            r.won = forces.respect > boss.strength;
            if !r.won {
                r.respect_lost = 2;
            }
        }
        Action::Bribe => {
            let price = boss.price(attitude);
            if forces.cash >= price {
                r.cash_spent = price;
                r.won = boss.loyalty < BRIBABLE_BELOW;
            }
        }
        Action::Fight => {
            r.won = forces.men >= boss.strength;
            r.men_lost = if r.won {
                boss.strength / 3
            } else {
                forces.men.div_ceil(2)
            };
        }
        Action::Retreat => r.respect_lost = RETREAT_RESPECT_COST,
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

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
        respect: 8,
        cash: 500,
        men: 7,
    };
    const POOR: Forces = Forces {
        respect: 7,
        cash: 99,
        men: 3,
    };

    #[test]
    fn strong_player_wins_every_active_action() {
        for a in [Action::Intimidate, Action::Bribe, Action::Fight] {
            assert!(resolve(a, RICH, &boss(), Attitude::Neutral).won, "{a:?}");
        }
    }

    #[test]
    fn weak_player_loses_and_pays_the_price() {
        let b = boss();
        assert_eq!(
            resolve(Action::Intimidate, POOR, &b, Attitude::Neutral).respect_lost,
            2
        );
        assert_eq!(
            resolve(Action::Bribe, POOR, &b, Attitude::Neutral).cash_spent,
            0
        );
        assert_eq!(
            resolve(Action::Fight, POOR, &b, Attitude::Neutral).men_lost,
            2
        );
    }

    #[test]
    fn retreat_is_always_possible_and_costs_respect() {
        let none = Forces {
            respect: 0,
            cash: 0,
            men: 0,
        };
        let r = resolve(Action::Retreat, none, &boss(), Attitude::Hostile);
        assert_eq!((r.won, r.respect_lost), (false, RETREAT_RESPECT_COST));
    }

    #[test]
    fn respect_halves_the_bribe_and_a_loyal_boss_keeps_the_money() {
        assert_eq!(boss().price(Attitude::Respectful), 100);
        let loyal = Boss {
            loyalty: 80,
            ..boss()
        };
        let r = resolve(Action::Bribe, RICH, &loyal, Attitude::Neutral);
        assert_eq!((r.won, r.cash_spent), (false, 200));
    }
}

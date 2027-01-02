//! Economy zone: businesses, dirty and clean money, laundering, raids and heat.
//!
//! Pure rules, no Bevy. Numbers live in `assets/data/m2/scenario.ron`.
//! Rules: docs/05-game-design.md §2, §4 and §5.

use serde::{Deserialize, Serialize};

/// Highest value heat can reach (docs/05-game-design.md §5).
pub const MAX_HEAT: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BusinessKind {
    Racket,
    Casino,
    Drugs,
    Laundry,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BusinessDef {
    pub kind: BusinessKind,
    pub name: String,
    /// One-off price to open the business, paid with clean money.
    pub setup_cost: u32,
    /// Weekly rent in a district of value 100. Rent is dirty money.
    pub rent: u32,
    /// Weekly cost, paid with clean money.
    pub upkeep: u32,
    /// Heat added each week.
    pub heat: u32,
    /// Dirty money lost when the business is raided.
    pub risk: u32,
    /// Men who move into the district to run it (they also defend it).
    pub men: u32,
    pub min_respect: u32,
    /// Percent chance per week of a police raid at ordinary heat.
    #[serde(default)]
    pub raid_chance: u32,
    /// Laundering only: dirty money washed per week.
    #[serde(default)]
    pub wash_capacity: u32,
    /// Laundering only: percent of the washed money kept as commission.
    #[serde(default)]
    pub commission: u32,
}

/// Heat rules (docs/05-game-design.md §5). Values come from `scenario.ron`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct HeatRules {
    /// From this heat on, raids are more frequent and a business can be seized.
    pub raid_from: u32,
    /// From this heat on, a district can be lost.
    pub district_risk_from: u32,
    /// Raid chance multiplier while heat is at or above `raid_from`.
    pub raid_factor: u32,
    /// Percent chance per hot week that one random business is seized.
    pub seizure_chance: u32,
    /// Percent chance per week that one random district is lost, at or above `district_risk_from`.
    pub district_loss_chance: u32,
    /// Heat lost in a week without any business.
    pub quiet_decay: u32,
    /// Heat lost in a week when laundering washed money.
    pub wash_cooling: u32,
}

/// Money the player holds. Clean money pays for purchases and upkeep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Funds {
    pub clean: u32,
    pub dirty: u32,
}

/// Rent scales with the district value (100 = nominal).
pub fn weekly_rent(def: &BusinessDef, district_value: u32) -> u32 {
    (u64::from(def.rent) * u64::from(district_value) / 100) as u32
}

/// Result of one week over all the player businesses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekReport {
    pub funds: Funds,
    pub heat: u32,
    pub rent: u32,
    pub upkeep: u32,
    /// Dirty money washed this week, and the commission kept by the launderers.
    pub washed: u32,
    pub commission: u32,
    pub raids: u32,
    /// Index in `open` of the business the police seize this week.
    pub seized: Option<usize>,
    /// The district at risk of being lost this week.
    pub district_at_risk: bool,
}

/// Settles a week. `open` lists `(business, district value)` for every open business.
///
/// Order: rent comes in as dirty money; raids take dirty money; laundering washes what is
/// left, up to each launderer's capacity; upkeep is paid in clean money; heat rises with the
/// businesses and cools with laundering, or falls in a quiet week. Seizure and district risk
/// are rolled on the heat the week started with.
pub fn settle_week(
    open: &[(&BusinessDef, u32)],
    funds: Funds,
    heat: u32,
    rules: &HeatRules,
    rng: &mut Rng,
) -> WeekReport {
    let rent: u32 = open.iter().map(|(b, v)| weekly_rent(b, *v)).sum();
    let mut dirty = funds.dirty + rent;
    let mut clean = funds.clean;

    let hot = heat >= rules.raid_from;
    let mut raids = 0;
    for (b, _) in open {
        let factor = if hot { rules.raid_factor } else { 1 };
        let chance = (b.raid_chance * factor).min(100);
        if rng.chance(chance) {
            raids += 1;
            dirty = dirty.saturating_sub(b.risk);
        }
    }

    let mut washed = 0;
    let mut commission = 0;
    for (b, _) in open.iter().filter(|(b, _)| b.wash_capacity > 0) {
        let amount = dirty.min(b.wash_capacity);
        let fee = amount * b.commission / 100;
        dirty -= amount;
        washed += amount;
        commission += fee;
        clean += amount - fee;
    }

    let upkeep: u32 = open.iter().map(|(b, _)| b.upkeep).sum();
    clean = clean.saturating_sub(upkeep);

    let gain: u32 = open.iter().map(|(b, _)| b.heat).sum();
    let mut next = (heat + gain).min(MAX_HEAT);
    if open.is_empty() {
        next = next.saturating_sub(rules.quiet_decay);
    } else if washed > 0 {
        next = next.saturating_sub(rules.wash_cooling);
    }

    let seized = if hot && !open.is_empty() && rng.chance(rules.seizure_chance) {
        Some(rng.below(open.len()))
    } else {
        None
    };
    let district_at_risk =
        heat >= rules.district_risk_from && rng.chance(rules.district_loss_chance);

    WeekReport {
        funds: Funds { clean, dirty },
        heat: next,
        rent,
        upkeep,
        washed,
        commission,
        raids,
        seized,
        district_at_risk,
    }
}

/// Small deterministic generator (splitmix64). Every simulation takes a fixed seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// Current state, for saving.
    pub fn state(&self) -> u64 {
        self.0
    }

    /// Resumes a generator from [`Rng::state`].
    pub fn from_state(state: u64) -> Self {
        Rng(state)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// True with `pct` percent chance: 0 never, 100 always.
    pub fn chance(&mut self, pct: u32) -> bool {
        self.next_u64() % 100 < u64::from(pct)
    }

    /// Index in `0..n`. `n` must be greater than zero.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn business(kind: BusinessKind) -> BusinessDef {
        BusinessDef {
            kind,
            name: "b".into(),
            setup_cost: 60,
            rent: 50,
            upkeep: 5,
            heat: 3,
            risk: 40,
            men: 2,
            min_respect: 0,
            raid_chance: 0,
            wash_capacity: 0,
            commission: 0,
        }
    }

    fn laundry() -> BusinessDef {
        BusinessDef {
            rent: 0,
            upkeep: 8,
            heat: 1,
            wash_capacity: 60,
            commission: 25,
            ..business(BusinessKind::Laundry)
        }
    }

    /// Heat rules with every random roll off, unless a test switches one on.
    fn rules() -> HeatRules {
        HeatRules {
            raid_from: 50,
            district_risk_from: 80,
            raid_factor: 2,
            seizure_chance: 0,
            district_loss_chance: 0,
            quiet_decay: 6,
            wash_cooling: 5,
        }
    }

    fn funds(clean: u32, dirty: u32) -> Funds {
        Funds { clean, dirty }
    }

    #[test]
    fn rent_scales_with_district_value() {
        assert_eq!(weekly_rent(&business(BusinessKind::Racket), 100), 50);
        assert_eq!(weekly_rent(&business(BusinessKind::Racket), 120), 60);
    }

    #[test]
    fn rent_is_dirty_and_upkeep_is_paid_clean() {
        let b = business(BusinessKind::Racket);
        let mut rng = Rng::new(1);
        let r = settle_week(&[(&b, 100), (&b, 100)], funds(20, 0), 0, &rules(), &mut rng);
        assert_eq!((r.rent, r.upkeep), (100, 10));
        assert_eq!(r.funds, funds(10, 100));
        assert_eq!(r.heat, 6);
    }

    #[test]
    fn laundering_washes_up_to_capacity_and_keeps_commission() {
        let (b, l) = (business(BusinessKind::Racket), laundry());
        let mut rng = Rng::new(1);
        let r = settle_week(
            &[(&b, 100), (&l, 100)],
            funds(0, 100),
            0,
            &rules(),
            &mut rng,
        );
        // 100 dirty in stock + 50 rent = 150; the launderer takes 60 of it, 25% commission.
        assert_eq!((r.washed, r.commission), (60, 15));
        assert_eq!(r.funds.dirty, 90);
        assert_eq!(r.funds.clean, 45 - 13);
    }

    #[test]
    fn laundering_never_washes_more_than_the_dirty_money() {
        let l = laundry();
        let mut rng = Rng::new(1);
        let r = settle_week(&[(&l, 100)], funds(0, 10), 0, &rules(), &mut rng);
        assert_eq!((r.washed, r.commission), (10, 2));
        assert_eq!(r.funds, funds(8 - 8, 0));
    }

    #[test]
    fn laundering_cools_the_heat_and_a_quiet_week_cools_more() {
        let b = business(BusinessKind::Racket);
        let l = laundry();
        let mut rng = Rng::new(1);
        let washing = settle_week(&[(&b, 100), (&l, 100)], funds(0, 0), 20, &rules(), &mut rng);
        assert_eq!(washing.heat, 20 + 3 + 1 - 5);
        let quiet = settle_week(&[], funds(0, 0), 20, &rules(), &mut rng);
        assert_eq!(quiet.heat, 14);
        assert_eq!(quiet.rent + quiet.upkeep, 0);
    }

    #[test]
    fn heat_is_capped_and_never_goes_negative() {
        let b = business(BusinessKind::Drugs);
        let mut rng = Rng::new(1);
        let r = settle_week(&[(&b, 100)], funds(0, 0), 99, &rules(), &mut rng);
        assert_eq!(r.heat, MAX_HEAT);
        assert_eq!(settle_week(&[], funds(0, 0), 4, &rules(), &mut rng).heat, 0);
    }

    #[test]
    fn seizure_needs_heat_from_fifty_on() {
        let b = business(BusinessKind::Racket);
        let hot = HeatRules {
            seizure_chance: 100,
            ..rules()
        };
        let mut rng = Rng::new(7);
        let cool = settle_week(&[(&b, 100)], funds(0, 0), 49, &hot, &mut rng);
        assert_eq!(cool.seized, None);
        let warm = settle_week(&[(&b, 100)], funds(0, 0), 50, &hot, &mut rng);
        assert_eq!(warm.seized, Some(0));
    }

    #[test]
    fn district_is_at_risk_only_from_eighty_on() {
        let always = HeatRules {
            district_loss_chance: 100,
            ..rules()
        };
        let mut rng = Rng::new(7);
        assert!(!settle_week(&[], funds(0, 0), 79, &always, &mut rng).district_at_risk);
        assert!(settle_week(&[], funds(0, 0), 80, &always, &mut rng).district_at_risk);
    }

    #[test]
    fn raids_are_more_frequent_above_the_threshold() {
        let b = BusinessDef {
            raid_chance: 20,
            ..business(BusinessKind::Casino)
        };
        let count = |heat: u32| -> u32 {
            (0..1000)
                .map(|seed| {
                    let mut rng = Rng::new(seed);
                    settle_week(&[(&b, 100)], funds(0, 0), heat, &rules(), &mut rng).raids
                })
                .sum()
        };
        let calm = count(49);
        let hot = count(50);
        assert!(hot > calm, "hot {hot} should beat calm {calm}");
        // Calm weeks raid about 20% of the time, hot weeks about 40%.
        assert!((150..250).contains(&calm), "calm raids {calm}");
        assert!((350..450).contains(&hot), "hot raids {hot}");
    }

    #[test]
    fn a_raid_takes_dirty_money_but_never_below_zero() {
        let b = BusinessDef {
            raid_chance: 100,
            ..business(BusinessKind::Casino)
        };
        let mut rng = Rng::new(1);
        let r = settle_week(&[(&b, 100)], funds(0, 0), 0, &rules(), &mut rng);
        assert_eq!(r.raids, 1);
        // Rent 50 in, risk 40 out.
        assert_eq!(r.funds.dirty, 10);
    }

    #[test]
    fn rng_is_deterministic_for_a_seed() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        let xs: Vec<u64> = (0..5).map(|_| a.next_u64()).collect();
        let ys: Vec<u64> = (0..5).map(|_| b.next_u64()).collect();
        assert_eq!(xs, ys);
        assert!(!Rng::new(0).chance(0));
        assert!(Rng::new(0).chance(100));
    }
}

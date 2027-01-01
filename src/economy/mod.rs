//! Economy zone: business definitions, raid risk and weekly rent, upkeep and heat.
//!
//! Pure rules, no Bevy. Numbers live in `assets/data/m2/scenario.ron`.

use serde::Deserialize;

/// Highest value heat can reach (docs/05-game-design.md §2).
pub const MAX_HEAT: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BusinessKind {
    Racket,
    Casino,
    Drugs,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BusinessDef {
    pub kind: BusinessKind,
    pub name: String,
    /// One-off price to open the business.
    pub setup_cost: u32,
    /// Weekly rent in a district of value 100.
    pub rent: u32,
    pub upkeep: u32,
    /// Heat added each week.
    pub heat: u32,
    /// Money lost when a rival gang raids this business.
    pub risk: u32,
    /// Men who move into the district to run it (they also defend it).
    pub men: u32,
    pub min_respect: u32,
}

/// Rent scales with the district value (100 = nominal).
pub fn weekly_rent(def: &BusinessDef, district_value: u32) -> u32 {
    (u64::from(def.rent) * u64::from(district_value) / 100) as u32
}

/// Result of one week over all the player businesses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekReport {
    pub rent: u32,
    pub upkeep: u32,
    pub heat_after: u32,
}

/// Settles a week. `open` lists `(business, district value)` for every open business.
///
/// Heat at or above `penalty_from` halves the rent. Heat rises with the businesses and
/// falls by `decay` in a week without any.
pub fn settle_week(
    open: &[(&BusinessDef, u32)],
    heat: u32,
    decay: u32,
    penalty_from: u32,
) -> WeekReport {
    let mut rent: u32 = open.iter().map(|(b, v)| weekly_rent(b, *v)).sum();
    if heat >= penalty_from {
        rent /= 2;
    }
    let upkeep = open.iter().map(|(b, _)| b.upkeep).sum();
    let heat_after = if open.is_empty() {
        heat.saturating_sub(decay)
    } else {
        (heat + open.iter().map(|(b, _)| b.heat).sum::<u32>()).min(MAX_HEAT)
    };
    WeekReport {
        rent,
        upkeep,
        heat_after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn racket() -> BusinessDef {
        BusinessDef {
            kind: BusinessKind::Racket,
            name: "r".into(),
            setup_cost: 60,
            rent: 50,
            upkeep: 5,
            heat: 3,
            risk: 40,
            men: 2,
            min_respect: 0,
        }
    }

    #[test]
    fn rent_scales_with_district_value() {
        assert_eq!(weekly_rent(&racket(), 100), 50);
        assert_eq!(weekly_rent(&racket(), 120), 60);
    }

    #[test]
    fn week_sums_rent_upkeep_and_heat() {
        let b = racket();
        let r = settle_week(&[(&b, 100), (&b, 100)], 10, 6, 80);
        assert_eq!((r.rent, r.upkeep, r.heat_after), (100, 10, 16));
    }

    #[test]
    fn high_heat_halves_rent_and_heat_is_capped() {
        let b = racket();
        let r = settle_week(&[(&b, 100)], 99, 6, 80);
        assert_eq!((r.rent, r.heat_after), (25, MAX_HEAT));
    }

    #[test]
    fn quiet_week_cools_down() {
        assert_eq!(settle_week(&[], 4, 6, 80).heat_after, 0);
        assert_eq!(settle_week(&[], 20, 6, 80).heat_after, 14);
    }
}

//! Seeded weekly simulation of the gangs (docs/05-game-design.md §6).
//!
//! Pure and deterministic: the same scenario and seed always give the same events.
//! Every gang acts at most once a week: it expands into an unclaimed district or declares war.
//! Numbers live in `assets/data/m2/factions.ron` and `assets/data/m2/factions_sim.ron`.

use serde::Deserialize;

use super::{FactionRules, Gang, Personality};
use crate::economy::Rng;
use crate::world::{adjacency, District, DistrictKind};

/// Who holds a district.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Nobody,
    /// Index into `World::gangs`.
    Gang(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turf {
    pub owner: Owner,
    pub defense: u32,
}

/// Why a gang left the game. Every dissolution has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// The gang lost its last district.
    NoTerritory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Expanded {
        week: u32,
        gang: usize,
        district: usize,
    },
    Conquered {
        week: u32,
        attacker: usize,
        defender: usize,
        district: usize,
    },
    Allied {
        week: u32,
        a: usize,
        b: usize,
    },
    AllianceBroken {
        week: u32,
        a: usize,
        b: usize,
    },
    Dissolved {
        week: u32,
        gang: usize,
        cause: Cause,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    pub gangs: Vec<Gang>,
    pub turf: Vec<Turf>,
    pub neighbours: Vec<Vec<usize>>,
    relations: Vec<Vec<i32>>,
    allied: Vec<Vec<bool>>,
    pub active: Vec<bool>,
    rng: Rng,
    pub week: u32,
    pub events: Vec<Event>,
}

/// One gang and the districts it holds at the start (`factions_sim.ron`).
#[derive(Debug, Clone, Deserialize)]
pub struct Start {
    pub gang: String,
    pub districts: Vec<String>,
}

/// Simulation scenario (`assets/data/m2/factions_sim.ron`).
#[derive(Debug, Clone, Deserialize)]
pub struct SimScenario {
    pub seed: u64,
    pub weeks: u32,
    pub defense_porto: u32,
    pub defense_centro: u32,
    pub defense_periferia: u32,
    pub gangs: Vec<Gang>,
    pub starts: Vec<Start>,
}

pub fn parse_scenario(src: &str) -> Result<SimScenario, String> {
    ron::from_str(src).map_err(|e| format!("factions_sim.ron parse error: {e}"))
}

impl World {
    pub fn new(gangs: Vec<Gang>, turf: Vec<Turf>, neighbours: Vec<Vec<usize>>, seed: u64) -> Self {
        let n = gangs.len();
        World {
            gangs,
            turf,
            neighbours,
            relations: vec![vec![0; n]; n],
            allied: vec![vec![false; n]; n],
            active: vec![true; n],
            rng: Rng::new(seed),
            week: 0,
            events: Vec::new(),
        }
    }

    /// Builds the starting world on `districts`. Unclaimed districts get a defense from their kind.
    pub fn from_scenario(s: &SimScenario, districts: &[District]) -> Result<Self, String> {
        let mut turf: Vec<Turf> = districts
            .iter()
            .map(|d| Turf {
                owner: Owner::Nobody,
                defense: match d.kind {
                    DistrictKind::Porto => s.defense_porto,
                    DistrictKind::Centro => s.defense_centro,
                    DistrictKind::Periferia => s.defense_periferia,
                },
            })
            .collect();
        for start in &s.starts {
            let g = s
                .gangs
                .iter()
                .position(|g| g.id == start.gang)
                .ok_or_else(|| format!("unknown gang in starts: {}", start.gang))?;
            for id in &start.districts {
                let t = districts
                    .iter()
                    .position(|d| &d.id == id)
                    .ok_or_else(|| format!("unknown district in starts: {id}"))?;
                if turf[t].owner != Owner::Nobody {
                    return Err(format!("district claimed twice: {id}"));
                }
                turf[t].owner = Owner::Gang(g);
            }
        }
        Ok(World::new(
            s.gangs.clone(),
            turf,
            adjacency(districts),
            s.seed,
        ))
    }

    pub fn run(&mut self, weeks: u32, rules: &FactionRules) {
        for _ in 0..weeks {
            self.step(rules);
        }
    }

    /// One week: income, alliances, one action per gang that rolls to act, then dissolutions.
    pub fn step(&mut self, rules: &FactionRules) {
        self.week += 1;
        self.collect_income(rules);
        self.recruit(rules);
        self.update_alliances(rules);
        for g in 0..self.gangs.len() {
            if !self.active[g] {
                continue;
            }
            let chance = rules.profile(self.gangs[g].personality).act_chance;
            if self.rng.chance(chance) {
                self.act(g, rules);
            }
        }
        self.dissolve_empty_gangs();
    }

    pub fn held(&self, gang: usize) -> usize {
        self.turf
            .iter()
            .filter(|t| t.owner == Owner::Gang(gang))
            .count()
    }

    pub fn relation(&self, a: usize, b: usize) -> i32 {
        self.relations[a][b]
    }

    pub fn is_allied(&self, a: usize, b: usize) -> bool {
        self.allied[a][b]
    }

    /// Control changes per gang: districts gained, plus districts lost in a war.
    pub fn control_changes(&self) -> Vec<u32> {
        let mut changes = vec![0; self.gangs.len()];
        for e in &self.events {
            match *e {
                Event::Expanded { gang, .. } => changes[gang] += 1,
                Event::Conquered {
                    attacker, defender, ..
                } => {
                    changes[attacker] += 1;
                    changes[defender] += 1;
                }
                _ => {}
            }
        }
        changes
    }

    fn collect_income(&mut self, rules: &FactionRules) {
        for g in 0..self.gangs.len() {
            if !self.active[g] {
                continue;
            }
            let bonus = rules.profile(self.gangs[g].personality).income_bonus;
            let per_district = rules.income_per_district * self.held(g) as u32;
            let gain = rules.weekly_income + per_district + bonus;
            self.gangs[g].budget = self.gangs[g].budget.saturating_add(gain);
        }
    }

    fn recruit(&mut self, rules: &FactionRules) {
        for g in 0..self.gangs.len() {
            if !self.active[g] {
                continue;
            }
            let gang = &mut self.gangs[g];
            gang.strength = gang
                .strength
                .saturating_add(rules.recruits_per_week)
                .min(rules.strength_cap.max(gang.strength));
        }
    }

    fn update_alliances(&mut self, rules: &FactionRules) {
        let n = self.gangs.len();
        for a in 0..n {
            for b in a + 1..n {
                if !self.active[a] || !self.active[b] {
                    continue;
                }
                if self.allied[a][b] {
                    self.shift(a, b, rules.ally_relation_change);
                    if self.relations[a][b] <= rules.alliance_keep_above {
                        self.set_alliance(a, b, false);
                        self.events.push(Event::AllianceBroken {
                            week: self.week,
                            a,
                            b,
                        });
                    }
                } else if self.borders(a, b) && self.either_diplomatic(a, b) {
                    self.shift(a, b, rules.border_trust);
                }
            }
        }
        for d in 0..n {
            if !self.active[d] || self.gangs[d].personality != Personality::Diplomatic {
                continue;
            }
            for h in 0..n {
                if h == d || !self.active[h] || self.allied[d][h] {
                    continue;
                }
                if self.relations[d][h] >= rules.alliance_form_at && self.borders(d, h) {
                    self.set_alliance(d, h, true);
                    self.events.push(Event::Allied {
                        week: self.week,
                        a: d.min(h),
                        b: d.max(h),
                    });
                }
            }
        }
    }

    fn act(&mut self, g: usize, rules: &FactionRules) {
        let personality = self.gangs[g].personality;
        let profile = *rules.profile(personality);
        let spendable = self.gangs[g].budget.saturating_sub(profile.reserve);

        // Every affordable target, as (rank, defense, district). Rank 0 is a war, 1 an unclaimed district.
        let mut candidates: Vec<(u8, u32, usize)> = Vec::new();
        for t in 0..self.turf.len() {
            let turf = self.turf[t];
            if turf.owner == Owner::Gang(g) || !self.touches(g, t) {
                continue;
            }
            let rank = match turf.owner {
                Owner::Nobody => {
                    if spendable < rules.expand_cost {
                        continue;
                    }
                    if personality == Personality::Cautious
                        && turf.defense > rules.cautious_max_defense
                    {
                        continue;
                    }
                    u8::from(personality == Personality::Aggressive)
                }
                Owner::Gang(h) => {
                    // Cautious gangs fight back only against a gang that has hurt their relation.
                    let may_fight = match personality {
                        Personality::Aggressive | Personality::Opportunist => true,
                        Personality::Cautious => self.relations[g][h] < 0,
                        Personality::Diplomatic => false,
                    };
                    if !may_fight
                        || self.allied[g][h]
                        || spendable < rules.war_cost
                        || !self.gangs[g].can_wage_war(turf.defense, rules.war_ratio_pct)
                    {
                        continue;
                    }
                    0
                }
            };
            candidates.push((rank, turf.defense, t));
        }

        // Aggressive gangs pick at random (seeded) among their best kind of target, so no district
        // is a permanent target. The others take the weakest target.
        let pick = if personality == Personality::Aggressive {
            let best_rank = candidates.iter().map(|c| c.0).min();
            let pool: Vec<usize> = candidates
                .iter()
                .filter(|c| Some(c.0) == best_rank)
                .map(|c| c.2)
                .collect();
            if pool.is_empty() {
                None
            } else {
                Some(pool[self.rng.below(pool.len())])
            }
        } else {
            candidates.iter().min_by_key(|c| (c.1, c.2)).map(|c| c.2)
        };

        let Some(t) = pick else { return };
        let week = self.week;
        match self.turf[t].owner {
            Owner::Nobody => {
                self.gangs[g].budget = self.gangs[g].budget.saturating_sub(rules.expand_cost);
                self.turf[t].owner = Owner::Gang(g);
                self.events.push(Event::Expanded {
                    week,
                    gang: g,
                    district: t,
                });
            }
            Owner::Gang(h) => {
                let old = self.turf[t].defense;
                self.gangs[g].budget = self.gangs[g].budget.saturating_sub(rules.war_cost);
                // The conquered district keeps its garrison: retaking it needs the same strength.
                self.turf[t].owner = Owner::Gang(g);
                self.turf[t].defense = old;
                // Men lost in the fight: half the garrison, plus one.
                let losses = old / 2 + 1;
                self.gangs[g].strength = self.gangs[g].strength.saturating_sub(losses).max(1);
                self.shift(g, h, -rules.war_relation_loss);
                self.events.push(Event::Conquered {
                    week,
                    attacker: g,
                    defender: h,
                    district: t,
                });
            }
        }
    }

    fn dissolve_empty_gangs(&mut self) {
        for g in 0..self.gangs.len() {
            if !self.active[g] || self.held(g) > 0 {
                continue;
            }
            self.active[g] = false;
            for h in 0..self.gangs.len() {
                if self.allied[g][h] {
                    self.set_alliance(g, h, false);
                    self.events.push(Event::AllianceBroken {
                        week: self.week,
                        a: g.min(h),
                        b: g.max(h),
                    });
                }
            }
            self.events.push(Event::Dissolved {
                week: self.week,
                gang: g,
                cause: Cause::NoTerritory,
            });
        }
    }

    /// True if district `t` is next to a district held by gang `g`.
    fn touches(&self, g: usize, t: usize) -> bool {
        self.neighbours[t]
            .iter()
            .any(|&u| self.turf[u].owner == Owner::Gang(g))
    }

    /// True if some district of `a` is next to a district of `b`.
    fn borders(&self, a: usize, b: usize) -> bool {
        (0..self.turf.len()).any(|t| self.turf[t].owner == Owner::Gang(a) && self.touches(b, t))
    }

    fn either_diplomatic(&self, a: usize, b: usize) -> bool {
        self.gangs[a].personality == Personality::Diplomatic
            || self.gangs[b].personality == Personality::Diplomatic
    }

    fn shift(&mut self, a: usize, b: usize, delta: i32) {
        let r = (self.relations[a][b] + delta).clamp(-100, 100);
        self.relations[a][b] = r;
        self.relations[b][a] = r;
    }

    fn set_alliance(&mut self, a: usize, b: usize, on: bool) {
        self.allied[a][b] = on;
        self.allied[b][a] = on;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factions::parse_rules;

    const RULES: &str = include_str!("../../assets/data/m2/factions.ron");

    /// Rules where every gang acts every week and has no income, so one week is one decision.
    fn rules() -> FactionRules {
        let mut r = parse_rules(RULES).expect("factions.ron must parse");
        r.weekly_income = 0;
        r.income_per_district = 0;
        r.recruits_per_week = 0;
        for p in &mut r.profiles {
            p.act_chance = 100;
            p.income_bonus = 0;
        }
        r
    }

    fn gang(id: &str, personality: Personality, strength: u32, budget: u32) -> Gang {
        Gang {
            id: id.into(),
            name: id.into(),
            personality,
            strength,
            relation: 0,
            budget,
        }
    }

    fn turf(owner: Owner, defense: u32) -> Turf {
        Turf { owner, defense }
    }

    /// Districts in a row: 0 - 1 - 2 - ...
    fn line(n: usize) -> Vec<Vec<usize>> {
        (0..n)
            .map(|i| {
                let mut v = Vec::new();
                if i > 0 {
                    v.push(i - 1);
                }
                if i + 1 < n {
                    v.push(i + 1);
                }
                v
            })
            .collect()
    }

    #[test]
    fn expansion_takes_one_unclaimed_neighbour_and_pays() {
        let gangs = vec![gang("a", Personality::Diplomatic, 5, 10)];
        let t = vec![
            turf(Owner::Gang(0), 2),
            turf(Owner::Nobody, 2),
            turf(Owner::Nobody, 2),
        ];
        let mut w = World::new(gangs, t, line(3), 1);
        w.step(&rules());
        assert_eq!(w.turf[1].owner, Owner::Gang(0));
        assert_eq!(w.turf[2].owner, Owner::Nobody, "one action per week");
        assert_eq!(w.gangs[0].budget, 10 - rules().expand_cost);
    }

    #[test]
    fn reserve_is_never_spent_on_expansion() {
        let base = rules();
        let cost = base.expand_cost;
        let reserve = base.profile(Personality::Diplomatic).reserve;
        let t = || vec![turf(Owner::Gang(0), 2), turf(Owner::Nobody, 2)];

        let mut short = World::new(
            vec![gang("a", Personality::Diplomatic, 5, reserve + cost - 1)],
            t(),
            line(2),
            1,
        );
        short.step(&base);
        assert_eq!(short.turf[1].owner, Owner::Nobody);

        let mut enough = World::new(
            vec![gang("a", Personality::Diplomatic, 5, reserve + cost)],
            t(),
            line(2),
            1,
        );
        enough.step(&base);
        assert_eq!(enough.turf[1].owner, Owner::Gang(0));
        assert_eq!(enough.gangs[0].budget, reserve);
    }

    #[test]
    fn cautious_takes_only_weak_unclaimed_districts() {
        let r = rules();
        let weak = vec![
            turf(Owner::Gang(0), 2),
            turf(Owner::Nobody, r.cautious_max_defense),
        ];
        let mut w = World::new(
            vec![gang("c", Personality::Cautious, 5, 50)],
            weak,
            line(2),
            1,
        );
        w.step(&r);
        assert_eq!(w.turf[1].owner, Owner::Gang(0));

        let strong = vec![
            turf(Owner::Gang(0), 2),
            turf(Owner::Nobody, r.cautious_max_defense + 1),
        ];
        let mut w = World::new(
            vec![gang("c", Personality::Cautious, 5, 50)],
            strong,
            line(2),
            1,
        );
        w.step(&r);
        assert_eq!(w.turf[1].owner, Owner::Nobody);
    }

    #[test]
    fn aggressive_declares_war_only_at_the_strength_ratio() {
        let r = rules();
        let build = |defense: u32| {
            World::new(
                vec![
                    gang("a", Personality::Aggressive, 6, 50),
                    gang("b", Personality::Cautious, 5, 0),
                ],
                vec![turf(Owner::Gang(0), 2), turf(Owner::Gang(1), defense)],
                line(2),
                1,
            )
        };
        let mut ok = build(4); // 6 >= 4 * 1.5
        ok.step(&r);
        assert_eq!(ok.turf[1].owner, Owner::Gang(0));
        assert!(ok
            .events
            .iter()
            .any(|e| matches!(e, Event::Conquered { .. })));

        let mut no = build(5); // 6 < 5 * 1.5
        no.step(&r);
        assert_eq!(no.turf[1].owner, Owner::Gang(1));
        assert!(no.events.is_empty());
    }

    #[test]
    fn cautious_fights_back_only_after_a_grudge() {
        let r = rules();
        let build = |relation: i32| {
            let mut w = World::new(
                vec![
                    gang("a", Personality::Cautious, 50, 50),
                    gang("b", Personality::Aggressive, 1, 0),
                ],
                vec![turf(Owner::Gang(0), 2), turf(Owner::Gang(1), 1)],
                line(2),
                1,
            );
            w.relations[0][1] = relation;
            w.relations[1][0] = relation;
            w
        };
        let mut calm = build(0);
        calm.step(&r);
        assert_eq!(calm.turf[1].owner, Owner::Gang(1));

        let mut grudge = build(-10);
        grudge.step(&r);
        assert_eq!(grudge.turf[1].owner, Owner::Gang(0));
    }

    #[test]
    fn diplomatic_and_cautious_never_start_wars() {
        let r = rules();
        for p in [Personality::Diplomatic, Personality::Cautious] {
            let mut w = World::new(
                vec![gang("a", p, 50, 50), gang("b", Personality::Cautious, 1, 0)],
                vec![turf(Owner::Gang(0), 2), turf(Owner::Gang(1), 1)],
                line(2),
                1,
            );
            w.step(&r);
            assert_eq!(w.turf[1].owner, Owner::Gang(1), "{p:?} must not attack");
        }
    }

    #[test]
    fn allies_do_not_fight_each_other() {
        let r = rules();
        let mut w = World::new(
            vec![
                gang("a", Personality::Aggressive, 50, 50),
                gang("b", Personality::Opportunist, 1, 0),
            ],
            vec![turf(Owner::Gang(0), 2), turf(Owner::Gang(1), 1)],
            line(2),
            1,
        );
        w.set_alliance(0, 1, true);
        w.relations[0][1] = 50;
        w.relations[1][0] = 50;
        w.step(&r);
        assert_eq!(w.turf[1].owner, Owner::Gang(1));
    }

    #[test]
    fn alliance_forms_and_breaks_at_the_thresholds() {
        let r = rules();
        // Both gangs hold their districts, so nothing else happens in the week.
        let mut w = World::new(
            vec![
                gang("d", Personality::Diplomatic, 1, 0),
                gang("h", Personality::Cautious, 1, 0),
            ],
            vec![turf(Owner::Gang(0), 9), turf(Owner::Gang(1), 9)],
            line(2),
            1,
        );
        w.shift(0, 1, r.alliance_form_at);
        w.step(&r);
        assert!(w.is_allied(0, 1));
        assert_eq!(
            w.events,
            vec![Event::Allied {
                week: 1,
                a: 0,
                b: 1
            }]
        );

        // Weekly change is -1 between allies: the relation must be at or below the threshold after it.
        let delta = r.alliance_keep_above - w.relation(0, 1);
        w.shift(0, 1, delta);
        w.step(&r);
        assert!(!w.is_allied(0, 1));
        assert_eq!(
            w.events.last(),
            Some(&Event::AllianceBroken {
                week: 2,
                a: 0,
                b: 1
            })
        );
    }

    #[test]
    fn a_gang_without_districts_dissolves_with_a_cause() {
        let r = rules();
        let mut w = World::new(
            vec![
                gang("a", Personality::Aggressive, 50, 50),
                gang("b", Personality::Cautious, 1, 0),
            ],
            vec![turf(Owner::Gang(0), 2), turf(Owner::Gang(1), 1)],
            line(2),
            1,
        );
        w.step(&r);
        assert!(!w.active[1]);
        assert_eq!(w.held(1), 0);
        assert!(w.events.contains(&Event::Dissolved {
            week: 1,
            gang: 1,
            cause: Cause::NoTerritory,
        }));
    }

    #[test]
    fn same_inputs_same_events() {
        let r = rules();
        let make = || {
            World::new(
                vec![
                    gang("a", Personality::Aggressive, 6, 30),
                    gang("b", Personality::Opportunist, 5, 30),
                ],
                vec![
                    turf(Owner::Gang(0), 2),
                    turf(Owner::Nobody, 3),
                    turf(Owner::Gang(1), 2),
                ],
                line(3),
                7,
            )
        };
        let mut a = make();
        let mut b = make();
        a.run(30, &r);
        b.run(30, &r);
        assert_eq!(a, b);
    }

    #[test]
    fn scenario_rejects_a_district_claimed_twice() {
        let src = r#"(
            seed: 1, weeks: 1, defense_porto: 3, defense_centro: 4, defense_periferia: 2,
            gangs: [(id: "a", name: "A", personality: cautious, strength: 5)],
            starts: [
                (gang: "a", districts: ["banchina_nera"]),
                (gang: "a", districts: ["banchina_nera"]),
            ],
        )"#;
        let s = parse_scenario(src).unwrap();
        let districts =
            crate::world::parse_districts(include_str!("../../assets/data/districts.ron")).unwrap();
        let err = World::from_scenario(&s, &districts).unwrap_err();
        assert!(err.contains("claimed twice"), "{err}");
    }
}

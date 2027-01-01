//! Campaign: the M2 loop that ties world, economy, factions, encounters and dialogue.
//!
//! Pure rules, no Bevy. Every action is a method; player-facing messages go to `log`.

use std::{fmt, path::Path};

use serde::Deserialize;

use crate::dialogue::{Attitude, Dialogue, Node};
use crate::economy::{self, BusinessDef, BusinessKind};
use crate::encounters::{self, Action, Boss, Forces};
use crate::factions::{self, Gang, Reaction};
use crate::world::{
    adjacency, parse_districts, transfer_control, ControlChange, Controller, District,
    DistrictState,
};

/// Folder of the M2 data, relative to the working directory (run from the repo root).
pub const DATA_DIR: &str = "assets/data/m2";

const RESPECT_PER_BUSINESS: u32 = 2;
const RESPECT_PER_CONQUEST: u32 = 5;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct StartingPlayer {
    pub cash: u32,
    pub respect: u32,
    pub men: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Rules {
    pub recruit_cost: u32,
    pub raid_cash: u32,
    pub raid_heat: u32,
    pub heat_decay: u32,
    pub heat_penalty_from: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct DistrictSetup {
    id: String,
    controller: Controller,
    value: u32,
    defense: u32,
}

#[derive(Debug, Clone, Deserialize)]
struct Scenario {
    player: StartingPlayer,
    rules: Rules,
    businesses: Vec<BusinessDef>,
    gangs: Vec<Gang>,
    boss: Boss,
    districts: Vec<DistrictSetup>,
}

#[derive(Debug, Clone)]
pub struct Site {
    pub district: District,
    pub state: DistrictState,
    pub business: Option<BusinessKind>,
}

/// A running boss encounter: first the conversation, then one action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encounter {
    pub site: usize,
    /// Current dialogue node; `None` once the talking is over.
    pub node: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

/// Why an action was refused. `Display` is the message shown to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    GameOver,
    InEncounter,
    NoEncounter,
    NotYours,
    NotReachable,
    Occupied,
    NoCash,
    NoMen,
    NoRespect,
    NotEnemy,
    BossGuarded,
    NotBossTurf,
    StillTalking,
    BadChoice,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::GameOver => "La partita è finita.",
            Refusal::InEncounter => "Prima chiudi lo scontro in corso.",
            Refusal::NoEncounter => "Nessuno scontro in corso.",
            Refusal::NotYours => "Il quartiere non è tuo.",
            Refusal::NotReachable => "Il quartiere non confina con il tuo territorio.",
            Refusal::Occupied => "C'è già un business in questo quartiere.",
            Refusal::NoCash => "Non hai abbastanza denaro.",
            Refusal::NoMen => "Non hai abbastanza uomini liberi.",
            Refusal::NoRespect => "Non hai abbastanza rispetto.",
            Refusal::NotEnemy => "Non è il quartiere di una gang rivale.",
            Refusal::BossGuarded => "Il boss protegge il quartiere: devi affrontarlo.",
            Refusal::NotBossTurf => "Qui non c'è nessun boss da affrontare.",
            Refusal::StillTalking => "Il dialogo non è finito.",
            Refusal::BadChoice => "Scelta non valida.",
        })
    }
}

#[derive(Debug, Clone)]
pub struct Campaign {
    pub sites: Vec<Site>,
    neighbours: Vec<Vec<usize>>,
    pub gangs: Vec<Gang>,
    pub boss: Boss,
    pub boss_defeated: bool,
    pub businesses: Vec<BusinessDef>,
    pub rules: Rules,
    dialogue: Dialogue,
    pub week: u32,
    pub cash: u32,
    pub respect: u32,
    pub heat: u32,
    /// Free men, not garrisoned anywhere.
    pub men: u32,
    pub encounter: Option<Encounter>,
    pub log: Vec<String>,
}

impl Campaign {
    /// Loads city, scenario and dialogue from `dir`.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name)).map_err(|e| format!("cannot read {name}: {e}"))
        };
        Self::from_ron(
            &read("city.ron")?,
            &read("scenario.ron")?,
            &read("boss_dialogue.ron")?,
        )
    }

    pub fn from_ron(city: &str, scenario: &str, dialogue: &str) -> Result<Self, String> {
        let districts = parse_districts(city).map_err(|e| e.to_string())?;
        let s: Scenario =
            ron::from_str(scenario).map_err(|e| format!("scenario parse error: {e}"))?;
        if s.districts.len() != districts.len() {
            return Err("scenario and city list different districts".into());
        }
        if !s.gangs.iter().any(|g| g.id == s.boss.gang) {
            return Err(format!("boss gang not found: {}", s.boss.gang));
        }
        let neighbours = adjacency(&districts);
        let mut sites = Vec::new();
        for district in districts {
            let setup = s
                .districts
                .iter()
                .find(|d| d.id == district.id)
                .ok_or_else(|| format!("district missing from scenario: {}", district.id))?;
            if let Controller::Gang(id) = &setup.controller {
                if !s.gangs.iter().any(|g| &g.id == id) {
                    return Err(format!("unknown gang: {id}"));
                }
            }
            sites.push(Site {
                district,
                state: DistrictState {
                    controller: setup.controller.clone(),
                    value: setup.value,
                    defense: setup.defense,
                },
                business: None,
            });
        }
        Ok(Campaign {
            sites,
            neighbours,
            gangs: s.gangs,
            boss: s.boss,
            boss_defeated: false,
            businesses: s.businesses,
            rules: s.rules,
            dialogue: Dialogue::parse(dialogue)?,
            week: 1,
            cash: s.player.cash,
            respect: s.player.respect,
            heat: 0,
            men: s.player.men,
            encounter: None,
            log: Vec::new(),
        })
    }

    pub fn status(&self) -> Status {
        let mine = self
            .sites
            .iter()
            .filter(|s| s.state.controller == Controller::Player)
            .count();
        if mine == 0 {
            Status::Lost
        } else if mine == self.sites.len() {
            Status::Won
        } else {
            Status::Playing
        }
    }

    pub fn gang(&self, id: &str) -> Option<&Gang> {
        self.gangs.iter().find(|g| g.id == id)
    }

    pub fn business(&self, kind: BusinessKind) -> Option<&BusinessDef> {
        self.businesses.iter().find(|b| b.kind == kind)
    }

    /// Whether `site` is the player's or borders a player district.
    pub fn reachable(&self, site: usize) -> bool {
        let mine = |i: usize| self.sites[i].state.controller == Controller::Player;
        mine(site) || self.neighbours[site].iter().any(|&n| mine(n))
    }

    pub fn attitude(&self) -> Attitude {
        Attitude::from_relation(self.gang(&self.boss.gang).map_or(0, |g| g.relation))
    }

    fn ready(&self) -> Result<(), Refusal> {
        if self.status() != Status::Playing {
            Err(Refusal::GameOver)
        } else if self.encounter.is_some() {
            Err(Refusal::InEncounter)
        } else {
            Ok(())
        }
    }

    fn take(&mut self, site: usize, to: Controller) {
        // `to` is never `Nobody` here, so the transfer cannot fail.
        if let Ok(state) = transfer_control(&self.sites[site].state, to, ControlChange::Conquest) {
            self.sites[site].state = state;
        }
    }

    /// Opens a business. A free neighbouring district becomes the player's; rivals react.
    pub fn open_business(&mut self, site: usize, kind: BusinessKind) -> Result<(), Refusal> {
        self.ready()?;
        if matches!(self.sites[site].state.controller, Controller::Gang(_)) {
            return Err(Refusal::NotYours);
        }
        if !self.reachable(site) {
            return Err(Refusal::NotReachable);
        }
        if self.sites[site].business.is_some() {
            return Err(Refusal::Occupied);
        }
        let def = self.business(kind).ok_or(Refusal::BadChoice)?.clone();
        if self.respect < def.min_respect {
            return Err(Refusal::NoRespect);
        }
        if self.cash < def.setup_cost {
            return Err(Refusal::NoCash);
        }
        if self.men < def.men {
            return Err(Refusal::NoMen);
        }
        self.cash -= def.setup_cost;
        self.men -= def.men;
        self.respect += RESPECT_PER_BUSINESS;
        self.take(site, Controller::Player);
        self.sites[site].state.defense += def.men;
        self.sites[site].business = Some(kind);
        self.log.push(format!(
            "Aperto: {} a {}.",
            def.name, self.sites[site].district.name
        ));
        self.rivals_react(site);
        Ok(())
    }

    /// Every gang holding a district next to `site` reacts once.
    fn rivals_react(&mut self, site: usize) {
        for g in 0..self.gangs.len() {
            if self.sites[site].state.controller != Controller::Player {
                return;
            }
            let turf = Controller::Gang(self.gangs[g].id.clone());
            let next_to: Vec<usize> = self.neighbours[site]
                .iter()
                .copied()
                .filter(|&n| self.sites[n].state.controller == turf)
                .collect();
            if next_to.is_empty() {
                continue;
            }
            let reaction = factions::react(&self.gangs[g], self.sites[site].state.defense);
            let gang = self.gangs[g].name.clone();
            let place = self.sites[site].district.name.clone();
            match reaction {
                Reaction::Attack => {
                    self.take(site, turf);
                    self.sites[site].business = None;
                    self.gangs[g].change_relation(-20);
                    self.log
                        .push(format!("{gang} attacca e si prende {place}."));
                }
                Reaction::Raid => {
                    self.cash = self.cash.saturating_sub(self.rules.raid_cash);
                    self.heat = (self.heat + self.rules.raid_heat).min(economy::MAX_HEAT);
                    self.gangs[g].change_relation(-10);
                    self.log.push(format!("{gang} fa irruzione a {place}."));
                }
                Reaction::Fortify => {
                    for n in next_to {
                        self.sites[n].state.defense += 1;
                    }
                    self.gangs[g].change_relation(-5);
                    self.log
                        .push(format!("{gang} rafforza i confini vicino a {place}."));
                }
            }
        }
    }

    /// Moves one free man into a player district.
    pub fn reinforce(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        if self.sites[site].state.controller != Controller::Player {
            return Err(Refusal::NotYours);
        }
        self.men = self.men.checked_sub(1).ok_or(Refusal::NoMen)?;
        self.sites[site].state.defense += 1;
        Ok(())
    }

    pub fn recruit(&mut self) -> Result<(), Refusal> {
        self.ready()?;
        self.cash = self
            .cash
            .checked_sub(self.rules.recruit_cost)
            .ok_or(Refusal::NoCash)?;
        self.men += 1;
        Ok(())
    }

    /// Territory of a gang that the player can move against.
    fn enemy(&self, site: usize) -> Result<String, Refusal> {
        let Controller::Gang(id) = &self.sites[site].state.controller else {
            return Err(Refusal::NotEnemy);
        };
        if !self.reachable(site) {
            return Err(Refusal::NotReachable);
        }
        Ok(id.clone())
    }

    /// Open assault on a gang district without a boss in the way.
    pub fn attack(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        let id = self.enemy(site)?;
        if id == self.boss.gang && !self.boss_defeated {
            return Err(Refusal::BossGuarded);
        }
        if self.men == 0 {
            return Err(Refusal::NoMen);
        }
        let defense = self.sites[site].state.defense;
        let place = self.sites[site].district.name.clone();
        if self.men > defense {
            self.men -= defense / 2;
            self.take(site, Controller::Player);
            self.respect += RESPECT_PER_CONQUEST;
            if let Some(g) = self.gangs.iter_mut().find(|g| g.id == id) {
                g.strength = g.strength.saturating_sub(1);
                g.change_relation(-30);
            }
            self.log.push(format!("Hai conquistato {place}."));
        } else {
            self.men -= 1;
            self.respect = self.respect.saturating_sub(2);
            self.log.push(format!("Assalto a {place} respinto."));
        }
        Ok(())
    }

    /// Starts the boss encounter on one of the boss gang's districts.
    pub fn challenge_boss(&mut self, site: usize) -> Result<(), Refusal> {
        self.ready()?;
        if self.boss_defeated || self.enemy(site)? != self.boss.gang {
            return Err(Refusal::NotBossTurf);
        }
        let node = self.dialogue.entry(self.attitude()).to_string();
        self.encounter = Some(Encounter {
            site,
            node: Some(node),
        });
        Ok(())
    }

    /// Dialogue node the player is answering, if the conversation is still going.
    pub fn current_node(&self) -> Option<&Node> {
        let id = self.encounter.as_ref()?.node.as_deref()?;
        self.dialogue.node(id)
    }

    /// Answers the current node; the answer moves the relationship with the boss gang.
    pub fn choose(&mut self, index: usize) -> Result<(), Refusal> {
        let choice = self
            .current_node()
            .ok_or(Refusal::NoEncounter)?
            .choices
            .get(index)
            .ok_or(Refusal::BadChoice)?
            .clone();
        if let Some(g) = self.gangs.iter_mut().find(|g| g.id == self.boss.gang) {
            g.change_relation(choice.relation);
        }
        if let Some(e) = self.encounter.as_mut() {
            e.node = choice.next;
        }
        Ok(())
    }

    /// Resolves the encounter. Retreat works at any moment, the rest only after the talk.
    pub fn act(&mut self, action: Action) -> Result<(), Refusal> {
        let encounter = self.encounter.as_ref().ok_or(Refusal::NoEncounter)?;
        if action != Action::Retreat && encounter.node.is_some() {
            return Err(Refusal::StillTalking);
        }
        let site = encounter.site;
        if action == Action::Bribe && self.cash < self.boss.price(self.attitude()) {
            return Err(Refusal::NoCash);
        }
        let forces = Forces {
            respect: self.respect,
            cash: self.cash,
            men: self.men,
        };
        let r = encounters::resolve(action, forces, &self.boss, self.attitude());
        self.cash = self.cash.saturating_sub(r.cash_spent);
        self.men = self.men.saturating_sub(r.men_lost);
        self.respect = self.respect.saturating_sub(r.respect_lost);
        self.encounter = None;

        let place = self.sites[site].district.name.clone();
        let boss = self.boss.name.clone();
        if r.won {
            self.boss_defeated = true;
            self.take(site, Controller::Player);
            self.respect += RESPECT_PER_CONQUEST;
            self.log.push(format!("{boss} cede: {place} ora è tuo."));
        } else if action == Action::Retreat {
            self.log.push(format!("Ti ritiri da {place}."));
        } else {
            self.log.push(format!("{boss} tiene {place}."));
        }
        Ok(())
    }

    /// Collects rent, pays upkeep and updates heat.
    pub fn end_week(&mut self) -> Result<(), Refusal> {
        self.ready()?;
        let open: Vec<(&BusinessDef, u32)> = self
            .sites
            .iter()
            .filter_map(|s| Some((self.business(s.business?)?, s.state.value)))
            .collect();
        let report = economy::settle_week(
            &open,
            self.heat,
            self.rules.heat_decay,
            self.rules.heat_penalty_from,
        );
        self.cash = (self.cash + report.rent).saturating_sub(report.upkeep);
        self.heat = report.heat_after;
        self.log.push(format!(
            "Settimana {}: incassi {}, costi {}, heat {}.",
            self.week, report.rent, report.upkeep, report.heat_after
        ));
        self.week += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CITY: &str = include_str!("../../assets/data/m2/city.ron");
    const SCENARIO: &str = include_str!("../../assets/data/m2/scenario.ron");
    const DIALOGUE: &str = include_str!("../../assets/data/m2/boss_dialogue.ron");

    // Indices follow the order in city.ron.
    const MOLO: usize = 0;
    const PIAZZA: usize = 1;
    const SOTTOPONTE: usize = 3;
    const RIONE: usize = 4;
    const PORTA: usize = 5;

    fn new() -> Campaign {
        Campaign::from_ron(CITY, SCENARIO, DIALOGUE).unwrap()
    }

    fn talk_through(c: &mut Campaign) {
        while c.current_node().is_some() {
            c.choose(0).unwrap();
        }
    }

    #[test]
    fn city_has_six_districts_two_gangs_and_three_businesses() {
        let c = new();
        assert_eq!(c.sites.len(), 6);
        assert_eq!(c.gangs.len(), 2);
        assert_eq!(c.businesses.len(), 3);
        assert_eq!(c.status(), Status::Playing);
    }

    #[test]
    fn full_loop_business_reaction_boss_and_conquest() {
        let mut c = new();
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        // The aggressive gang next door lacks the numbers and raids.
        assert_eq!(c.cash, 300 - 60 - 40);
        assert_eq!(c.gang("lupi").unwrap().relation, -10);
        c.recruit().unwrap();
        c.recruit().unwrap();
        c.challenge_boss(RIONE).unwrap();
        assert_eq!(c.act(Action::Fight), Err(Refusal::StillTalking));
        talk_through(&mut c);
        c.act(Action::Fight).unwrap();
        assert!(c.boss_defeated);
        assert_eq!(c.sites[RIONE].state.controller, Controller::Player);
        assert_eq!(c.men, 5);
    }

    #[test]
    fn cautious_gang_fortifies_first_then_attacks_a_weak_district() {
        let mut c = new();
        let before = c.sites[PIAZZA].state.defense;
        c.open_business(MOLO, BusinessKind::Racket).unwrap();
        assert_eq!(c.sites[PIAZZA].state.defense, before + 1);
        assert_eq!(c.sites[MOLO].state.controller, Controller::Player);
        assert_eq!(c.gang("faro").unwrap().relation, -5);
    }

    #[test]
    fn aggressive_gang_takes_an_undefended_district() {
        let mut c = new();
        c.sites[SOTTOPONTE].state.defense = 1;
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        assert_eq!(
            c.sites[SOTTOPONTE].state.controller,
            Controller::Gang("lupi".into())
        );
        assert_eq!(c.sites[SOTTOPONTE].business, None);
        assert_eq!(c.status(), Status::Lost);
        assert_eq!(c.end_week(), Err(Refusal::GameOver));
    }

    #[test]
    fn business_requirements_are_enforced() {
        let mut c = new();
        assert_eq!(
            c.open_business(SOTTOPONTE, BusinessKind::Drugs),
            Err(Refusal::NoRespect)
        );
        assert_eq!(
            c.open_business(PORTA, BusinessKind::Racket),
            Err(Refusal::NotYours)
        );
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        assert_eq!(
            c.open_business(SOTTOPONTE, BusinessKind::Racket),
            Err(Refusal::Occupied)
        );
        assert_eq!(c.attack(RIONE), Err(Refusal::BossGuarded));
    }

    #[test]
    fn dialogue_entry_follows_the_relationship_and_retreat_is_free_to_call() {
        let mut c = new();
        c.gangs[1].relation = -50;
        c.challenge_boss(RIONE).unwrap();
        assert_eq!(c.current_node().unwrap().id, "ostile");
        assert_eq!(c.end_week(), Err(Refusal::InEncounter));
        c.act(Action::Retreat).unwrap();
        assert_eq!(c.respect, 2);
        assert!(c.encounter.is_none());
    }

    #[test]
    fn week_pays_rent_by_district_value() {
        let mut c = new();
        c.open_business(SOTTOPONTE, BusinessKind::Racket).unwrap();
        let cash = c.cash;
        c.end_week().unwrap();
        // Rent 50 * value 90 = 45, upkeep 5.
        assert_eq!(c.cash, cash + 40);
        assert_eq!(c.heat, 5 + 3);
        assert_eq!(c.week, 2);
    }

    #[test]
    fn assault_needs_more_men_than_the_defense() {
        let mut c = new();
        c.boss_defeated = true;
        c.attack(RIONE).unwrap();
        assert_eq!(c.sites[RIONE].state.controller, Controller::Player);
        assert_eq!(c.men, 7 - 2);
        c.attack(PORTA).unwrap();
        assert_eq!(c.men, 4);
        assert_eq!(
            c.sites[PORTA].state.controller,
            Controller::Gang("lupi".into())
        );
    }
}

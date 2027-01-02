//! Save zone: versioned save and load of the whole campaign state.
//!
//! Pure rules, no Bevy. The format is RON with a top-level `version` field. Only what changes
//! during a game is written; static data (map, business definitions, boss, balance numbers,
//! dialogue) is read again from `assets/data/` on load and the saved state is applied on top.

use std::{
    fmt, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::campaign::{Campaign, Encounter};
use crate::economy::{BusinessKind, Rng};
use crate::encounters::Battle;
use crate::factions::Gang;
use crate::world::{Controller, DistrictState};

/// Format version written by this build.
pub const CURRENT_VERSION: u32 = 2;

/// Default save file, relative to the working directory (`saves/` is in `.gitignore`).
pub const DEFAULT_SAVE_PATH: &str = "saves/campaign.ron";

/// The only boss that existed in version 1 saves.
const V1_BOSS: &str = "vanni";

/// The campaign state in the current format. When the layout changes, freeze a copy of this
/// struct as the reader of the old version and convert it, as [`migrate_v1`] does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignSave {
    pub version: u32,
    pub week: u32,
    pub cash: u32,
    pub dirty: u32,
    pub respect: u32,
    pub heat: u32,
    pub men: u32,
    /// Ids of the bosses already beaten.
    pub defeated_bosses: Vec<String>,
    /// State of the random generator, so a loaded game rolls the same weeks.
    pub rng: u64,
    pub sites: Vec<SiteSave>,
    pub gangs: Vec<Gang>,
    pub encounter: Option<EncounterSave>,
    pub log: Vec<String>,
}

/// Control and business of one district.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteSave {
    pub district: String,
    pub controller: Controller,
    pub value: u32,
    pub defense: u32,
    pub business: Option<BusinessKind>,
}

/// A boss encounter in progress; `node` is the dialogue line waiting for an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterSave {
    pub district: String,
    pub node: Option<String>,
    /// Turn of the fight, from 1.
    pub turn: u32,
}

/// Frozen version 1 layout: one boss and an encounter without turns.
#[derive(Deserialize)]
struct SaveV1 {
    week: u32,
    cash: u32,
    dirty: u32,
    respect: u32,
    heat: u32,
    men: u32,
    boss_defeated: bool,
    rng: u64,
    sites: Vec<SiteSave>,
    gangs: Vec<Gang>,
    encounter: Option<EncounterV1>,
    log: Vec<String>,
}

#[derive(Deserialize)]
struct EncounterV1 {
    district: String,
    node: Option<String>,
}

#[derive(Debug)]
pub enum SaveError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    /// Not a readable save file; the message carries line and column.
    Corrupt(String),
    UnknownVersion(u32),
    NewerVersion {
        found: u32,
        supported: u32,
    },
    /// Well formed, but it does not match the game data.
    Invalid(String),
    /// The game data needed to rebuild the campaign could not be read.
    Data(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Io { path, source } => {
                write!(
                    f,
                    "accesso al salvataggio {} fallito: {source}",
                    path.display()
                )
            }
            SaveError::Corrupt(msg) => {
                write!(f, "file di salvataggio corrotto o illeggibile: {msg}")
            }
            SaveError::UnknownVersion(v) => {
                write!(f, "versione di salvataggio sconosciuta: {v}")
            }
            SaveError::NewerVersion { found, supported } => write!(
                f,
                "salvataggio creato da una versione più recente del gioco (versione {found}, \
                 questa build legge fino alla {supported}): aggiorna il gioco"
            ),
            SaveError::Invalid(msg) => write!(f, "salvataggio non valido: {msg}"),
            SaveError::Data(msg) => write!(f, "dati di gioco non leggibili: {msg}"),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SaveError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Copies the changing state out of a campaign.
pub fn capture(c: &Campaign) -> CampaignSave {
    CampaignSave {
        version: CURRENT_VERSION,
        week: c.week,
        cash: c.cash,
        dirty: c.dirty,
        respect: c.respect,
        heat: c.heat,
        men: c.men,
        defeated_bosses: c
            .foes
            .iter()
            .filter(|f| f.defeated)
            .map(|f| f.boss.id.clone())
            .collect(),
        rng: c.rng.state(),
        sites: c
            .sites
            .iter()
            .map(|s| SiteSave {
                district: s.district.id.clone(),
                controller: s.state.controller.clone(),
                value: s.state.value,
                defense: s.state.defense,
                business: s.business,
            })
            .collect(),
        gangs: c.gangs.clone(),
        encounter: c.encounter.as_ref().map(|e| EncounterSave {
            district: c.sites[e.site].district.id.clone(),
            node: e.node.clone(),
            turn: e.battle.turn,
        }),
        log: c.log.clone(),
    }
}

/// Serializes the campaign in the current format.
pub fn encode(c: &Campaign) -> Result<String, SaveError> {
    ron::ser::to_string_pretty(&capture(c), ron::ser::PrettyConfig::default())
        .map_err(|e| SaveError::Invalid(e.to_string()))
}

/// Parses a save of any supported version into the current format.
pub fn decode(text: &str) -> Result<CampaignSave, SaveError> {
    #[derive(Deserialize)]
    struct Header {
        version: u32,
    }
    let corrupt = |e: ron::de::SpannedError| SaveError::Corrupt(e.to_string());
    let header: Header = ron::from_str(text).map_err(corrupt)?;
    match header.version {
        1 => Ok(migrate_v1(ron::from_str(text).map_err(corrupt)?)),
        2 => ron::from_str(text).map_err(corrupt),
        v if v > CURRENT_VERSION => Err(SaveError::NewerVersion {
            found: v,
            supported: CURRENT_VERSION,
        }),
        v => Err(SaveError::UnknownVersion(v)),
    }
}

/// Version 1 to current: the single boss flag becomes the list of beaten bosses, and a
/// running encounter restarts from its first turn.
fn migrate_v1(old: SaveV1) -> CampaignSave {
    CampaignSave {
        version: CURRENT_VERSION,
        week: old.week,
        cash: old.cash,
        dirty: old.dirty,
        respect: old.respect,
        heat: old.heat,
        men: old.men,
        defeated_bosses: if old.boss_defeated {
            vec![V1_BOSS.to_string()]
        } else {
            Vec::new()
        },
        rng: old.rng,
        sites: old.sites,
        gangs: old.gangs,
        encounter: old.encounter.map(|e| EncounterSave {
            district: e.district,
            node: e.node,
            turn: 1,
        }),
        log: old.log,
    }
}

/// Rebuilds a campaign from save text and the game data in `data_dir`.
pub fn decode_campaign(text: &str, data_dir: &Path) -> Result<Campaign, SaveError> {
    restore(decode(text)?, data_dir)
}

/// Applies a saved state on a new campaign built from the game data.
fn restore(save: CampaignSave, data_dir: &Path) -> Result<Campaign, SaveError> {
    let mut c = Campaign::load(data_dir).map_err(SaveError::Data)?;
    let invalid = |msg: String| Err(SaveError::Invalid(msg));

    if save.gangs.len() != c.gangs.len() || c.gangs.iter().any(|g| !has_gang(&save.gangs, &g.id)) {
        return invalid("le gang non corrispondono ai dati di gioco".into());
    }
    if save.sites.len() != c.sites.len() {
        return invalid("il numero di quartieri non corrisponde alla mappa".into());
    }
    for i in 0..c.sites.len() {
        let id = &c.sites[i].district.id;
        let Some(saved) = save.sites.iter().find(|s| &s.district == id) else {
            return invalid(format!("quartiere mancante: {id}"));
        };
        if let Controller::Gang(gang) = &saved.controller {
            if !has_gang(&save.gangs, gang) {
                return invalid(format!("gang sconosciuta: {gang}"));
            }
        }
        if saved.business.is_some_and(|k| c.business(k).is_none()) {
            return invalid(format!("business sconosciuto nel quartiere {id}"));
        }
        c.sites[i].state = DistrictState {
            controller: saved.controller.clone(),
            value: saved.value,
            defense: saved.defense,
        };
        c.sites[i].business = saved.business;
    }
    for id in &save.defeated_bosses {
        let Some(foe) = c.foes.iter_mut().find(|f| &f.boss.id == id) else {
            return invalid(format!("boss sconosciuto: {id}"));
        };
        foe.defeated = true;
    }
    if let Some(e) = save.encounter {
        let Some(site) = c.sites.iter().position(|s| s.district.id == e.district) else {
            return invalid(format!(
                "scontro in un quartiere sconosciuto: {}",
                e.district
            ));
        };
        let foe = match &c.sites[site].state.controller {
            Controller::Gang(gang) => c.foe_of(gang).filter(|&f| !c.foes[f].defeated),
            _ => None,
        };
        let Some(foe) = foe else {
            return invalid(format!("nessun boss da affrontare in {}", e.district));
        };
        if let Some(node) = &e.node {
            if c.foes[foe].dialogue.node(node).is_none() {
                return invalid(format!("nodo di dialogo sconosciuto: {node}"));
            }
        }
        let mut battle = Battle::new(&c.encounter_rules);
        if e.turn == 0 || e.turn > battle.max_turns {
            return invalid(format!("turno dello scontro fuori limite: {}", e.turn));
        }
        if e.node.is_none() {
            battle
                .finish_talk()
                .map_err(|_| SaveError::Invalid("scontro incoerente".into()))?;
        }
        battle.turn = e.turn;
        c.encounter = Some(Encounter {
            site,
            foe,
            node: e.node,
            battle,
        });
    }
    c.gangs = save.gangs;
    c.week = save.week;
    c.cash = save.cash;
    c.dirty = save.dirty;
    c.respect = save.respect;
    c.heat = save.heat;
    c.men = save.men;
    c.rng = Rng::from_state(save.rng);
    c.log = save.log;
    Ok(c)
}

fn has_gang(gangs: &[Gang], id: &str) -> bool {
    gangs.iter().any(|g| g.id == id)
}

/// Writes the campaign to `path`, creating the folder if needed. The file is written aside and
/// renamed, so a failed write does not destroy the previous save.
pub fn save_to(c: &Campaign, path: &Path) -> Result<(), SaveError> {
    let text = encode(c)?;
    let io_error = |source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(io_error)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(io_error)?;
    std::fs::rename(&tmp, path).map_err(io_error)
}

/// Reads the save at `path` and rebuilds the campaign with the game data in `data_dir`.
pub fn load_from(path: &Path, data_dir: &Path) -> Result<Campaign, SaveError> {
    let text = std::fs::read_to_string(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    decode_campaign(&text, data_dir)
}

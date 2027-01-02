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
use crate::dialogue::Dialogue;
use crate::economy::{BusinessKind, Rng};
use crate::factions::Gang;
use crate::world::{Controller, DistrictState};

/// Format version written by this build.
pub const CURRENT_VERSION: u32 = 1;

/// Default save file, relative to the working directory (`saves/` is in `.gitignore`).
pub const DEFAULT_SAVE_PATH: &str = "saves/campaign.ron";

/// The campaign state in the current format. Version 1 is also the current layout: when the
/// layout changes, freeze a copy of this struct as the version 1 reader and convert it in
/// [`migrate_v1`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignSave {
    pub version: u32,
    pub week: u32,
    pub cash: u32,
    pub dirty: u32,
    pub respect: u32,
    pub heat: u32,
    pub men: u32,
    pub boss_defeated: bool,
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
        boss_defeated: c.boss_defeated,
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
        v if v > CURRENT_VERSION => Err(SaveError::NewerVersion {
            found: v,
            supported: CURRENT_VERSION,
        }),
        v => Err(SaveError::UnknownVersion(v)),
    }
}

/// Version 1 to current: identity, because version 1 is the current layout.
fn migrate_v1(save: CampaignSave) -> CampaignSave {
    save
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
    if let Some(e) = save.encounter {
        let Some(site) = c.sites.iter().position(|s| s.district.id == e.district) else {
            return invalid(format!(
                "scontro in un quartiere sconosciuto: {}",
                e.district
            ));
        };
        if let Some(node) = &e.node {
            let path = data_dir.join("boss_dialogue.ron");
            let src = std::fs::read_to_string(&path)
                .map_err(|err| SaveError::Data(format!("{}: {err}", path.display())))?;
            let dialogue = Dialogue::parse(&src).map_err(SaveError::Data)?;
            if dialogue.node(node).is_none() {
                return invalid(format!("nodo di dialogo sconosciuto: {node}"));
            }
        }
        c.encounter = Some(Encounter { site, node: e.node });
    }
    c.gangs = save.gangs;
    c.week = save.week;
    c.cash = save.cash;
    c.dirty = save.dirty;
    c.respect = save.respect;
    c.heat = save.heat;
    c.men = save.men;
    c.boss_defeated = save.boss_defeated;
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

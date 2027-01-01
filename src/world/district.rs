//! Quartieri: dati statici caricati da `assets/data/districts.ron`.
//!
//! Nessun tipo Bevy qui: la zona `world` si testa senza finestra.
//! Coordinate in tile (griglia da 16 px, docs/02-piano-sviluppo.md §1).

use serde::Deserialize;
use std::{fmt, path::Path};

/// Coordinata di un tile: `(x, y)`, origine in alto a sinistra della mappa.
pub type TilePos = (i32, i32);

/// Tipo di quartiere (docs/05-game-design.md §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DistrictKind {
    Porto,
    Centro,
    Periferia,
}

/// Un quartiere come descritto nel file RON.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct District {
    pub id: String,
    pub name: String,
    pub kind: DistrictKind,
    /// Confine poligonale, in ordine, almeno 3 punti.
    pub polygon: Vec<TilePos>,
    /// Punto di ingresso; deve cadere dentro il poligono.
    pub entry: TilePos,
}

/// Errore di caricamento dei quartieri.
#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    /// Errore di parsing RON: il messaggio riporta il campo mancante o sbagliato e la posizione.
    Parse(ron::de::SpannedError),
    /// Dati sintatticamente validi ma incoerenti (id duplicato, poligono troppo corto, ingresso fuori).
    Invalid(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "lettura del file dei quartieri fallita: {e}"),
            LoadError::Parse(e) => write!(f, "parsing di districts.ron fallito: {e}"),
            LoadError::Invalid(msg) => write!(f, "dati dei quartieri non validi: {msg}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Legge e valida il file dei quartieri.
pub fn load_districts(path: &Path) -> Result<Vec<District>, LoadError> {
    let src = std::fs::read_to_string(path).map_err(LoadError::Io)?;
    parse_districts(&src)
}

/// Parsa e valida il contenuto RON dei quartieri.
pub fn parse_districts(src: &str) -> Result<Vec<District>, LoadError> {
    let districts: Vec<District> = ron::from_str(src).map_err(LoadError::Parse)?;
    validate(&districts)?;
    Ok(districts)
}

fn validate(districts: &[District]) -> Result<(), LoadError> {
    for (i, d) in districts.iter().enumerate() {
        if districts[..i].iter().any(|other| other.id == d.id) {
            return Err(LoadError::Invalid(format!("id duplicato: {}", d.id)));
        }
        if d.polygon.len() < 3 {
            return Err(LoadError::Invalid(format!(
                "{}: il poligono ha {} punti, servono almeno 3",
                d.id,
                d.polygon.len()
            )));
        }
        if !contains_tile(&d.polygon, d.entry) {
            return Err(LoadError::Invalid(format!(
                "{}: il punto di ingresso {:?} non cade dentro il poligono",
                d.id, d.entry
            )));
        }
    }
    Ok(())
}

/// Vero se il centro del tile `tile` cade dentro `polygon` (ray casting).
pub fn contains_tile(polygon: &[TilePos], tile: TilePos) -> bool {
    if polygon.len() < 3 {
        return false;
    }
    let px = f64::from(tile.0) + 0.5;
    let py = f64::from(tile.1) + 0.5;
    let mut inside = false;
    let mut j = polygon.len() - 1;
    for i in 0..polygon.len() {
        let (xi, yi) = (f64::from(polygon[i].0), f64::from(polygon[i].1));
        let (xj, yj) = (f64::from(polygon[j].0), f64::from(polygon[j].1));
        if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Matrice di adiacenza: `result[i]` elenca gli indici dei quartieri che condividono un tratto di confine con `i`.
///
/// Due quartieri sono adiacenti se un lato dell'uno e un lato dell'altro giacciono sulla stessa
/// retta e si sovrappongono per una lunghezza positiva. La relazione è simmetrica per costruzione.
pub fn adjacency(districts: &[District]) -> Vec<Vec<usize>> {
    let mut result = vec![Vec::new(); districts.len()];
    for i in 0..districts.len() {
        for j in 0..districts.len() {
            if i != j && shares_border(&districts[i].polygon, &districts[j].polygon) {
                result[i].push(j);
            }
        }
    }
    result
}

type Segment = (TilePos, TilePos);

fn edges(polygon: &[TilePos]) -> impl Iterator<Item = Segment> + '_ {
    (0..polygon.len()).map(move |i| (polygon[i], polygon[(i + 1) % polygon.len()]))
}

fn shares_border(a: &[TilePos], b: &[TilePos]) -> bool {
    edges(a).any(|s| edges(b).any(|t| overlap_positive(s, t)))
}

/// Vero se i due segmenti sono sulla stessa retta e si sovrappongono per più di un punto.
fn overlap_positive(s: Segment, t: Segment) -> bool {
    let (a, b) = (to_i64(s.0), to_i64(s.1));
    if a == b {
        return false;
    }
    let cross = |p: (i64, i64)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let (tp, tq) = (to_i64(t.0), to_i64(t.1));
    if cross(tp) != 0 || cross(tq) != 0 {
        return false;
    }
    // Retta verticale: confronto sulle y; altrimenti sulle x.
    let (lo_s, hi_s, lo_t, hi_t) = if a.0 == b.0 {
        (a.1.min(b.1), a.1.max(b.1), tp.1.min(tq.1), tp.1.max(tq.1))
    } else {
        (a.0.min(b.0), a.0.max(b.0), tp.0.min(tq.0), tp.0.max(tq.0))
    };
    lo_s.max(lo_t) < hi_s.min(hi_t)
}

fn to_i64(p: TilePos) -> (i64, i64) {
    (i64::from(p.0), i64::from(p.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = include_str!("../../tests/fixtures/districts_valid.ron");
    const MISSING_POLYGON: &str =
        include_str!("../../tests/fixtures/districts_missing_polygon.ron");

    #[test]
    fn valid_file_loads() {
        let ds = parse_districts(VALID).expect("la fixture valida deve caricarsi");
        assert_eq!(ds.len(), 3);
        assert_eq!(ds[0].id, "a");
        assert_eq!(ds[1].kind, DistrictKind::Periferia);
        assert_eq!(ds[2].entry, (45, 45));
    }

    #[test]
    fn missing_field_error_names_the_field() {
        let err = parse_districts(MISSING_POLYGON).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("polygon"),
            "il messaggio deve nominare il campo: {msg}"
        );
    }

    #[test]
    fn duplicate_id_is_rejected() {
        let src = VALID.replace("id: \"b\"", "id: \"a\"");
        let err = parse_districts(&src).unwrap_err();
        assert!(
            matches!(err, LoadError::Invalid(ref m) if m.contains("duplicato")),
            "{err}"
        );
    }

    #[test]
    fn polygon_with_two_points_is_rejected() {
        let src = "[(id: \"a\", name: \"Alfa\", kind: centro, polygon: [(0, 0), (10, 0)], entry: (0, 0))]";
        let err = parse_districts(src).unwrap_err();
        assert!(
            matches!(err, LoadError::Invalid(ref m) if m.contains("almeno 3")),
            "{err}"
        );
    }

    #[test]
    fn entry_outside_polygon_is_rejected() {
        let src = "[(id: \"a\", name: \"Alfa\", kind: centro, polygon: [(0, 0), (10, 0), (10, 10), (0, 10)], entry: (50, 50))]";
        let err = parse_districts(src).unwrap_err();
        assert!(
            matches!(err, LoadError::Invalid(ref m) if m.contains("ingresso")),
            "{err}"
        );
    }

    #[test]
    fn contains_tile_inside_and_outside() {
        let square = [(0, 0), (10, 0), (10, 10), (0, 10)];
        assert!(contains_tile(&square, (0, 0)));
        assert!(contains_tile(&square, (9, 9)));
        assert!(!contains_tile(&square, (10, 5)));
        assert!(!contains_tile(&square, (-1, 5)));
    }

    #[test]
    fn adjacency_of_fixture() {
        let ds = parse_districts(VALID).unwrap();
        assert_eq!(adjacency(&ds), vec![vec![1], vec![0], vec![]]);
    }
}

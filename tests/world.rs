//! Test della zona `world` sui dati reali di `assets/data/districts.ron` (docs/03-test.md §2).
//! Nessun orologio, rete o file fuori dal repo: il file è incluso a compile time.

use std::collections::HashSet;

use black_dominion::world::{adjacency, parse_districts, DistrictKind};

const DATA: &str = include_str!("../assets/data/districts.ron");

fn districts() -> Vec<black_dominion::world::District> {
    parse_districts(DATA).expect("assets/data/districts.ron deve caricarsi e validarsi")
}

#[test]
fn there_are_twenty_districts() {
    assert_eq!(districts().len(), 20);
}

#[test]
fn ids_and_names_are_unique() {
    let ds = districts();
    let ids: HashSet<_> = ds.iter().map(|d| d.id.as_str()).collect();
    let names: HashSet<_> = ds.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(ids.len(), ds.len(), "id duplicati");
    assert_eq!(names.len(), ds.len(), "nomi duplicati");
}

#[test]
fn kind_distribution_matches_the_brief() {
    let ds = districts();
    let count = |k| ds.iter().filter(|d| d.kind == k).count();
    assert_eq!(count(DistrictKind::Porto), 4);
    assert_eq!(count(DistrictKind::Centro), 8);
    assert_eq!(count(DistrictKind::Periferia), 8);
}

#[test]
fn adjacency_is_symmetric() {
    let ds = districts();
    let adj = adjacency(&ds);
    for (i, neighbours) in adj.iter().enumerate() {
        for &j in neighbours {
            assert!(
                adj[j].contains(&i),
                "{} → {} ma non il contrario",
                ds[i].id,
                ds[j].id
            );
        }
    }
}

#[test]
fn no_district_is_isolated() {
    let ds = districts();
    for (d, neighbours) in ds.iter().zip(adjacency(&ds)) {
        assert!(!neighbours.is_empty(), "{} non ha vicini", d.id);
    }
}

#[test]
fn grid_neighbours_are_the_expected_ones() {
    // "vicolo_dei_cento" è in colonna 1, riga 1 della griglia 5x4: vicini a sinistra, destra, sopra, sotto.
    let ds = districts();
    let idx = |id: &str| ds.iter().position(|d| d.id == id).unwrap();
    let adj = adjacency(&ds);
    let mut got: Vec<&str> = adj[idx("vicolo_dei_cento")]
        .iter()
        .map(|&j| ds[j].id.as_str())
        .collect();
    got.sort();
    let mut want = vec![
        "case_rosse",
        "via_dei_cavalli",
        "scalo_salmastro",
        "corso_inchiostro",
    ];
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn every_entry_point_is_inside_its_polygon() {
    use black_dominion::world::contains_tile;
    for d in districts() {
        assert!(
            contains_tile(&d.polygon, d.entry),
            "{}: ingresso fuori dal poligono",
            d.id
        );
    }
}

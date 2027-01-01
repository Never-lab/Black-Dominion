# Dipendenze · Black Dominion

Ogni dipendenza in `Cargo.toml` ha una riga qui (AGENTS.md, regola 7).

| Crate | Versione | Motivo | Licenza | Alternative scartate |
|---|---|---|---|---|
| bevy | 0.20.1 | engine (ADR 0001) | verificata con `cargo deny check` in M0 (licenze ok) | Godot |
| ron | 0.12.3 | formato dei dati di gioco (`assets/data/*.ron`), modificabili senza ricompilare (M1) | MIT OR Apache-2.0 | JSON (scartato: niente commenti, tuple meno leggibili per poligoni e punti di ingresso) |
| serde | 1.0.230 (feature `derive`) | deserializzazione dei tipi di dominio da RON (M1) | MIT OR Apache-2.0 | derive manuale del parsing (scartato: troppo codice per zero vantaggio) |

Verificate con `cargo deny check` in M1 (advisories, bans, licenses, sources: ok).

Non ancora aggiunte (servono nelle milestone indicate, con riga qui al momento dell'aggiunta):
- `bevy_egui` 0.43.2 (egui 0.36): UI, da M1 o M2.

# Dipendenze · Black Dominion

Ogni dipendenza in `Cargo.toml` ha una riga qui (AGENTS.md, regola 7).

| Crate | Versione | Motivo | Licenza | Alternative scartate |
|---|---|---|---|---|
| bevy | 0.20.1 | engine (ADR 0001) | verificata con `cargo deny check` in M0 (licenze ok) | Godot |
| ron | 0.12.3 | formato dei dati di gioco (`assets/data/*.ron`), modificabili senza ricompilare (M1) | MIT OR Apache-2.0 | JSON (scartato: niente commenti, tuple meno leggibili per poligoni e punti di ingresso) |
| serde | 1.0.230 (feature `derive`) | deserializzazione dei tipi di dominio da RON (M1) | MIT OR Apache-2.0 | derive manuale del parsing (scartato: troppo codice per zero vantaggio) |
| bevy_egui | 0.43.2 (egui 0.36) | HUD e dialogue box della vertical slice (M2, ADR 0003); stesso pin di GeoNexus | MIT | Bevy UI (scartato: più codice per pannelli, liste e pulsanti); egui autonomo (scartato: non si integra con Bevy) |

Verificate con `cargo deny check` in M1 (advisories, bans, licenses, sources: ok).

La licenza di `bevy_egui` e delle sue dipendenze si controlla con il job `deny` della CI sul PR di M2.

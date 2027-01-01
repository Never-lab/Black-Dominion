# Dipendenze · Black Dominion

Ogni dipendenza in `Cargo.toml` ha una riga qui (AGENTS.md, regola 7).

| Crate | Versione | Motivo | Licenza | Alternative scartate |
|---|---|---|---|---|
| bevy | 0.20.1 | engine (ADR 0001) | verificata con `cargo deny check` in M0 (licenze ok) | Godot |

Non ancora aggiunte (servono nelle milestone indicate, con riga qui al momento dell'aggiunta):
- `bevy_egui` 0.43.2 (egui 0.36): UI, da M1 o M2.
- `ron` e `serde`: dati di gioco in RON, da M1.

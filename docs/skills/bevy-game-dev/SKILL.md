---
name: bevy-game-dev
description: "Build, test and navigate the Black Dominion Rust game (Bevy 0.20.1 + bevy_egui 0.43.2). Use when changing anything under src/, Cargo.toml or the game architecture."
---

# Sviluppo Black Dominion (Bevy)

## Quando usarla

Qualsiasi modifica a `src/`, `Cargo.toml`, `rust-toolchain.toml`.

## Checklist

1. Leggi `AGENTS.md` e `docs/ROADMAP.md` (milestone attiva).
2. Individua la zona (`world`, `economy`, `factions`, `encounters`, `dialogue`, `save`, `render`, `ui`) in `docs/02-piano-sviluppo.md` §2.
3. La logica non importa Bevy rendering: se serve, passa da eventi o dati.
4. Modifica minima. Niente refactor fuori perimetro.
5. Gate locali da root del repo:
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test` (durante lo sviluppo: `cargo test <modulo>`)
6. Se tocchi dipendenze: `cargo deny check` e riga in `docs/DEPENDENCIES.md`.
7. Aggiorna `docs/ROADMAP.md` se cambia lo stato.

## Trappole

- Bevy 0.20.1 ↔ bevy_egui 0.43.2 ↔ egui 0.36: non aggiornare uno senza gli altri.
- Niente materiali o mesh creati a ogni frame.
- Texture pixel art: filtro nearest, mai linear.
- Dati di gioco da RON in `assets/data/`, non hardcoded.
- Ogni asset grafico passa da `artcraft-assets` e dal registro.

## Comandi utili

```powershell
cargo check
cargo test <filtro> -- --nocapture
cargo run
cargo run --features dev   # dynamic linking, rebuild più rapidi (da definire in M0)
```

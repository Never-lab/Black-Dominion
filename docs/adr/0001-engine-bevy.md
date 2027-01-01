# ADR 0001 · Engine: Rust + Bevy

Stato: accettata.

## Contesto

Nicholas ha già un motore in Rust + Bevy 0.20.1 in GeoNexus, con CI, toolchain pinnata e workflow di test consolidati.

## Decisione

Usare Rust + Bevy 0.20.1 con bevy_egui 0.43.2 (egui 0.36), gli stessi pin di GeoNexus.

## Conseguenze

- Riuso di CI, deny.toml e pattern di test.
- Nessun supporto nativo per pixel art nel motore: si gestisce con texture nearest e tile map propria.
- Il catalogo di skill offre solo skill per Godot: le skill di progetto coprono il gap.
- Bevy e bevy_egui si aggiornano insieme.

## Alternative scartate

- **Godot** (plugin disponibili nel catalogo): più rapido per la pixel art, ma porta un secondo stack da mantenere e non riusa la CI di GeoNexus.

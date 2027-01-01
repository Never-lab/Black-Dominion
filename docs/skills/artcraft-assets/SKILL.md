---
name: artcraft-assets
description: "Create, edit and register pixel art assets for Black Dominion using the ArtCraft suite only. Use when producing, editing or importing any graphic asset."
---

# Asset Black Dominion (ArtCraft)

## Quando usarla

Creazione, modifica o importazione di qualsiasi asset grafico.

## Regole

1. Tutti gli asset passano dalla suite ArtCraft (vedi `docs/04-asset-artcraft.md` §3). Se lo spike in M0 ha scelto il flusso "ArtCraft + editor a griglia", segui la parte scritta in `docs/adr/0002-asset-artcraft.md`.
2. Nessun asset fuori dal flusso, nessuna persona reale, nessun marchio o logo reale, nessun testo incorporato nell'immagine.
3. Palette fissa da `assets/palette.ron`.
4. Risoluzioni: tile 16 px, quartiere 96 px, boss 128–192 px, icone business 16 px.
5. Nome: `<categoria>_<nome>_<variante>_<frame>.png`.
6. Salva il prompt o i parametri in un `.md` con lo stesso nome.
7. Registra ogni asset finale in `docs/asset-register.md` (file, origine, data, licenza, note).

## Checklist

1. Genera o disegna il concept in ArtCraft (non è un asset finale).
2. Riduci alla palette fissa e verifica la griglia pixel.
3. Esporta PNG a risoluzione esatta, senza interpolazione.
4. Importa in Bevy con filtro nearest.
5. Compila il registro.
6. Se un asset non rispetta una regola, segnalalo e non entra nel repo.

## Stato da dichiarare

Riporta quali asset hai creato, in quale flusso, e quali verifiche hai fatto (griglia, palette, export, registro). Nicholas verifica a vista.

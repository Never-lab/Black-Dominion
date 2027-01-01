---
name: game-design-check
description: "Check that a change to Black Dominion economy, business, gangs, bosses, heat or dialogue matches docs/05-game-design.md and has tests. Use before adding or tuning game rules."
---

# Verifica design Black Dominion

## Quando usarla

Modifica di bilanciamento, business, gang, boss, heat, eventi o dialoghi.

## Checklist

1. Leggi `docs/05-game-design.md` (loop, risorse, business, heat, gang, boss).
2. La regola nuova è coerente con le risorse esistenti (sporco, pulito, uomini, rispetto, heat)? Se no, proponi la modifica al documento prima del codice.
3. I valori numerici stanno in `assets/data/*.ron`, non nel codice.
4. Esiste un test che fissa il comportamento (`game-testing`).
5. Se il cambiamento tocca più di una zona, elenca le zone coinvolte in `docs/02-piano-sviluppo.md` §2.
6. Se esistono playtest in `docs/playtest/`, leggili prima di cambiare bilanciamento.

## Regole di sicurezza del design

- Nessun contenuto esplicito o violenza grafica di dettaglio (vedi `05-game-design.md` §9).
- Nessuna persona reale o organizzazione reale come personaggio; le famiglie e i boss sono fittizi.

## Stato da dichiarare

Riporta quali regole hai cambiato, con quale test, e se hai aggiornato `05-game-design.md`.

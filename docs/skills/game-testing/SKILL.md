---
name: game-testing
description: "Write and run tests for Black Dominion game rules, per zone, with local fast checks and full CI gates. Use when adding or changing game rules, tests, or the CI workflow."
---

# Test Black Dominion

## Quando usarla

Aggiunta o modifica di regole di gioco, test, CI.

## Livelli (vedi `docs/03-test.md`)

- L0 mirato: `cargo test <modulo> -- --nocapture`
- L1 pre-push: fmt, clippy -D warnings, test completo
- L2 CI: gate, deny, build release, validatore agent-assets
- L4 lungo: `#[ignore]`, solo su richiesta o prima di M4/M8
- L5 umano: solo Nicholas chiude una milestone

## Regole

1. Un test per ogni regola nuova; un test di regressione per ogni bug corretto.
2. Seed fisso nelle simulazioni; nessun orologio, rete o file esterno.
3. Fixture piccole in `tests/fixtures/`.
4. Ogni test asserisce un risultato concreto.
5. Test lenti con `#[ignore]`, non in L1.

## Checklist

1. Individua la zona e il tipo di test in `docs/03-test.md` §2.
2. Scrivi il test prima o insieme alla regola.
3. Esegui L0 e riporta il comando e l'esito.
4. Prima del push esegui L1.
5. Se cambi la CI, controlla che i path filter e i timeout restino coerenti con `03-test.md` §4.

## Stato da dichiarare

Riporta sempre: comando eseguito, esito, test saltati (`skipped: <test>, add when <condizione>`). Il verde non equivale a "testato nel gioco".

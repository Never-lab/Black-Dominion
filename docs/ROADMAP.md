# Roadmap · Black Dominion

Stato delle milestone. Aggiorna questa tabella quando cambia lo stato (AGENTS.md, regola 9). Solo Nicholas dichiara "fatto".

| Milestone | Contenuto | Taglia | Stato |
|---|---|---|---|
| M0 · Fondazioni | repo, CI, finestra, spike ArtCraft | S | codice e gate locali ok (fmt, clippy, test, release, deny); CI GitHub non ancora eseguita (nessun push); spike ArtCraft e verifica manuale della finestra aperti. Branch `m0/fondazioni`, non committato |
| M1 · Mappa e quartieri | tile map, 20 quartieri, test world | M | codice e gate locali ok (fmt, clippy, test, deny, build --locked); issue #7–#12 implementate nel branch, non ancora chiuse su GitHub; verifica manuale #13 aperta per Nicholas (`docs/playtest/M1-verifica-manuale.md`). Non dichiarata fatta |
| M2 · Vertical slice | 1 città, 2 gang, 1 boss, 3 business | L | issue #14–#20 chiuse (PR #49); CI su `main` verde; playtest #21 aperto per Nicholas (`docs/playtest/M2.md`). Non dichiarata fatta |
| M3 · Economia e heat | business, heat, riciclaggio | M | codice e test mirati in locale, issue #22–#25; bilanciamento in `assets/data/m2/scenario.ron` e sessione di 30 minuti aperti per Nicholas. Non dichiarata fatta |
| M4 · Fazioni AI | personalità, espansione, guerre | L | codice e test mirati in locale (`cargo test factions`, `--test factions`, `campaign`), issue #26–#28; regole in `src/factions/`, numeri in `assets/data/m2/factions*.ron`; su branch `m4-fazioni-ai`, non pushato. Bilanciamento da rivedere a mano (due gang sciolte nella simulazione di 100 settimane). Non dichiarata fatta |
| M5 · Scontri JRPG | 2 boss, dialogue box, sprite animati | L | codice e test mirati in locale, issue #29–#32; scontro a turni in `src/encounters/`, boss e numeri in `assets/data/m5/`; grafica ancora PLACEHOLDER; verifica manuale aperta per Nicholas (`docs/playtest/M5.md`). Non dichiarata fatta |
| M6 · Salvataggi e profondità | save versionato, 3 città, 6 boss | M | salvataggio versionato (issue #33): zona `src/save/` e test in `tests/save.rs`, nel gioco F5 salva e F9 carica; 3 città e 6 boss da fare. Verifica manuale aperta per Nicholas (`docs/playtest/M6.md`). Non dichiarata fatta |
| M7 · Audio, UI, tutorial | audio, UI definitiva, tutorial | M | — |
| M8 · Build e distribuzione | release GitHub open source (eseguibile scaricabile) | M | — |
| M9 · Release candidate | bilanciamento, note di rilascio | S | — |

Dettagli e criteri "Done when": `docs/02-piano-sviluppo.md` §3.

# 02 · Piano di sviluppo

Stato: piano v3 (revisionato con Forge Loop, vedi §8). Ogni milestone è "fatta" solo quando Nicholas lo dichiara dopo verifica manuale.

Taglie: **S** = poche sessioni, **M** = settimane di lavoro part-time, **L** = più cicli. Le stime sono relative: la durata reale si decide con Nicholas in base al tempo disponibile.

## 1. Stack e convenzioni

- Engine: Rust + Bevy 0.20.1, bevy_egui 0.43.2 (stessi pin di GeoNexus). ADR: `docs/adr/0001-engine-bevy.md`.
- Crate unico con moduli per zona (vedi §2). Si separa in crate solo se un modulo diventa riusabile.
- Risoluzione di riferimento: finestra 1280x720, griglia tile 16 px per la mappa, sprite boss a 128–192 px con palette ricca e non 4-bit.
- Dati di gioco in RON (`assets/data/`): quartieri, gang, business, boss, dialoghi. Modificabili senza ricompilare.
- Salvataggi: RON versionato con campo `version` e migrazione esplicita.

## 2. Zone del codice

| Zona | Responsabilità | Dipende da |
|---|---|---|
| `world` | quartieri, adiacenza, confini, griglia | nulla |
| `economy` | business, entrate, costi, heat | `world` |
| `factions` | gang, personalità, espansione, guerre | `world`, `economy` |
| `encounters` | stato dello scontro con un boss, turni | `factions` |
| `dialogue` | parser dei dialoghi, scelte, conseguenze | nulla |
| `save` | serializzazione versionata | tutte le zone di stato |
| `render` | sprite, tile, camera, animazioni | solo lettura dello stato |
| `ui` | HUD, menu, dialogue box (egui) | solo lettura dello stato + eventi |

Regola: le zone sopra "render" e "ui" non importano Bevy rendering. Così la logica si testa senza finestra.

## 3. Milestone

### M0 · Fondazioni · S
- Repo, `Cargo.toml`, `rust-toolchain.toml` (1.99.1), `.gitignore`, `deny.toml`.
- Struttura docs (questo piano, test, asset, design, skill, ADR).
- CI: `native.yml` equivalente (fmt, clippy -D warnings, test, release build --locked, deny, validatore agent-assets). Dettagli in `03-test.md`.
- Finestra Bevy vuota con camera e loop di gioco.
- **Spike asset ArtCraft** (vedi `04-asset-artcraft.md` §5): esito registrato in `docs/adr/0002-asset-artcraft.md`.
- **Done when:** CI verde su PR; Nicholas apre la finestra e la chiude; ADR 0002 compilato con l'esito dello spike.

### M1 · Mappa e quartieri · M
- Tile map 16 px, camera top-down con zoom e pan.
- 20 quartieri di prova da `assets/data/districts.ron`, con nome, confine poligonale e punto di ingresso.
- Stato del quartiere: controllato da chi, valore, livello di difesa.
- Test `world`: adiacenza simmetrica, nessun quartiere isolato, conteggi coerenti con i dati.
- **Done when:** Nicholas naviga la mappa senza problemi di camera; test `world` verdi.

### M2 · Vertical slice · L
Contenuto minimo, ciclo completo:
- 1 città (6 quartieri), 2 gang rivali (una prudente, una aggressiva), 1 boss, 3 business (racket, bisca, spaccio).
- Ciclo: scegli un quartiere → assegna un business → la gang rivale reagisce → scontro con il boss → conquista del quartiere.
- HUD minimo, dialogue box con 1 dialogo completo.
- **Done when:** Nicholas gioca 30 minuti e scrive nel file `docs/playtest/M2.md` se diverte, cosa annoia, cosa rompe. Questa è la decisione di proseguire o cambiare direzione.

### M3 · Economia e heat · M
- Business con rendita settimanale, costo, rischio di raid, heat generato.
- Heat: attenzione della polizia; sopra soglia, raid e perdita di quartieri.
- Denaro sporco e pulito (riciclaggio come business separato).
- Bilanciamento iniziale in RON con scenari di test.
- Test `economy`: formule, soglie heat, scenari fissi di 52 settimane con esito atteso.
- **Done when:** test verdi; sessione di 30 minuti senza economia che si blocca (nessun business sempre in perdita o sempre in attivo).

### M4 · Fazioni AI · L
- Personalità gang (prudente, aggressiva, diplomatica, opportunista) con obiettivi e budget.
- Espansione: sceglie quartieri vicini; guerra quando il rapporto di forza è favorevole; alleanze temporanee.
- Simulazione con seed: 100 settimane producono esiti plausibili.
- Test `factions`: regole di espansione, nessuna gang che sparisce senza causa, determinismo con stesso seed.
- **Done when:** simulazione di 100 settimane con 4 gang produce almeno un cambio di controllo per gang; test deterministici verdi.

### M5 · Scontri con i boss (JRPG) · L
- Schermata di scontro a turni: Intimida, Corrompi, Combatti, Ritirata. Ogni azione ha costo e probabilità.
- Sprite boss animati (idle 4 frame, colpo, sconfitta), ritratto nella dialogue box.
- Dialogue box con scrittura a caratteri e scelte che cambiano relazioni.
- 2 boss completi con dialoghi.
- Test `encounters`: transizioni di stato, fine scontro valida, ritirata sempre disponibile. Test `dialogue`: parsing dei file, scelte senza rami morti.
- **Done when:** Nicholas completa uno scontro per ciascun boss; test verdi.

### M6 · Salvataggi e profondità · M
- Salvataggio/caricamento versionato con migrazione della versione 1.
- 3 città, 6 boss, 10 tipi di business.
- Test `save`: round trip su stati completi; migrazione da versione precedente.
- **Done when:** partita salvata a metà e ricaricata dà lo stesso stato (test); Nicholas conferma il salvataggio a mano.

### M7 · Audio, UI definitiva, tutorial · M
- Audio: musica per città, effetti per azioni, volume in impostazioni.
- UI: schermate definitive, tema coerente, controlli da tastiera e gamepad.
- Tutorial: le prime 2 settimane di gioco guidate.
- **Done when:** Nicholas conferma la UI su risoluzione 1280x720 e 1920x1080.

### M8 · Build e distribuzione · M
- Build Windows in release; artefatto su GitHub Actions; release GitHub con eseguibile scaricabile.
- Gioco open source distribuito solo tramite il repo GitHub (download, bug report, contributi). Nessuna pubblicazione a pagamento, nessun Steam, nessun itch.io.
- **Done when:** build scaricabile e installabile su una macchina pulita, verificata da Nicholas.

### M9 · Release candidate · S
- Bilanciamento finale, correzioni dei bug segnalati in M7–M8, note di rilascio.
- **Done when:** Nicholas dichiara la release candidate.

## 4. Rischi e contromisure

| Rischio | Contromisura |
|---|---|
| Scope creep (tre generi insieme) | M2 prima di tutto; ogni milestone produce qualcosa di giocabile |
| Pixel art lenta | palette fissa, riuso di parti, placeholder in M0–M2 |
| Pixel art non ottenibile con ArtCraft | spike in M0; se fallisce, decisione scritta in ADR 0002 prima di M2 |
| Economia sbilanciata | dati in RON, scenari di test, playtest in M2 e M3 |
| Abbandono (side project) | milestone piccole; tutto tracciato in ROADMAP |
| Licenze asset (output AI) | registro asset con licenza e origine; nessun asset senza voce |

## 5. Prossimi passi concreti (alla creazione del repo)

1. Creare il repo GitHub e copiare la documentazione.
2. Aprire le issue di M0 e M1 con il riferimento al documento.
3. Eseguire lo spike ArtCraft su 3 sprite di prova (un quartiere, un boss, un'icona business).
4. Definire con Nicholas palette e stile di riferimento (un boss, un quartiere).

## 6. Decisioni aperte (non bloccano M0)

- Tempo settimanale disponibile (cambia la durata delle milestone).
- Licenza open source del gioco: da scegliere con Nicholas prima di M8 (nel repo non c'è ancora un file LICENSE). Nessuna distribuzione commerciale prevista.
- Chi disegna gli sprite: Nicholas, un artista esterno o solo AI sotto controllo ArtCraft.

## 7. Definizione di "fatto"

Una milestone è fatta quando:
1. il CI GitHub è verde sul commit di riferimento;
2. i test della zona toccata sono verdi in locale;
3. Nicholas ha verificato a mano il "Done when";
4. ROADMAP è aggiornato.

Solo il punto 3 può chiudere la milestone.

## 8. Revisione (Forge Loop)

Rubrica: corretto, completo, chiaro, coerente, testato (20 punti ciascuno). Auto-valutazione finale: **93/100**, su più passaggi di revisione sul piano (criteri "Done when", test per zona, contenuti di M2–M6, heat e salvataggi, collegamento ad ArtCraft).

Problemi aperti, non risolvibili da documentazione:
- esito dello spike ArtCraft sulla pixel art con palette fissa (M0);
- licenza degli output di ArtCraft: le fonti trovate non concordano (MIT/Apache contro "Other"), va letto il file LICENSE del repo.

## 9. Playtest e feedback

Ogni playtest di Nicholas va in `docs/playtest/<milestone>.md` con: durata, cosa diverte, cosa annoia, bug, decisione. Gli agenti leggono questi file prima di cambiare il bilanciamento.

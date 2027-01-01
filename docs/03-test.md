# 03 · Strategia di test

Obiettivo: feedback veloce mentre si sviluppa, copertura completa in CI. Stessa logica di GeoNexus (`native.yml`, `native-release.yml`), adattata al crate unico.

## 1. Livelli

| Livello | Dove | Cosa | Quando | Tempo target |
|---|---|---|---|---|
| **L0 · mirato** | locale | `cargo test <modulo> -- --nocapture` sulla zona toccata | ad ogni modifica | < 10 s |
| **L1 · pre-push** | locale | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` completo (unit + integrazione veloce) | prima di ogni push | < 2 min |
| **L2 · CI PR/main** | GitHub Actions `ci.yml` | fmt, clippy, test, `cargo build --release --locked`, `cargo deny check`, validatore agent-assets | su PR e push su main (con path filter) | ~10–15 min con cache |
| **L3 · tag** | GitHub Actions `release.yml` | gate di L2, build, pubblicazione artefatto | solo su tag `v*` | — |
| **L4 · lungo** | locale o `workflow_dispatch` | test marcati `#[ignore]`: simulazioni di 1000 settimane, stress economia | prima di M4, M8 e su richiesta | libero |
| **L5 · umano** | Nicholas | verifica manuale del "Done when" e playtest | a fine milestone | — |

Regola: L0 durante lo sviluppo, L1 prima del push, L2 è la prova di merge. L5 è l'unico che chiude una milestone.

## 2. Test per zona

| Zona | Tipo di test | Esempio |
|---|---|---|
| `world` | unit | adiacenza simmetrica; nessun quartiere isolato |
| `economy` | unit + scenario fisso | formule rendita/costo; 52 settimane con esito atteso |
| `factions` | simulazione con seed | stesso seed → stesso esito; 100 settimane senza gang sparite |
| `encounters` | macchina a stati | ritirata sempre disponibile; fine scontro valida |
| `dialogue` | parsing e grafo | nessun ramo morto; ogni file dialogo parsa |
| `save` | round trip | stato completo → file → stato identico; migrazione v1 |
| `render` / `ui` | smoke | la scena si costruisce senza panic; asset caricati |
| visivo | manuale (L5) | screenshot di riferimento confrontati da Nicholas |

## 3. Regole

1. Seed fisso in ogni test di simulazione.
2. Nessun test legge l'orologio di sistema, la rete o file fuori dal repo.
3. Fixture piccole in `tests/fixtures/`; niente asset grafici pesanti nei test.
4. Un test per ogni regola di gioco nuova; un test di regressione per ogni bug corretto.
5. I test lenti vanno con `#[ignore]` e girano in L4, non in L1.
6. Nessun test "verde" che non asserisce nulla: ogni test ha almeno una asserzione sul risultato.

## 4. Configurazione CI (da creare in M0)

Jobs di `ci.yml`, sul modello di GeoNexus:
- **gate** (windows-latest): checkout, toolchain 1.99.1 con rustfmt e clippy, sccache, lld-link se disponibile, `Swatinem/rust-cache`, poi `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- **deny** (ubuntu-latest): `EmbarkStudios/cargo-deny-action@v2`.
- **build** (windows-latest, dopo gate e deny): `cargo build --release --locked`, controllo che l'eseguibile esista e sia di dimensione plausibile, upload artefatto con retention 14 giorni.
- **agent-assets** (ubuntu-latest): validatore che controlla skill e regole in `docs/skills/`.

Efficienza:
- `concurrency` con `cancel-in-progress: true` su PR, `false` su tag.
- `paths` su `src/**`, `assets/**`, `Cargo.*`, `rust-toolchain.toml`, `deny.toml`, `docs/skills/**`, `docs/**` (solo per il validatore).
- timeout espliciti (30 min gate/build, 10 min deny).

## 5. Dipendenze

- `deny.toml` con licenze ammesse e `all-features = false`, come GeoNexus.
- Ogni nuova dipendenza: riga in `docs/DEPENDENCIES.md` e `cargo deny check` verde.
- Bevy e bevy_egui si aggiornano insieme, mai separatamente.

## 6. Definizione di "verde"

Una modifica è pronta quando L1 è passato in locale e L2 è verde sul PR. Il verde non equivale a "testato nel gioco": serve L5 per la milestone.

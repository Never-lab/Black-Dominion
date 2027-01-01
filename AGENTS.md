# AGENTS.md — Black Dominion (regole sempre attive)

Valide per ogni agente (Claude, Codex, OpenCode, altri). In caso di conflitto con le regole personali globali, vince questo file per il lavoro su questo repo. Documentazione dettagliata: `docs/`.

## Progetto

**Black Dominion** è un gioco 2D pixel art in visuale dall'alto: il giocatore gestisce un'organizzazione criminale, parte da un punto della mappa, conquista quartieri, gestisce business legali e illegali (racket, bische, spaccio, ecc.), affronta gang rivali e boss con scontri in stile JRPG (sprite animati e dialogue box).

- Engine: **Rust + Bevy 0.20.1**, UI con `bevy_egui` 0.43.2 (egui 0.36). Stesso stack di GeoNexus: non aggiornare una di queste versioni senza le altre.
- Toolchain: pinnata in `rust-toolchain.toml` alla stessa versione usata da GeoNexus (1.99.1). Mai `@stable` in CI.
- Asset grafici: **solo tramite la suite ArtCraft** (vedi `docs/04-asset-artcraft.md`).
- Test: locali veloci + CI GitHub completa (vedi `docs/03-test.md`).

## Regole non negoziabili (MUST / MUST NOT)

1. **MUST** tenere la logica di gioco (`world`, `economy`, `factions`, `encounters`, `dialogue`, `save`) indipendente dal rendering. Il rendering non contiene regole di gioco.
2. **MUST** eseguire e riportare i gate prima di dire che una modifica è pronta:
   - locale: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (o il filtro del modulo toccato durante lo sviluppo);
   - per dipendenze o config: anche `cargo deny check`.
3. **MUST** aggiungere un test per ogni regola di gioco nuova o modificata (economia, conquista, scontri, dialoghi, salvataggi).
4. **MUST** usare seed fissi nei test di simulazione. Nessun test legge orologio reale, rete o file fuori dal repo.
5. **MUST** mettere ogni asset grafico nel flusso ArtCraft e registrarlo in `docs/04-asset-artcraft.md` (sezione "Registro asset") con origine, licenza e data.
6. **MUST NOT** inserire asset grafici generati o scaricati fuori dal flusso ArtCraft, né immagini di persone reali, marchi o loghi reali.
7. **MUST NOT** aggiungere dipendenze a `Cargo.toml` senza una riga in `docs/DEPENDENCIES.md` (motivo, licenza, alternativa scartata) e senza `cargo deny check` verde.
8. **MUST NOT** fare commit, push, PR, tag o release senza richiesta esplicita di Nicholas.
9. **MUST** aggiornare `docs/ROADMAP.md` quando cambia lo stato di una milestone.
10. **MUST NOT** dichiarare "fatto" una milestone: solo Nicholas può farlo, dopo verifica manuale (gate umano). Il CI verde non equivale a "testato".
11. Lingua: documentazione e messaggi in italiano; codice, commenti nel codice, commit e PR in inglese.

## Come lavorare (workflow per agenti)

1. Leggi `AGENTS.md`, poi `docs/ROADMAP.md` per la milestone attiva.
2. Per il design leggi `docs/05-game-design.md`; per i test leggi `docs/03-test.md`.
3. Usa le skill in `docs/skills/` (elenco e regole di attivazione in `docs/06-skill-agenti.md`).
4. Modifica minima e mirata. Niente refactor fuori dal perimetro della task.
5. Prima di dire "pronto": esegui i gate, riporta il comando e l'esito reale. Se hai saltato un gate, scrivi `skipped: <gate>, add when <condizione>`.
6. Aggiorna `docs/ROADMAP.md` e, se hai preso una decisione non ovvia, crea un ADR in `docs/adr/`.

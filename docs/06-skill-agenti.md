# 06 · Skill per gli agenti

Le skill sono in due gruppi: **di progetto** (in `docs/skills/`, scritte per questo repo) e **generiche** (già disponibili, da usare quando servono).

## 1. Skill di progetto (bozze in `docs/skills/`)

| Skill | Quando si attiva | Contenuto |
|---|---|---|
| `bevy-game-dev` | qualsiasi modifica a `src/` | stack, moduli, trappole Bevy/egui, gate |
| `game-testing` | aggiunta o modifica di regole di gioco, test, CI | livelli L0–L5, test per zona, regole |
| `artcraft-assets` | creazione o modifica di asset grafici | flusso ArtCraft, convenzioni nomi, registro |
| `game-design-check` | modifica a bilanciamento, business, gang, boss | regole di design, verifica coerenza con `05-game-design.md` |

## 2. Skill generiche disponibili

| Skill / plugin | Uso in questo progetto |
|---|---|
| `make-plan` → `do` | piani di milestone eseguiti per fasi |
| `karpathy-guidelines` | modifiche chirurgiche e criteri di successo verificabili |
| `ponytail` / `ponytail-review` | controllo over-engineering |
| `verification-before-completion` (superpowers) | prima di dire "pronto" |
| `design-is` | revisione del design UI |
| `unslop` | pulizia della UI quando sembra generata |
| Plugin "2D Game Design" / "Pixel Art Game Design" (Pagespool) | riferimenti di design 2D; **motore Godot**, quindi solo come riferimento, non per il codice |
| Plugin "Microsprite" / "SpriteCook" | supporto agli asset, da valutare nello spike ArtCraft |

Nota: il catalogo non ha una skill "Bevy" o "Rust game dev" generica: per quello servono le skill di progetto.

## 3. Regole di attivazione

1. Prima di una modifica a `src/`: leggere `bevy-game-dev` e `AGENTS.md`.
2. Prima di aggiungere una regola di gioco: leggere `game-design-check` e `05-game-design.md`; poi `game-testing` per scrivere il test.
3. Prima di un asset: `artcraft-assets`.
4. Prima di dire "pronto": `verification-before-completion`, poi i gate di L1.

## 4. Manutenzione

- Ogni skill di progetto ha una riga in `docs/skills/INDEX.md` (da creare con la prima skill completa).
- Quando una regola cambia, la skill si aggiorna nello stesso commit.
- Un validatore in CI (L2) controlla frontmatter e link delle skill.

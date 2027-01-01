# Indice delle skill di progetto

Le skill di progetto sono in `docs/skills/<nome>/SKILL.md`. Il validatore `scripts/validate-agent-assets.py` gira in CI (job `agent-assets`) e controlla frontmatter e nome.

| Skill | Quando si attiva | Documento di riferimento |
|---|---|---|
| [bevy-game-dev](bevy-game-dev/SKILL.md) | modifiche a `src/`, `Cargo.toml`, architettura | [02-piano-sviluppo.md](../02-piano-sviluppo.md) §1–2 |
| [game-testing](game-testing/SKILL.md) | regole di gioco, test, CI | [03-test.md](../03-test.md) |
| [artcraft-assets](artcraft-assets/SKILL.md) | creazione o modifica di asset grafici | [04-asset-artcraft.md](../04-asset-artcraft.md) |
| [game-design-check](game-design-check/SKILL.md) | bilanciamento, business, gang, boss, heat | [05-game-design.md](../05-game-design.md) |

Le regole di attivazione e le skill generiche da usare insieme sono in [06-skill-agenti.md](../06-skill-agenti.md).

Aggiungere una skill: creare la cartella con `SKILL.md`, frontmatter con `name` uguale alla cartella e `description` non vuota, poi aggiungere una riga qui.

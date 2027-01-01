# Registro asset · Black Dominion

Ogni asset grafico finale ha una riga qui. Un asset senza riga non entra nel repo (AGENTS.md, regola 5). Riferimento: [04-asset-artcraft.md](04-asset-artcraft.md) §6.

## Regole di compilazione

- **File**: percorso nel repo, secondo la convenzione `<categoria>_<nome>_<variante>_<frame>.png`.
- **Origine**: suite e strumento usati (es. ArtCraft studio, PhotoCraft), versione o data.
- **Prompt o parametri**: file `.md` con lo stesso nome dell'asset, accanto all'asset.
- **Licenza / termini**: per gli output, i termini del provider di generazione usato, non solo la licenza del software. Indicare provider, modello, piano dell'account e il link ai termini letti. Vedi [ADR 0002](adr/0002-asset-artcraft.md).
- **Data**: data di creazione in formato YYYY-MM-DD.
- **Note**: palette, risoluzione, eventuali modifiche manuali.

## Registro

| File | Categoria | Origine (strumento, data) | Licenza / termini | Note |
|---|---|---|---|---|
| _nessun asset ancora_ | | | | |

M2: nessun file grafico nel repo. Colori dei quartieri, colore delle gang e ritratto del boss sono **PLACEHOLDER** disegnati dal codice (`src/ui/mod.rs`, `src/render/map.rs`). Il font è quello incluso in egui (licenze OFL-1.1 e Ubuntu-font-1.0, ammesse in `deny.toml`).

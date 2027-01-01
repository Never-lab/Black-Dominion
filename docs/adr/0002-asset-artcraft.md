# ADR 0002 · Asset grafici con la suite ArtCraft

Stato: **proposta, in attesa dello spike M0** (vedi `docs/04-asset-artcraft.md` §5).

## Contesto

Nicholas vuole che tutti gli asset e la pixel art siano prodotti con la suite ArtCraft. ArtCraft è uno studio AI per immagini e video, con editing su canvas; non è dichiaratamente un editor pixel art. La suite è già usata in GeoNexus.

## Decisione

Tutti gli asset passano da ArtCraft. Il flusso finale (tutto in ArtCraft oppure parte finale in editor a griglia) si decide dopo lo spike. ArtCraft si usa solo come strumento di produzione asset: il gioco non dipende dal suo codice.

## Licenza del software (verificata)

Il software ArtCraft e le app "Crafting" sono rilasciati sotto **Apache License 2.0**. Verificato via GitHub API (file LICENSE):

- `storytold/artcraft`: Apache-2.0
- `storytold/photocraft`: Apache-2.0
- `storytold/filmcraft`: Apache-2.0

Apache-2.0 permette uso commerciale, modifica e distribuzione, con obblighi di attribuzione e note di modifica. Usare lo strumento per produrre asset non comporta obblighi verso il gioco, purché il gioco non includa codice o file di ArtCraft.

La licenza del software non decide chi possiede gli output. Per gli output generati con modelli di terze parti (le fonti indicano Grok, Midjourney, Sora, GPT Image, da verificare nell'app) vigono i termini di quei provider, che vanno letti prima di usare gli asset in commercio.

## Da compilare dopo lo spike

- Griglia pixel rispettata: sì / no
- Palette fissa supportata: sì / no
- Export PNG a risoluzione esatta senza interpolazione: sì / no
- Modelli di generazione disponibili nell'app e relativi termini: `<esito>`
- Flusso scelto: `<tutto ArtCraft | ArtCraft + editor a griglia>`

## Rischi aperti

- Termini dei provider di generazione per uso commerciale: da verificare per ogni modello usato.
- Output generati da AI: registrare nel registro asset modello e termini di ogni asset.

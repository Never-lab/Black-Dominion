# ADR 0002 · Asset grafici con la suite ArtCraft

Stato: **proposta, in attesa dello spike M0** (vedi `docs/04-asset-artcraft.md` §5).

## Contesto

Nicholas vuole che tutti gli asset e la pixel art siano prodotti con la suite ArtCraft. ArtCraft è uno studio AI per immagini e video, con editing su canvas; non è dichiaratamente un editor pixel art.

## Decisione

Tutti gli asset passano da ArtCraft. Il flusso finale (tutto in ArtCraft oppure parte finale in editor a griglia) si decide dopo lo spike.

## Da compilare dopo lo spike

- Griglia pixel rispettata: sì / no
- Palette fissa supportata: sì / no
- Export PNG a risoluzione esatta senza interpolazione: sì / no
- Licenza del repo letta (file LICENSE): `<esito>`
- Termini dei provider di generazione usati: `<esito>`
- Flusso scelto: `<tutto ArtCraft | ArtCraft + editor a griglia>`

## Rischi aperti

- Le fonti trovate sulla licenza di ArtCraft non concordano (MIT/Apache contro "Other").
- Output generati da AI: controllare i diritti per uso commerciale secondo i termini dei provider.

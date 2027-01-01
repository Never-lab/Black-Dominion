# 04 · Asset grafici con la suite ArtCraft

Regola: **tutti gli asset grafici nascono e si modificano con gli strumenti della suite ArtCraft** (studio ArtCraft e le app "Crafting", es. PhotoCraft per il ritocco). Nessun asset da altre fonti senza una voce nel registro.

## 1. Cosa è ArtCraft (verificato)

- Studio open source per immagini e video con AI, repo `storytold/artcraft`, origine delle app "Crafting" (es. PhotoCraft, FilmCraft).
- Funzioni rilevate: generazione da testo, modifica di immagini con prompt, editing su canvas con maschere, animazione di immagini, composizione di scene 2D.
- Fonte: [ArtCraft su GitHub](https://github.com/storytold/artcraft), [Craft Suite](https://craftsuite.net/artcraft).

## 2. Punto critico da verificare (spike M0)

ArtCraft è uno strumento orientato alla generazione AI, non a un editor pixel art. La pixel art di Black Dominion richiede:
- griglia pixel esatta (tile 16 px, sprite boss a 128–192 px);
- palette fissa e limitata;
- pixel netti, senza antialiasing né sfumature non volute;
- export PNG a risoluzione esatta, senza interpolazione.

Queste condizioni vanno verificate prima di produrre asset finali. Lo spike (§5) decide il flusso.

## 3. Flusso previsto

1. **Concept** in ArtCraft: generazione di riferimenti (personaggi, quartieri, atmosfere). Non sono asset finali.
2. **Pulizia e palette** con gli strumenti ArtCraft: riduzione a palette fissa del progetto (`assets/palette.ron`).
3. **Asset finale** in pixel: se lo spike conferma che ArtCraft lo permette, tutto in ArtCraft; altrimenti solo la parte finale si fa in un editor a griglia, con decisione registrata in ADR 0002.
4. **Export** PNG con nome secondo la convenzione (§4) e registrazione nel registro (§6).
5. **Import in Bevy** come texture con filtro nearest.

## 4. Convenzione dei nomi

`<categoria>_<nome>_<variante>_<frame>.png`

Esempi: `boss_vito_idle_01.png`, `district_porto_base.png`, `business_bisca_icon.png`, `tile_strada_a.png`.

Categorie: `tile`, `district`, `boss`, `gang`, `business`, `ui`, `fx`.

## 5. Spike M0 (da fare prima di M2)

Obiettivo: stabilire se il flusso §3 passa.

Passi:
1. Creare 3 sprite di prova in ArtCraft: un boss (128 px), un quartiere (96 px), un'icona business (16 px).
2. Verificare: griglia pixel rispettata, palette limitata a 16–32 colori, nessun antialiasing, export PNG a risoluzione esatta.
3. Verificare la licenza: leggere `LICENSE` del repo ArtCraft e i termini dei provider di generazione usati.
4. Registrare esito in `docs/adr/0002-asset-artcraft.md`: flusso scelto, limiti, eventuali strumenti aggiuntivi.

Esito atteso: ADR 0002 compilato prima dell'inizio di M2. Se lo spike fallisce sul punto 2, il flusso cambia come descritto in §3.3 e lo decide Nicholas.

## 6. Registro asset

Ogni asset finale ha una riga in `docs/asset-register.md` (da creare con il primo asset):

| File | Categoria | Origine (tool e data) | Licenza / termini | Note |
|---|---|---|---|---|

Un asset senza riga non entra nel repo.

## 7. Vincoli

- Nessuna persona reale, marchio o logo reale nei prompt o negli output.
- Nessun asset con testo incorporato: il testo è dell'interfaccia (egui).
- Le immagini sono originali e fittizie.
- Prompt e parametri di generazione si salvano accanto all'asset (file `.md` con lo stesso nome), per poterli rigenerare.

## 8. Skill collegate

Plugin del catalogo utili per la parte asset (non per il motore, che è Bevy): Microsprite (editor e export GIF/sprite sheet) e SpriteCook (sprite, tileset, animazioni). Da valutare nello spike come strumenti di supporto, non come sostituti della suite ArtCraft.

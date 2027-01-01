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

La licenza del software non decide chi possiede gli output. Per gli output generati con modelli di terze parti vigono i termini di quei provider. Il README di ArtCraft elenca come provider integrati: ArtCraft stesso, Grok, Midjourney e Sora (con GPT Image 1), più modelli di altre famiglie (Nano Banana, FLUX, Kling, Veo, Flux 3) che il README indica come presenti nell'app.

### Termini dei provider (ricerca web, da verificare sulle clausole originali)

Le fonti sono ricerche web; per Midjourney e xAI gran parte viene da guide di terze parti, non dal testo integrale.

| Provider | Uso commerciale | Proprietà dell'output | Note |
|---|---|---|---|
| Midjourney | Piani a pagamento sì; piano gratuito no (immagini CC BY-NC 4.0) | Proprietà dichiarata per i piani a pagamento; clausola non letta direttamente | Sopra 1 M USD di ricavi annui servono i piani Pro o Mega. Fonti: docs.midjourney.com (Using Images & Videos Commercially; Terms of Service) |
| OpenAI (GPT Image, Sora) | Sì, per gli utenti con termini d'uso generali | L'utente possiede l'output, con eccezioni per output simili generati per altri utenti | Business e API hanno termini separati con indennità, esclusi i casi in cui il cliente sapeva della violazione. Fonti: openai.com Terms of Use e Service Terms. Non parlano di GPT Image o Sora in modo specifico |
| xAI (Grok) | Sì, secondo i termini enterprise e secondo fonti secondarie per il consumer | Enterprise: il cliente possiede l'output | Consumer: l'uso del nome o del marchio xAI richiede permesso e attribuzione. Fonti: x.ai/legal (Consumer ed Enterprise) |
| Google (Nano Banana, Veo), FLUX, Kling | non verificato | non verificato | da verificare prima dell'uso in commercio |

### Copyright degli output generati con AI

Secondo una guida (terms.law), negli Stati Uniti le immagini generate solo con AI potrebbero non essere proteggibili dal copyright, perché manca l'autore umano. Un contratto può attribuire la proprietà dell'output, ma non garantisce che l'asset sia protetto: terzi potrebbero copiarlo. Vale per gli asset del gioco, non per la licenza di ArtCraft. Da verificare con una fonte giuridica prima della pubblicazione.

### Regole per il registro

Ogni asset generato registra in `docs/asset-register.md`: provider, modello, piano o tier dell'account, data, e il link ai termini usati.

## Da compilare dopo lo spike

- Griglia pixel rispettata: sì / no
- Palette fissa supportata: sì / no
- Export PNG a risoluzione esatta senza interpolazione: sì / no
- Modelli di generazione disponibili nell'app e relativi termini: `<esito>`
- Flusso scelto: `<tutto ArtCraft | ArtCraft + editor a griglia>`

## Rischi aperti

- Termini dei provider per uso commerciale: da leggere sulle clausole originali per ogni modello usato (Midjourney, OpenAI, xAI, Google, FLUX, Kling).
- Copyright degli output AI: possibile assenza di protezione; da valutare con una fonte giuridica.
- Output generati da AI: registrare nel registro asset modello, piano e termini di ogni asset.

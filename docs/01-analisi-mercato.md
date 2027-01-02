# 01 · Analisi di mercato

Data: 2027-01-01. Fonti: ricerca web (Steam, Metacritic, siti di tracking, articoli di settore). I numeri dei siti terzi non coincidono tra loro: sono indicativi, vanno ricontrollati sulla pagina Steam ufficiale prima di prendere decisioni economiche.

## 1. Idea in una frase

Gioco 2D pixel art (non 4-bit, dettaglio alto), visuale dall'alto su una mappa grande stilizzata, in cui gestisci un'organizzazione criminale: parti da un punto, espandi il territorio, affronti le gang rivali, gestisci business legali e illegali (spaccio, bische, racket, gioco d'azzardo). Gli scontri con i boss avvengono in stile JRPG: sprite animati e dialogue box.

## 2. Concorrenti diretti e vicini

| Titolo | Piattaforma / stato | Cosa fa bene | Cosa manca o è debole | Fonte |
|---|---|---|---|---|
| **Pixel Gangsters: Mafia Manager** (Gidib Games, nov. 2022) | Steam, 9,99 $ | È il concorrente più vicino: pixel art (320x180), gestione mafia, estorsioni, spionaggio dei rivali, conquista della città | Recensioni poche e discordanti (da ~73% "Mixed" a ~87% a seconda del sito). Una preview la definisce ripetitiva e segnala bug sulla mappa | [Steam](https://store.steampowered.com/app/1985350/Pixel_Gangsters_Mafia_Manager/), [Gaming Cypher](https://gamingcypher.com/?p=179891) |
| **Mafia City: War of Underworld** (Phantix / Yotta) | Mobile F2P | Enorme base giocatori (App Store 4,8 su ~109 mila voti), PvP sociale, alleanze | Monetizzazione aggressiva (pay-to-win), critica di stampa molto negativa (App-Tipps 2,8). Grafica 2D, ma la descrizione store dice 3D | [App Store](https://apps.apple.com/app/1235569398), [App-Tipps](https://app-tipps.com/mafia-city-review) |
| **Gangsters: Organized Crime** (GOG / Steam) | PC, prohibition-era | Estorsione dei commercianti, crescita da piccola banda a controllo della città, profondità | Recensioni miste (GOG ~3,2/5 su ~207), problemi di compatibilità su Windows moderni | [GOG](https://www.gog.com/game/gangsters_organized_crime) |
| **City of Gangsters** (Steam) | PC, anni '20 | Contrabbando, favori, corruzione della polizia, sistemi sociali che si propagano nel tempo | Dipende dal gioco a turni/strategia, non dal classico "dalla mappa alla boss fight" | [Steam](https://store.steampowered.com/app/1386780) |
| **The Boss: Gangster Criminal Empire** (BEF Games) | Steam, Early Access ott. 2025, 1.0 previsto ott. 2026 (date in conflitto tra fonti) | Gestione business (nightclub, produzione) molto apprezzata; ~80–84% positivo su ~480 recensioni | Controlli rigidi, bug che bloccano le missioni, ripetitività | [Steam](https://store.steampowered.com/app/2774040/The_Boss_Gangster_Criminal_Empire/) |
| **Mob Boss Simulator** (Void Chamber) | Steam, data non annunciata | Stesso target concettuale (boss di una mafia) | Nessuna recensione, 3D in prima persona secondo i tag | [Steam](https://store.steampowered.com/app/3541740/Mob_Boss_Simulator/) |
| **Crime Boss: Rockay City** | Steam/console, FPS/action | Grande visibilità commerciale | Non è strategico e non è pixel art: non è un diretto concorrente | [Wikipedia](https://en.wikipedia.org/wiki/Crime_Boss:_Rockay_City) |

Riferimenti di genere (non concorrenti diretti, ma dicono cosa piace): **Gangsters 2** (mappa top-down con attività e territori), **Omertà – City of Gangsters** (top-down, città esplorabile).

## 3. Cosa dice il mercato

1. **Il nicchia esiste, ma è piccola e poco presidiata.** Nella ricerca emergono pochi titoli davvero pixel art con mappa strategica e gang. Quelli presenti hanno recensioni poche e discordanti, il che di solito significa: interesse reale, esecuzione non ancora convincente.
2. **Il pubblico risponde bene ai sistemi di gestione**, non solo all'azione: The Boss ha recensioni molto più alte sulla parte business che sul gunplay. Questo è un segnale forte per il tuo design.
3. **Il pixel art è un mercato affollato ma remunerativo per i piccoli team.** Un'analisi di settore riporta che i giochi pixel art superano i 10.000 copie con probabilità leggermente inferiore alla media (circa 7–10%), ma il dato è vecchio e generico.
4. **Il formato JRPG (dialogue box, sprite boss) è un linguaggio riconosciuto** dal pubblico indie (CrossCode, Stardew, ecc.): lo si legge subito come "gioco serio ma leggibile".
5. **Monetizzazione:** il mobile (Mafia City) ha grande base ma reputazione pessima per il pay-to-win. Su Steam, prezzo pieno singolo è lo standard del genere.

## 4. Valutazione onesta: ha senso farlo?

**Sì, come progetto side quest, con aspettative realistiche.**

- **Punti di forza:** nicchia poco presidiata in modo qualitativo; il mix "mappa strategica + JRPG + business criminale" non l'ho visto fatto bene in un unico titolo; il tuo stile (pixel art dettagliata) si differenzia da Mafia City e Pixel Gangsters.
- **Rischi reali:**
  - Il dato più importante manca: non ho trovato né vendite né numeri di Pixel Gangsters attendibili. Non sappiamo quanto il pubblico compri questo genere.
  - Il genere gestionale a lungo termine è difficile da rendere divertente (ripetitività, già segnalata per The Boss e per Pixel Gangsters).
  - Combinare tre generi (strategia, gestione, JRPG) significa tre sistemi da far funzionare: è la causa più frequente di progetti che non finiscono.
- **Raccomandazione:** sviluppare una **vertical slice piccola** (una città, due gang, un boss, tre business) per verificare il divertimento prima di costruire la mappa completa. Se la vertical slice diverte, si continua; se no, si cambia direzione senza aver sprecato anni.

## 5. Posizionamento proposto

> Un gestionale criminale in pixel art, con una mappa da conquistare quartiere per quartiere e scontri con i boss in stile JRPG: business legali e illegali, bische, spaccio, racket, gang rivali che si muovono sulla mappa.

Differenze chiave rispetto ai concorrenti:
- Pixel art dettagliata (non 4-bit) con scontri JRPG leggibili.
- Gestione business come sistema centrale, non accessorio.
- Gang rivali che reagiscono e si espandono (non mappa statica).
- Nessuna monetizzazione: gioco open source distribuito dal repo GitHub, senza vendita.

## 6. Cose da verificare (non ho potuto farlo da qui)

- Numeri reali di vendita di Pixel Gangsters (tramite SteamDB o SteamSpy, se accessibili).
- Aggiornamenti recenti su The Boss (1.0 confermato?) e Mob Boss Simulator (data ufficiale).
- Trend di uscite Steam pixel art + crime nel 2026, con tag ufficiali.

Fonti principali: [Pixel Gangsters – Steam](https://store.steampowered.com/app/1985350/Pixel_Gangsters_Mafia_Manager/), [The Boss – Steam](https://store.steampowered.com/app/2774040/The_Boss_Gangster_Criminal_Empire/), [Mob Boss Simulator – Steam](https://store.steampowered.com/app/3541740/Mob_Boss_Simulator/), [Mafia City – App Store](https://apps.apple.com/app/1235569398), [Gangsters: Organized Crime – GOG](https://www.gog.com/game/gangsters_organized_crime), [City of Gangsters – Steam](https://store.steampowered.com/app/1386780), [Gaming Cypher – Pixel Gangsters](https://gamingcypher.com/?p=179891), [App-Tipps – Mafia City](https://app-tipps.com/mafia-city-review).

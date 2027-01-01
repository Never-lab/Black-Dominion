# ADR 0004 · Regole semplificate della vertical slice

Stato: **accettata per M2**, da rivedere con il playtest.

## Contesto

Il game design descrive un'economia e delle fazioni più ricche di quanto serva per provare il ciclo. M3, M4 e M5 le completano.

## Decisione

- La logica che unisce le zone sta in `src/campaign/` (Rust puro).
- **Nessuna casualità**: stessi comandi, stesso esito. Il playtest valuta il ciclo, i test non hanno seed da fissare.
- **Un solo denaro**. Sporco, pulito e riciclaggio sono di M3.
- **Heat**: sale con i business, scende nelle settimane senza business, da 80 dimezza la rendita. Raid di polizia e perdita di quartieri sono di M3.
- **Reazione immediata** delle gang quando si apre un business in un quartiere che confina con il loro territorio. L'espansione settimanale autonoma è di M4.
- **Soglia di guerra** 1,5 volte la difesa (game design §6). La gang aggressiva attacca se può, altrimenti fa irruzione (il giocatore perde il "risk" del business); la prudente attacca solo se il rapporto è già negativo, altrimenti si rafforza.
- **Dialogo**: lo stato iniziale (ostile, neutrale, rispettoso) dipende dal rapporto con la gang del boss, con soglie -10 e +10.
- **Scontro**: una sola azione dopo il dialogo. La schermata a turni è di M5.

I numeri stanno in `assets/data/m2/scenario.ron`.

## Conseguenze

La partita è risolvibile a memoria dopo poche prove: è il primo punto da guardare nel playtest.

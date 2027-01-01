# 05 · Game design

Documento vivo. Le regole qui sono la fonte per `economy`, `factions`, `encounters`. Valori numerici iniziali da bilanciare in `assets/data/` (RON), non nel codice.

## 1. Loop di gioco

Il tempo scorre a **settimane**. Ogni settimana il giocatore:
1. assegna uomini e risorse a business e quartieri;
2. sceglie un'azione sul territorio (estorsione, attacco, negoziazione, difesa);
3. assiste agli esiti (rendite, raid, reazioni delle gang);
4. affronta eventi e scontri quando scattano.

Obiettivo: conquistare le città della mappa. Sconfitta: perdita dell'ultimo quartiere o bancarotta per più settimane.

## 2. Risorse

| Risorsa | Uso |
|---|---|
| **Denaro sporco** | rendita dei business illegali; va riciclato |
| **Denaro pulito** | acquisti legali, corruzione, mantenimento |
| **Uomini** | assegnati a business, difesa, attacco; hanno lealtà |
| **Rispetto** | reputazione nel mondo criminale; sblocca alleanze e boss |
| **Heat** | attenzione della polizia (0–100); vedi §5 |

## 3. Quartieri

Ogni quartiere ha: controllo (chi lo gestisce), valore (rendita potenziale), difesa (uomini e strutture), tipo (porto, centro, periferia). Il controllo cambia per conquista, negoziazione o abbandono.

## 4. Business

| Business | Rendita | Rischio raid | Heat/settimana | Note |
|---|---|---|---|---|
| Racket (pizzo) | media | bassa | basso | richiede presenza nel quartiere |
| Bisca clandestina | alta | media | medio | rischio raid alto se il rispetto è basso |
| Spaccio | alta | alta | alto | costo d'acquisto; sbloccato con rispetto |
| Usura | media | bassa | basso | crea debitori, che possono tradire |
| Riciclaggio | nessuna | bassa | basso | converte sporco in pulito con una commissione |

Regola: ogni business ha rendita, costo e rischio in RON. Le formule stanno in `economy`.

## 5. Heat

- Scala 0–100. Cresce con business illegali e con attacchi.
- Sopra 50: raid più frequenti, perdita di un business a caso.
- Sopra 80: rischio di perdere un quartiere per arresto del capo locale.
- Scende con riciclaggio, corruzione e settimane tranquille.

## 6. Gang

Ogni gang ha: personalità (prudente, aggressiva, diplomatica, opportunista), budget, quartieri controllati, rapporto con il giocatore (da -100 a +100).

Comportamento settimanale:
- la gang sceglie un obiettivo (quartiere vicino, business da colpire, alleanza);
- la guerra parte quando il suo punteggio di forza è almeno 1,5 volte quello del bersaglio;
- le alleanze durano finché il rapporto resta sopra soglia.

## 7. Boss e scontri

Il boss è il capo di una gang. Lo scontro scatta quando:
- il giocatore attacca un quartiere del boss;
- il boss invita al confronto (dialogo);
- un evento di gioco lo richiede.

Azioni nello scontro:
- **Intimida**: usa rispetto; riuscita se rispetto > forza del boss.
- **Corrompi**: usa denaro pulito; riuscita dipende dalla lealtà del boss.
- **Combatti**: usa uomini; esito proporzionale alla forza.
- **Ritirata**: sempre disponibile; costa rispetto.

Ogni boss ha tre stati di dialogo (ostile, neutrale, rispettoso) con scelte che cambiano il rapporto.

## 8. Eventi

Eventi casuali settimanali da `assets/data/events.ron`: arresto di un associato, soffiata, nuovo business disponibile, offerta di alleanza. Ogni evento ha condizioni e conseguenze in dati, non in codice.

## 9. Cosa è fuori scope (per ora)

- Multiplayer.
- Gestione dettagliata di ogni singolo membro (solo gruppi di uomini).
- Contenuti espliciti o violenza grafica dettagliata.

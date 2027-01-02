# ADR 0005 · Formato dei salvataggi

- Stato: accettata
- Data: 2027-01-02
- Issue: #33

## Decisione

- RON con campo `version` in testa; versione corrente 2 (da M5, vedi ADR 0006). La versione si legge prima del resto, così un file più recente dà un errore chiaro anche se ha campi sconosciuti.
- Si salva solo lo stato che cambia in partita (quartieri, denaro, heat, gang, scontro e nodo di dialogo, log, stato del generatore casuale). Mappa, business, boss, numeri di bilanciamento e dialoghi si rileggono da `assets/data/` e lo stato salvato ci si appoggia sopra.
- Le gang si salvano per intero (anche personalità e forza).
- Predefinito `saves/campaign.ron`; il percorso è un parametro.

## Conseguenze

- Un ribilanciamento di business o boss vale anche per le partite salvate; i valori delle gang salvate restano quelli del file.
- Togliere o rinominare un quartiere o una gang nei dati rende non caricabili i salvataggi esistenti (errore "salvataggio non valido"): serve una versione nuova con migrazione.
- Quando cambia il formato: si congela la struttura della versione 1, si scrive la conversione in `migrate_v1` e si aggiunge una fixture nuova; `tests/fixtures/save_v1.ron` non si rigenera.
- `factions::sim` (guerre e alleanze di M4) non è collegato alla campagna: non c'è stato da salvare. Quando lo sarà, serve una versione nuova del formato.

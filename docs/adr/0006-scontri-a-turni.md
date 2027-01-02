# ADR 0006 · Scontri a turni con i boss (M5)

Stato: **accettata per M5**, da rivedere con il playtest.

## Contesto

Il game design (§7) dice quando Intimida e Corrompi riescono, il piano (M5) dice che ogni azione ha un costo e una probabilità. Le due cose vanno combinate, e serve decidere cosa è un «turno».

## Decisione

- Dopo il dialogo si gioca un'azione per turno. Un'azione fallita costa rispetto (il boss risponde) e passa al turno successivo; dopo `max_turns` il boss tiene il quartiere.
- **Condizione, poi tiro**: Intimida serve rispetto > forza, Corrompi lealtà < 50; superata la condizione si tira la percentuale in `encounter.ron`. Senza condizione la probabilità è 0.
- **Combatti**: la probabilità cresce con gli uomini sopra la forza del boss (tra 5% e 95%); le perdite sono una quota della forza se vinci, dei tuoi uomini se perdi.
- **Corrompi** paga il prezzo a ogni tentativo, anche fallito.
- **Ritirata** vale sempre, anche durante il dialogo; costa il rispetto indicato o quello che resta.
- I tiri usano il generatore con seed della campagna: stesso seed e stessi comandi, stesso esito. Supera il «nessuna casualità» di ADR 0004.
- Due boss (Vanni per i Lupi, Ferrante per il Faro), un file RON ciascuno in `assets/data/m5/`. Un quartiere del Faro ora si prende solo affrontando il boss.
- Salvataggi (ADR 0005) alla versione 2: `defeated_bosses` al posto di `boss_defeated`, più il turno dello scontro. La versione 1 viene migrata (il boss sconfitto era Vanni, uno scontro in corso riparte dal turno 1).

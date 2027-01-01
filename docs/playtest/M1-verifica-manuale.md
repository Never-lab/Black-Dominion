# Verifica manuale · M1 · Mappa e quartieri (issue #13)

Riferimento: [02-piano-sviluppo.md](../02-piano-sviluppo.md) §3 M1. Questa verifica la fa Nicholas: l'agente non chiude l'issue #13 e non dichiara M1 fatta.

**Done when (piano):** Nicholas naviga la mappa senza problemi di camera; test `world` verdi.

## Prima di partire (in PowerShell, dalla radice del repo)

```powershell
cargo test
cargo run
```

I test devono essere verdi. Il comando `cargo run` apre la finestra 1280x720 con il titolo "Black Dominion".
Il comando va lanciato dalla radice del repo: il file `assets/data/districts.ron` si legge dalla cartella di lavoro.

## Cosa provare

1. La mappa appare tutta intera: 60 x 40 tile, 20 quartieri, colori diversi per porto, centro e periferia.
2. Il bordo di ogni quartiere è più scuro del resto del quartiere, e il contorno esterno della mappa è scuro.
3. **Zoom:** rotella del mouse. Ingrandisce e rimpicciolisce, con uno zoom minimo e uno massimo: non si va oltre.
4. **Pan con il mouse:** tenere premuto il tasto destro o il tasto centrale e trascinare. La mappa segue il mouse.
5. **Pan da tastiera:** frecce oppure W A S D.
6. **Limiti:** portare la camera fino ai bordi della mappa. Deve fermarsi poco oltre il bordo, senza sparire.
7. Dopo zoom e pan, la mappa torna ancora leggibile. Nessun salto improvviso della camera.

## Cosa non deve succedere

- La finestra si chiude da sola o va in crash all'avvio o durante la navigazione.
- Un quartiere manca, si sovrappone a un altro o compare con un buco nella griglia.
- La camera scatta, trema o si blocca dopo zoom o pan.
- Zoom o pan funzionano solo a tratti, o il pan continua dopo aver rilasciato il tasto.
- La mappa appare sfocata o con i pixel sfumati: il filtro deve essere nearest.

## Esito

Compilare con le osservazioni. Se tutto va, la decisione sull'issue #13 e su M1 è di Nicholas.

- [ ] Navigazione senza problemi di camera (punti 1–7 ok)
- [ ] `cargo test` verde in locale
- Problemi trovati:
- Data:
- Build (commit o branch):

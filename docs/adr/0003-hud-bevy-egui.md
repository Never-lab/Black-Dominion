# ADR 0003 · HUD con bevy_egui

Stato: **accettata** (M2).

## Contesto

La vertical slice ha bisogno di un HUD minimo e di una dialogue box con scelte. La UI definitiva è prevista in M7.

## Decisione

HUD e dialogue box sono finestre `egui` (`bevy_egui` 0.43.2, stesso pin di GeoNexus) in `src/ui/`. La UI legge la campagna e chiama i suoi metodi; non contiene regole. I quartieri si scelgono con un clic sulla mappa o dalla lista laterale.

## Alternative scartate

Bevy UI: più codice per ottenere le stesse liste e pulsanti.

## Conseguenze

Aspetto generico, accettato fino a M7. La dialogue box con sprite e ritratti veri arriva in M5.

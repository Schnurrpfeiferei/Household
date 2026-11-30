# Italian. Same keys and placeholders as en.ftl.

## The language itself, as its speakers write it

language-name = Italiano

## Formats used by the i18n crate

amount = { $code ->
    [EUR] { $sign }{ $number }{" "}€
    [GBP] { $sign }{ $number }{" "}£
    [USD] { $sign }{ $number }{" "}USD
   *[other] { $sign }{ $number }{" "}{ $code }
}
duration = { $hours ->
    [0] { $minutes } min
   *[other] { $minutes ->
        [0] { $hours } h
       *[other] { $hours } h { $minutes } min
    }
}

## Shared

app-name = Household
action-dismiss = Chiudi
action-done = Fatto

## Connection status

status-signed-out = Disconnesso
status-signing-in = Accesso in corso…
status-connecting = Connessione in corso…
status-online = Online
status-reconnecting = Nuovo tentativo di connessione ({ $attempt })…
status-offline = Offline
status-update-required = Aggiornamento necessario

## Errors reported by the core

error-saved-session = Impossibile leggere la sessione salvata.
error-sign-in-refused = L’accesso è stato rifiutato.
error-sign-in-failed = Accesso non riuscito. { $reason }
error-load-channels = Impossibile caricare i canali. { $reason }
error-load-messages = Impossibile caricare i messaggi. { $reason }
error-session-expired = La sessione è scaduta. Accedi di nuovo.
error-message-limit = I messaggi possono avere al massimo { $max } caratteri.
error-update-required = Questa app e il server usano versioni del protocollo diverse. Aggiorna l’app.
error-unknown-channel = Questo canale non esiste.
error-empty-message = Il messaggio è vuoto.
error-message-too-long = Il messaggio è troppo lungo.
error-rate-limited = Stai inviando messaggi troppo velocemente.
error-bad-request = Il server non ha capito la richiesta.
error-server = Il server ha segnalato un errore.
reason-unreachable = Il server non è raggiungibile.
reason-status = Il server ha risposto con l’errore { $status }.
reason-unreadable = Impossibile leggere la risposta del server.

## Sign-in

login-username = Nome utente
login-sign-in = Accedi
login-signing-in = Accesso in corso…

## Navigation and screens

nav-areas = Aree
area-today = Oggi
area-kitchen = Cucina
area-money = Soldi
area-home = Casa
screen-settings = Impostazioni
screen-components = Componenti di design
action-back-to-settings = Torna alle impostazioni

today-empty-title = Ancora niente per oggi
today-empty-note = Qui comparirà ciò che è in scadenza. Nessuna funzione aggiunge ancora nulla.
kitchen-empty-title = La cucina è vuota
kitchen-empty-note = Ricette, menu e spesa non ci sono ancora.
money-empty-title = Ancora nessuna questione di soldi
money-empty-note = Spese, budget e bollette non ci sono ancora.
home-empty-title = Ancora niente in casa
home-empty-note = Attività, calendario e note non ci sono ancora.

## Settings

settings-appearance = Aspetto
appearance-system = Sistema
appearance-light = Chiaro
appearance-dark = Scuro
settings-saved-on-device = Salvato su questo dispositivo.
settings-language = Lingua
language-device = Lingua del dispositivo
settings-more = Altro
settings-font-licences = Licenze dei caratteri
settings-hide-font-licences = Nascondi licenze dei caratteri
settings-sign-out = Esci
settings-fonts = Caratteri:
licence-newsreader = Licenza di Newsreader
licence-figtree = Licenza di Figtree
licence-missing = Il testo di licenza { $file } manca in questa build.

## Design components: example data only

gallery-note = Solo esempi. Qui non viene salvato nulla.
gallery-buttons = Pulsanti
button-solid = Pieno
button-quiet = Discreto
button-outline = Contorno
button-small = Piccolo
button-disabled = Disattivato: solo un esempio
action-add = Aggiungi
gallery-segmented = Controllo segmentato
range-week = Settimana
range-month = Mese
range-year = Anno
gallery-week-strip = Striscia della settimana
gallery-chips = Etichette di area
chip-recipes = Ricette
chip-cooking = Cucinare
gallery-checklist = Lista di controllo
item-oat-milk = Bevanda d’avena
item-lemons = Limoni
quantity-litres = { $amount } l
gallery-meter = Indicatore
meter-spent = { $spent } su { $budget }
field-recipe-name = Nome della ricetta
example-recipe = Orzo al limone
field-amount = Importo
error-not-a-number = Inserisci un numero, ad esempio { $example }
token-weeks = { $count ->
    [one] settimana
   *[other] settimane
}
chore-water-plants = Annaffiare le piante
chore-every-friday = ogni venerdì
hint-suggestion = Suggerimento
hint-thursday-free = Giovedì è libero.
hint-show-me = Mostra
hint-not-now = Non ora

## Text the operating system shows

ios-local-network-usage = Si collega al tuo server Household.

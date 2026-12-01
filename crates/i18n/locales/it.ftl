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
error-sign-in-refused = E-mail o password errata.
error-sign-in-failed = Accesso non riuscito. { $reason }
error-load-channels = Impossibile caricare i canali. { $reason }
error-load-messages = Impossibile caricare i messaggi. { $reason }
error-load-settings = Impossibile caricare le impostazioni del server. { $reason }
error-save-settings = Impossibile salvare le impostazioni del server. { $reason }
error-session-expired = La sessione è scaduta. Accedi di nuovo.
error-registration-closed = Questo server accetta nuovi account solo su invito.
error-email-taken = Questa e-mail è già registrata.
error-invalid-email = Questo non è un indirizzo e-mail.
error-weak-password = La password deve avere da 8 a 256 caratteri.
error-password-refused = La password attuale è errata.
info-password-changed = La password è stata cambiata. Gli altri dispositivi sono stati disconnessi.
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

login-email = E-mail
login-password = Password
login-password-hint = Almeno 8 caratteri.
login-register = Crea account
login-creating = Creazione dell’account…
login-to-register = Sei nuovo? Crea un account
login-to-sign-in = Hai già un account? Accedi
login-first-account = Il primo account di un server ne diventa l’amministratore.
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
screen-admin = Amministrazione
action-back-to-settings = Torna alle impostazioni

today-empty-title = Ancora niente per oggi
today-empty-note = Qui comparirà ciò che è in scadenza. Nessuna funzione aggiunge ancora nulla.
kitchen-empty-title = La cucina è vuota
kitchen-empty-note = Ricette, menu e spesa non ci sono ancora.
money-empty-title = Ancora nessuna questione di soldi
money-empty-note = Spese, budget e bollette non ci sono ancora.
home-empty-title = Ancora niente in casa
home-empty-note = Attività, calendario e note non ci sono ancora.

admin-registration = Registrazione
admin-registration-note = Chi può creare un account su questo server.
admin-registration-open = Aperta
admin-registration-open-note = Chiunque raggiunga questo server può creare un account.
admin-registration-invite = Solo su invito
admin-registration-invite-note = I nuovi account richiedono un link d’invito. Gli inviti non esistono ancora, quindi nessun nuovo utente può registrarsi.
admin-registration-now-open = Impostazione attuale: aperta.
admin-registration-now-invite = Impostazione attuale: solo su invito.
admin-registration-loading = Caricamento dell’impostazione attuale…
admin-registration-saving = Salvataggio…
admin-registration-unknown = L’impostazione attuale non è nota.

not-found-title = Pagina non trovata
not-found-note = A questo indirizzo non c’è nulla.
not-found-home = Vai alla pagina iniziale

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
settings-password = Password
settings-current-password = Password attuale
settings-new-password = Nuova password
settings-change-password = Cambia password
settings-changing-password = Cambio della password…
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

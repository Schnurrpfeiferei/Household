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
error-load-invites = Impossibile caricare gli inviti. { $reason }
error-create-invite = Impossibile creare l’invito. { $reason }
error-cancel-invite = Impossibile annullare l’invito. { $reason }
error-check-invite = Impossibile controllare il link di invito. { $reason }
error-invite-unknown = Questo link di invito non è valido.
error-invite-used = Questo link di invito è già stato usato.
error-invite-expired = Questo link di invito è scaduto.
error-invite-cancelled = Questo link di invito è stato annullato.
error-load-households = Impossibile caricare i tuoi nuclei. { $reason }
error-create-household = Impossibile creare il nucleo. { $reason }
error-remove-member = Impossibile modificare i membri. { $reason }
error-accept-invite = Impossibile accettare l’invito. { $reason }
error-not-an-invite-link = Questo non è un link di invito a un nucleo.
error-owner-must-stay = Come unico proprietario puoi uscire dopo aver rimosso gli altri membri.
error-not-owner = Può farlo solo un proprietario del nucleo.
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
nav-search = Cerca
nav-add = Aggiungi
area-today = Oggi
area-kitchen = Cucina
area-money = Soldi
area-home = Casa
screen-settings = Impostazioni
screen-appearance = Aspetto
screen-about = Informazioni
screen-admin = Server
action-back-to-settings = Torna alle impostazioni
action-back-to-home = Torna alla panoramica
home-section-tasks = Attività
home-section-contacts = Contatti
home-section-inventory = Inventario
home-section-notes = Note
home-section-routines = Routine
home-section-calendar = Calendario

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
admin-registration-invite-note = I nuovi account richiedono un link di invito.
admin-registration-now-open = Impostazione attuale: aperta.
admin-registration-now-invite = Impostazione attuale: solo su invito.
admin-registration-loading = Caricamento dell’impostazione attuale…
admin-registration-saving = Salvataggio…
admin-registration-unknown = L’impostazione attuale non è nota.
admin-invites = Inviti
admin-invites-note = Ogni link permette a una persona di creare un account, una sola volta. Invialo come preferisci.
admin-invite-validity = Il link funziona per
# $count is a whole number of days.
admin-invite-days = { $count ->
    [one] { $count } giorno
   *[other] { $count } giorni
}
admin-invite-create = Crea link di invito
admin-invite-creating = Creazione del link…
admin-invite-new = Nuovo link di invito
admin-invite-new-note = Copialo ora. Non potrà essere mostrato di nuovo.
admin-invite-copy = Copia link
admin-invite-copied = Link copiato.
admin-invite-copy-failed = Impossibile copiare. Seleziona il link e copialo tu.
admin-invites-open = Inviti aperti
admin-invites-none = Non ci sono inviti aperti.
admin-invites-loading = Caricamento degli inviti…
admin-invites-unknown = Gli inviti aperti non sono noti.
# $date is a formatted date and time.
admin-invite-created = Creato: { $date }
admin-invite-expires = Scade: { $date }
admin-invite-cancel = Annulla invito
admin-invite-cancel-label = Annulla invito creato: { $date }
admin-invite-cancelling = Annullamento…

## An invite link that was opened: only on the web

invite-title = Invito
invite-checking = Controllo del link di invito…
invite-welcome = Hai ricevuto un invito. Crea il tuo account.
invite-signed-in = Hai effettuato l’accesso. Un link di invito serve per un nuovo account: esci per usarlo.
invite-ask-again = Chiedine uno nuovo a chi te l’ha inviato.

not-found-title = Pagina non trovata
not-found-note = A questo indirizzo non c’è nulla.
not-found-home = Vai alla pagina iniziale

## Settings

settings-appearance = Aspetto
appearance-system = Sistema
appearance-light = Chiaro
appearance-dark = Scuro
settings-saved-on-device = Salvato su questo dispositivo.
settings-profile-note = Nome, foto, lingua, password e uscita.
settings-appearance-note = Chiaro o scuro, su questo dispositivo.
settings-server-note = Registrazione e inviti di questo server.
settings-about-note = Licenze dei caratteri.
settings-households-note = Crea un nucleo, entra in uno con un link e guarda chi ne fa parte.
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


## Text the operating system shows

ios-local-network-usage = Si collega al tuo server Household.

error-load-profile = Impossibile caricare il tuo profilo. { $reason }
error-save-profile = Impossibile salvare il tuo profilo. { $reason }
info-profile-saved = Il tuo profilo è stato salvato.
error-handle-rules = Un nome utente ha da 3 a 30 caratteri: dalla a alla z, cifre e trattini bassi.
error-handle-taken = Questo nome utente è già in uso. Provane un altro.
error-first-name-missing = Inserisci il tuo nome.
error-name-unusable = Un nome ha al massimo 100 caratteri e nessun a capo.
error-birthday-invalid = Inserisci una data dal 1900 in poi, come anno-mese-giorno.
error-birthday-future = Un compleanno non può essere nel futuro.
error-picture-too-large = Questa immagine è troppo grande. Scegline una fino a 5 MB.
error-not-an-image = Questo file non è un’immagine JPEG, PNG o WebP.
error-file-unreadable = Impossibile leggere il file.
screen-profile = Profilo
onboarding-welcome-title = Ciao e benvenuto.
onboarding-welcome-note = Qualche domanda per preparare il tuo profilo. Ci vuole circa un minuto.
onboarding-start = Inizia
onboarding-progress = Passaggio { $number } di { $total }
onboarding-back = Indietro
onboarding-skip = Salta
onboarding-continue = Continua
onboarding-handle-title = Scegli un nome utente
onboarding-handle-note = È l’unica cosa di te che vedono gli altri.
onboarding-name-title = Come ti chiami?
onboarding-private-note = Puoi vederlo solo tu.
onboarding-region-note = Ripreso dal tuo dispositivo. Cambia ciò che non va.
onboarding-picture-title = Aggiungi una foto
onboarding-picture-note = Puoi vederla solo tu. Senza foto compaiono le tue iniziali.
onboarding-birthday-title = Quando è il tuo compleanno?
onboarding-done-title = Tutto fatto!
onboarding-done-note = Il tuo profilo è salvato, @{ $handle }. Puoi modificarlo quando vuoi nella pagina del profilo.
onboarding-enter = Vai a Household
profile-loading = Caricamento del profilo…
profile-handle = Nome utente
profile-handle-hint = Da 3 a 30 caratteri: dalla a alla z, cifre e _. Le maiuscole diventano minuscole.
profile-first-name = Nome
profile-middle-name = Secondo nome
profile-surname = Cognome
profile-birthday = Compleanno
profile-optional = { $label } (facoltativo)
profile-birthday-hint = Anno-mese-giorno, per esempio { $example }.
profile-choose-date = Scegli una data
profile-ok = OK
profile-cancel = Annulla
profile-remove-birthday = Rimuovi compleanno
profile-save = Salva profilo
profile-saving = Salvataggio…
profile-picture = Foto del profilo
profile-your-photo = La tua foto
profile-your-initials = Le tue iniziali: { $initials }
profile-upload = Carica foto
profile-replace = Sostituisci foto
profile-remove-photo = Rimuovi foto
profile-uploading = Salvataggio dell’immagine…
profile-picture-hint = JPEG, PNG o WebP, fino a 5 MB.
profile-region = Lingua e area geografica
profile-region-note = Le modifiche vengono salvate subito, su tutti i tuoi dispositivi.
region-language = Lingua dell’app
region-format = Formato di date e numeri
region-currency = Valuta
region-first-weekday = Primo giorno della settimana
region-from-device = Dal tuo dispositivo
region-use-device = Usa l’impostazione del dispositivo
weekday-monday = Lunedì
weekday-tuesday = Martedì
weekday-wednesday = Mercoledì
weekday-thursday = Giovedì
weekday-friday = Venerdì
weekday-saturday = Sabato
weekday-sunday = Domenica
currency-eur = Euro
currency-usd = Dollaro statunitense
currency-gbp = Sterlina britannica
currency-chf = Franco svizzero
currency-aud = Dollaro australiano
currency-brl = Real brasiliano
currency-cad = Dollaro canadese
currency-cny = Yuan cinese
currency-czk = Corona ceca
currency-dkk = Corona danese
currency-huf = Fiorino ungherese
currency-inr = Rupia indiana
currency-jpy = Yen giapponese
currency-mxn = Peso messicano
currency-nok = Corona norvegese
currency-nzd = Dollaro neozelandese
currency-pln = Złoty polacco
currency-sek = Corona svedese
currency-try = Lira turca
currency-zar = Rand sudafricano

## Households and spaces

screen-household = Nucleo familiare
space-switch = Spazio
space-personal = Personale
space-loading = Caricamento…
space-new = Nuovo nucleo o entra con un link
space-current = Spazio: { $name }
household-create-title = Nuovo nucleo
household-create-note = Un nucleo condivide le cose tra chi ne fa parte. Ne sarai il proprietario.
household-name = Nome
household-name-error = Inserisci un nome di non più di { $max } caratteri.
household-create = Crea nucleo
household-creating = Creazione del nucleo…
household-link-title = Entra in un nucleo
household-link-label = Link di invito
household-link-open = Apri invito
household-members = Membri
household-members-loading = Caricamento dei membri…
household-member-unnamed = Qualcuno senza nome utente
household-member-you = Tu
household-role-owner = Proprietario
household-role-member = Membro
household-remove = Rimuovi
household-remove-label = Rimuovi { $name }
household-removing = Rimozione…
household-remove-title = Rimuovere { $name }?
household-remove-note = L’accesso a { $name } termina subito. Un nuovo invito permette di rientrare.
household-leave = Esci dal nucleo
household-leaving = Uscita…
household-leave-title = Uscire da { $name }?
household-leave-note = Il tuo accesso termina subito. Un nuovo invito ti permette di rientrare.
household-leave-last-note = Sei l’unico membro, quindi il nucleo verrà eliminato. Non si può annullare.
household-cancel = Annulla
household-invites-note = Ogni link fa entrare una sola volta una persona che ha un account. Invialo come preferisci.
info-joined = Sei entrato in { $name }.
info-no-longer-member = Non sei più membro di { $name }.

## A household invite that was opened

join-title = { $name } ti invita in { $household }
join-title-unnamed = Hai un invito per { $household }
join-note = Accetta per condividere questo nucleo con i suoi membri.
join-sign-in-open = Accedi o crea un account per rispondere.
join-sign-in-invite = Accedi per rispondere. Senza account, chiedi un invito a chi amministra questo server, poi torna a questo link.
join-accept = Accetta
join-decline = Rifiuta
join-open-app = Apri nell’app
join-joining = Ingresso in corso…
join-unchecked = Non è stato possibile controllare l’invito. Apri di nuovo il link per riprovare.

## Attività
tasks-someone = Qualcuno
# $title è il titolo dell’attività.
tasks-complete = Segna «{ $title }» come fatta
tasks-reopen = Segna «{ $title }» come non fatta
tasks-sync-offline = Sei offline. Le modifiche vengono salvate su questo dispositivo.
# $count è un numero intero di modifiche.
tasks-sync-offline-waiting = { $count ->
    [one] Sei offline. { $count } modifica verrà inviata quando tornerai online.
   *[other] Sei offline. { $count } modifiche verranno inviate quando tornerai online.
}
tasks-sync-waiting = { $count ->
    [one] Invio di { $count } modifica…
   *[other] Invio di { $count } modifiche…
}
error-task-refused = Il server non ha accettato una modifica a un’attività, che è stata scartata. { $reason }
error-task-title = Un’attività ha bisogno di un titolo da 1 a 200 caratteri.
error-task-note = Una nota può avere fino a 2000 caratteri.
error-task-due = Il giorno di scadenza non è una data.
error-task-assignee = Solo un membro della famiglia può ricevere un’attività, e un’attività personale non ha nessuno a cui assegnarla.
tasks-add-heading = Nuova attività
tasks-field-title = Titolo
tasks-field-note = Nota
tasks-field-due = Giorno di scadenza
tasks-due-hint = Scrivi il giorno così: 2026-12-24
tasks-field-assignee = Assegnata a
tasks-assignee-nobody = Nessuno
tasks-add = Aggiungi attività
tasks-cancel = Annulla
# $date è un giorno, scritto secondo la regione.
tasks-due = Scade { $date }
# $name è il nome utente di una persona.
tasks-for = Per { $name }
tasks-overdue = In ritardo
tasks-waiting = Non ancora inviata
tasks-empty-home-title = Ancora nessuna attività qui
tasks-empty-home-note = Aggiungi la prima qui sopra. Funziona anche senza connessione.
tasks-empty-today-title = Niente in scadenza oggi
tasks-empty-today-note = Qui compaiono le attività aperte in scadenza oggi o prima, di tutti i tuoi spazi.

## Contatti
contacts-heading = Contatti
contacts-search = Cerca contatti
contacts-add-heading = Nuovo contatto
contacts-edit-heading = Modifica contatto
contacts-field-name = Nome
contacts-field-role = Ruolo
contacts-field-phone = Telefono
contacts-field-email = E-mail
contacts-field-note = Nota
contacts-add = Aggiungi contatto
contacts-save = Salva
contacts-cancel = Annulla
contacts-edit = Modifica
contacts-delete = Elimina
contacts-call-short = Chiama
contacts-write-short = E-mail
# $name è il nome del contatto.
contacts-call = Chiama { $name }
contacts-write = E-mail a { $name }
contacts-edit-named = Modifica { $name }
contacts-delete-named = Elimina { $name }
contacts-empty-title = Ancora nessun contatto qui
contacts-empty-note = Aggiungi qui sopra i numeri di medici, scuole e artigiani. Funziona anche senza connessione.
contacts-no-match-title = Nessun contatto trovato
contacts-no-match-note = Niente corrisponde alla tua ricerca.
error-contact-refused = Il server non ha accettato una modifica a un contatto, quindi è stata scartata. { $reason }
error-contact-name = Un contatto ha bisogno di un nome da 1 a 200 caratteri.
error-contact-email = Non è un indirizzo e-mail. Scrivilo così: nome@example.org.
error-contact-phone = Non è un numero di telefono. Usa le cifre, con un + all’inizio se vuoi.
error-contact-long = Ruolo e telefono possono avere fino a 200 caratteri, la nota fino a 2000.

## Inventario
inventory-heading = Inventario
inventory-search = Cerca nell'inventario
inventory-add-heading = Nuovo oggetto
inventory-edit-heading = Modifica oggetto
inventory-field-name = Nome
inventory-field-place = Posto
inventory-field-quantity = Quantità
inventory-field-note = Nota
inventory-add = Aggiungi oggetto
inventory-save = Salva
inventory-cancel = Annulla
inventory-edit = Modifica
inventory-delete = Elimina
# $name is the item's name.
inventory-edit-named = Modifica { $name }
inventory-delete-named = Elimina { $name }
inventory-empty-title = Qui non ci sono ancora oggetti
inventory-empty-note = Aggiungi qui sopra ciò che possiedi e dove si trova, per ritrovarlo in seguito. Funziona anche senza connessione.
inventory-no-match-title = Nessun oggetto trovato
inventory-no-match-note = Nessun risultato per la tua ricerca. Ogni parola digitata deve comparire nel nome, nel posto o nella nota.
error-item-refused = Il server non ha accettato una modifica a un oggetto, quindi è stata scartata. { $reason }
error-item-name = Un oggetto ha bisogno di un nome da 1 a 200 caratteri.
error-item-quantity = La quantità deve essere un numero intero da 1 a 1000000.
error-item-long = Il posto può avere fino a 200 caratteri e la nota fino a 2000.

## Note
error-note-refused = Il server non ha accettato una modifica a una nota, quindi è stata scartata. { $reason }
error-note-empty = Una nota ha bisogno di un titolo o di un po’ di testo.
error-note-title = Il titolo di una nota può avere fino a 200 caratteri.
error-note-text = Una nota può avere fino a 20000 caratteri.
notes-add-heading = Nuova nota
notes-field-title = Titolo
notes-field-text = Testo
notes-add = Aggiungi nota
notes-save = Salva
notes-cancel = Annulla
notes-edit = Modifica
notes-edit-heading = Modifica nota
notes-delete = Elimina
# $heading is the note's title or first line.
notes-edit-label = Modifica la nota «{ $heading }»
# $heading is the note's title or first line.
notes-delete-label = Elimina la nota «{ $heading }»
notes-search = Cerca nelle note
notes-waiting = Non ancora inviata
notes-empty-title = Qui non ci sono ancora note
notes-empty-note = Aggiungi la prima qui sopra. Funziona anche senza connessione.
notes-no-match-title = Nessuna nota corrisponde
notes-no-match-note = Prova con un’altra parola.
notes-heading = Note

## Attività ricorrenti
routine-kind-chore = Faccenda
routine-kind-maintenance = Manutenzione
routine-kind-plant = Pianta
routine-kind-pet = Animale
routine-filter-all = Tutte
routine-filter-chore = Faccende
routine-filter-maintenance = Manutenzione
routine-filter-plant = Piante
routine-filter-pet = Animali
routine-section-todo = Da fare
routine-section-later = Più tardi
# $count is a whole number of days.
routine-every = { $count ->
    [one] Ogni giorno
   *[other] Ogni { $count } giorni
}
# $count is a whole number of days.
routine-late = { $count ->
    [one] { $count } giorno di ritardo
   *[other] { $count } giorni di ritardo
}
routine-due-today = Da fare oggi
# $count is a whole number of days, 2 or more.
routine-in = { $count ->
    [one] Da fare domani
   *[other] Da fare tra { $count } giorni
}
# $date is a day, written for the locale.
routine-checked = Ultima volta: { $date }
routine-never = Mai completata
# $title is the task's title.
routine-check = Fatto: { $title }
routine-undo = Annulla: { $title }
routine-edit = Modifica: { $title }
routine-delete = Elimina: { $title }
routine-delete-button = Elimina
# $title is the task's title.
routine-delete-title = Eliminare «{ $title }»?
routine-delete-note = L'attività ricorrente viene rimossa per tutti in questo spazio. Non si può annullare.
routine-save = Salva
routine-cancel = Annulla
routine-add-heading = Nuova attività ricorrente
routine-edit-heading = Modifica attività ricorrente
routine-field-kind = Tipo
routine-field-every = Ripeti ogni (giorni)
routine-every-hint = Un numero intero da 1 a 365
routine-add = Aggiungi attività ricorrente
routine-empty-todo-title = Niente da fare
routine-empty-todo-note = Per ora qui è tutto a posto.
routine-empty-later-title = Niente per dopo
routine-empty-later-note = Le attività completate aspettano qui finché non tornano in scadenza.
error-task-interval = Un’attività ricorrente si ripete ogni 1–365 giorni.

## Calendario condiviso
# $date è un giorno scritto per esteso, $count il numero di voci.
calendar-day-label = { $count ->
    [0] { $date }, nessuna voce
    [one] { $date }, { $count } voce
   *[other] { $date }, { $count } voci
}
calendar-color-recipes = Rosso
calendar-color-cooking = Ambra
calendar-color-money = Verde
calendar-color-home = Viola
error-entry-refused = Il server non ha accettato una modifica a una voce del calendario, che è stata scartata. { $reason }
error-entry-title = Una voce ha bisogno di un titolo da 1 a 200 caratteri e di una casa di cui fai parte.
error-entry-color = Scegli uno dei colori proposti.
error-entry-day = Il giorno non è una data.
calendar-heading = Calendario
calendar-previous = Mese precedente
calendar-next = Mese successivo
calendar-go-today = Vai a oggi
calendar-today = Oggi
calendar-tomorrow = Domani
calendar-add-heading = Nuova voce
calendar-edit-heading = Modifica voce
calendar-field-title = Titolo
calendar-field-color = Colore
calendar-field-day = Giorno
calendar-field-space = Calendario
calendar-space-fixed = Il calendario non potrà essere cambiato in seguito.
calendar-add = Aggiungi voce
calendar-save = Salva
calendar-cancel = Annulla
calendar-edit = Modifica
calendar-delete = Elimina
# $title è il titolo della voce.
calendar-edit-label = Modifica «{ $title }»
calendar-delete-label = Elimina «{ $title }»
# $name è il nome utente di una persona.
calendar-by = Di { $name }
calendar-empty-day = Niente in questo giorno.
calendar-empty-today = Niente oggi.
calendar-empty-tomorrow = Niente domani.
calendar-pick-day = Scegli un giorno per vedere le sue voci.

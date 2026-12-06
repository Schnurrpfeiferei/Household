# German. Same keys and placeholders as en.ftl.

## The language itself, as its speakers write it

language-name = Deutsch

## Formats used by the i18n crate

amount = { $code ->
    [EUR] { $sign }{ $number }{" "}€
    [GBP] { $sign }{ $number }{" "}£
    [USD] { $sign }{ $number }{" "}$
   *[other] { $sign }{ $number }{" "}{ $code }
}
duration = { $hours ->
    [0] { $minutes } Min.
   *[other] { $minutes ->
        [0] { $hours } Std.
       *[other] { $hours } Std. { $minutes } Min.
    }
}

## Shared

app-name = Household
action-dismiss = Schließen

## Connection status

status-signed-out = Abgemeldet
status-signing-in = Anmeldung läuft…
status-connecting = Verbindung wird hergestellt…
status-online = Online
status-reconnecting = Neuer Verbindungsversuch ({ $attempt })…
status-offline = Offline
status-update-required = Update erforderlich

## Errors reported by the core

error-saved-session = Die gespeicherte Sitzung konnte nicht gelesen werden.
error-sign-in-refused = E-Mail oder Passwort falsch.
error-sign-in-failed = Anmeldung fehlgeschlagen. { $reason }
error-load-channels = Kanäle konnten nicht geladen werden. { $reason }
error-load-messages = Nachrichten konnten nicht geladen werden. { $reason }
error-load-settings = Die Servereinstellungen konnten nicht geladen werden. { $reason }
error-save-settings = Die Servereinstellungen konnten nicht gespeichert werden. { $reason }
error-session-expired = Deine Sitzung ist abgelaufen. Bitte melde dich erneut an.
error-registration-closed = Dieser Server nimmt neue Konten nur mit einer Einladung an.
error-load-invites = Die Einladungen konnten nicht geladen werden. { $reason }
error-create-invite = Die Einladung konnte nicht erstellt werden. { $reason }
error-cancel-invite = Die Einladung konnte nicht zurückgezogen werden. { $reason }
error-check-invite = Der Einladungslink konnte nicht geprüft werden. { $reason }
error-invite-unknown = Dieser Einladungslink ist ungültig.
error-invite-used = Dieser Einladungslink wurde bereits verwendet.
error-invite-expired = Dieser Einladungslink ist abgelaufen.
error-invite-cancelled = Dieser Einladungslink wurde zurückgezogen.
error-load-households = Deine Haushalte konnten nicht geladen werden. { $reason }
error-create-household = Der Haushalt konnte nicht erstellt werden. { $reason }
error-remove-member = Die Mitglieder konnten nicht geändert werden. { $reason }
error-accept-invite = Die Einladung konnte nicht angenommen werden. { $reason }
error-not-an-invite-link = Das ist kein Einladungslink für einen Haushalt.
error-owner-must-stay = Solange nur du den Haushalt leitest, kannst du erst austreten, wenn die anderen Mitglieder entfernt sind.
error-not-owner = Das darf nur die Leitung des Haushalts.
error-email-taken = Diese E-Mail-Adresse ist bereits registriert.
error-invalid-email = Das ist keine E-Mail-Adresse.
error-weak-password = Das Passwort braucht 8 bis 256 Zeichen.
error-password-refused = Das aktuelle Passwort ist falsch.
info-password-changed = Dein Passwort wurde geändert. Andere Geräte wurden abgemeldet.
error-message-limit = Nachrichten dürfen höchstens { $max } Zeichen lang sein.
error-update-required = Diese App und der Server nutzen verschiedene Protokollversionen. Bitte aktualisiere die App.
error-unknown-channel = Diesen Kanal gibt es nicht.
error-empty-message = Die Nachricht ist leer.
error-message-too-long = Die Nachricht ist zu lang.
error-rate-limited = Du sendest Nachrichten zu schnell.
error-bad-request = Der Server hat die Anfrage nicht verstanden.
error-server = Der Server hat einen Fehler gemeldet.
reason-unreachable = Der Server ist nicht erreichbar.
reason-status = Der Server hat mit Fehler { $status } geantwortet.
reason-unreadable = Die Antwort des Servers konnte nicht gelesen werden.

## Sign-in

login-email = E-Mail
login-password = Passwort
login-password-hint = Mindestens 8 Zeichen.
login-register = Konto erstellen
login-creating = Konto wird erstellt …
login-to-register = Neu hier? Konto erstellen
login-to-sign-in = Schon ein Konto? Anmelden
login-first-account = Das erste Konto auf einem Server wird dessen Admin.
login-sign-in = Anmelden
login-signing-in = Anmeldung läuft…

## Navigation and screens

nav-areas = Bereiche
nav-search = Suchen
nav-add = Hinzufügen
area-today = Heute
area-kitchen = Küche
area-money = Geld
area-home = Zuhause
screen-settings = Einstellungen
screen-appearance = Darstellung
screen-about = Über die App
screen-admin = Server
action-back-to-settings = Zurück zu den Einstellungen
action-back-to-home = Zurück zur Übersicht
home-section-tasks = Aufgaben
home-section-contacts = Kontakte
home-section-inventory = Inventar
home-section-notes = Notizen
home-section-routines = Routinen
home-section-calendar = Kalender

today-empty-title = Für heute steht noch nichts an
today-empty-note = Was fällig ist, erscheint hier. Noch fügt keine Funktion etwas hinzu.
kitchen-empty-title = Die Küche ist leer
kitchen-empty-note = Rezepte, Essenspläne und Einkaufen gibt es noch nicht.
money-empty-title = Noch keine Geldsachen
money-empty-note = Ausgaben, Budgets und Rechnungen gibt es noch nicht.
home-empty-title = Zuhause ist noch nichts los
home-empty-note = Aufgaben, Kalender und Notizen gibt es noch nicht.

admin-registration = Registrierung
admin-registration-note = Wer auf diesem Server ein Konto anlegen darf.
admin-registration-open = Offen
admin-registration-open-note = Alle, die diesen Server erreichen, können ein Konto anlegen.
admin-registration-invite = Nur mit Einladung
admin-registration-invite-note = Neue Konten brauchen einen Einladungslink.
admin-registration-now-open = Aktuelle Einstellung: offen.
admin-registration-now-invite = Aktuelle Einstellung: nur mit Einladung.
admin-registration-loading = Die aktuelle Einstellung wird geladen…
admin-registration-saving = Wird gespeichert…
admin-registration-unknown = Die aktuelle Einstellung ist nicht bekannt.
admin-invites = Einladungen
admin-invites-note = Mit jedem Link kann eine Person einmal ein Konto anlegen. Verschicke ihn, wie du möchtest.
admin-invite-validity = Der Link gilt
# $count is a whole number of days.
admin-invite-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}
admin-invite-create = Einladungslink erstellen
admin-invite-creating = Der Link wird erstellt…
admin-invite-new = Neuer Einladungslink
admin-invite-new-note = Kopiere ihn jetzt. Er kann nicht noch einmal angezeigt werden.
admin-invite-copy = Link kopieren
admin-invite-copied = Link kopiert.
admin-invite-copy-failed = Kopieren nicht möglich. Markiere den Link und kopiere ihn selbst.
admin-invites-open = Offene Einladungen
admin-invites-none = Es gibt keine offenen Einladungen.
admin-invites-loading = Die Einladungen werden geladen…
admin-invites-unknown = Die offenen Einladungen sind nicht bekannt.
# $date is a formatted date and time.
admin-invite-created = Erstellt: { $date }
admin-invite-expires = Läuft ab: { $date }
admin-invite-cancel = Einladung zurückziehen
admin-invite-cancel-label = Einladung zurückziehen, erstellt: { $date }
admin-invite-cancelling = Wird zurückgezogen…

## An invite link that was opened: only on the web

invite-title = Einladung
invite-checking = Der Einladungslink wird geprüft…
invite-welcome = Du bist eingeladen. Lege dein Konto an.
invite-signed-in = Du bist angemeldet. Ein Einladungslink ist für ein neues Konto: Melde dich ab, um ihn zu nutzen.
invite-ask-again = Bitte die Person, die ihn geschickt hat, um einen neuen.

not-found-title = Seite nicht gefunden
not-found-note = Unter dieser Adresse gibt es nichts.
not-found-home = Zur Startseite

## Settings

settings-appearance = Darstellung
appearance-system = System
appearance-light = Hell
appearance-dark = Dunkel
settings-saved-on-device = Auf diesem Gerät gespeichert.
settings-profile-note = Name, Foto, Sprache, Passwort und Abmelden.
settings-appearance-note = Hell oder dunkel, auf diesem Gerät.
settings-server-note = Registrierung und Einladungen für diesen Server.
settings-about-note = Schriftlizenzen.
settings-households-note = Erstelle einen Haushalt, tritt einem per Link bei und sieh, wer dazugehört.
settings-font-licences = Schriftlizenzen
settings-hide-font-licences = Schriftlizenzen ausblenden
settings-sign-out = Abmelden
settings-password = Passwort
settings-current-password = Aktuelles Passwort
settings-new-password = Neues Passwort
settings-change-password = Passwort ändern
settings-changing-password = Passwort wird geändert …
settings-fonts = Schriften:
licence-newsreader = Lizenz von Newsreader
licence-figtree = Lizenz von Figtree
licence-missing = Der Lizenztext { $file } fehlt in diesem Build.


## Text the operating system shows

ios-local-network-usage = Verbindet sich mit deinem Haushaltsserver.

error-load-profile = Dein Profil konnte nicht geladen werden. { $reason }
error-save-profile = Dein Profil konnte nicht gespeichert werden. { $reason }
info-profile-saved = Dein Profil wurde gespeichert.
error-handle-rules = Ein Benutzername hat 3 bis 30 Zeichen: a bis z, Ziffern und Unterstriche.
error-handle-taken = Dieser Benutzername ist schon vergeben. Versuch einen anderen.
error-first-name-missing = Gib deinen Vornamen ein.
error-name-unusable = Ein Name hat höchstens 100 Zeichen und keine Zeilenumbrüche.
error-birthday-invalid = Gib ein Datum ab 1900 ein, als Jahr-Monat-Tag.
error-birthday-future = Ein Geburtstag kann nicht in der Zukunft liegen.
error-picture-too-large = Dieses Bild ist zu groß. Wähle eines bis 5 MB.
error-not-an-image = Diese Datei ist kein JPEG-, PNG- oder WebP-Bild.
error-file-unreadable = Die Datei konnte nicht gelesen werden.
screen-profile = Profil
onboarding-welcome-title = Hallo und willkommen.
onboarding-welcome-note = Ein paar Fragen, um dein Profil einzurichten. Das dauert etwa eine Minute.
onboarding-start = Los geht’s
onboarding-progress = Schritt { $number } von { $total }
onboarding-back = Zurück
onboarding-skip = Überspringen
onboarding-continue = Weiter
onboarding-handle-title = Wähle einen Benutzernamen
onboarding-handle-note = Das ist das Einzige, was andere von dir sehen.
onboarding-name-title = Wie heißt du?
onboarding-private-note = Nur du kannst das sehen.
onboarding-region-note = Von deinem Gerät übernommen. Ändere, was nicht passt.
onboarding-picture-title = Füge ein Bild hinzu
onboarding-picture-note = Nur du kannst es sehen. Ohne Bild werden deine Initialen gezeigt.
onboarding-birthday-title = Wann hast du Geburtstag?
onboarding-done-title = Alles erledigt!
onboarding-done-note = Dein Profil ist gespeichert, @{ $handle }. Du kannst es jederzeit auf deiner Profilseite ändern.
onboarding-enter = Zu Household
profile-loading = Dein Profil wird geladen…
profile-handle = Benutzername
profile-handle-hint = 3 bis 30 Zeichen: a bis z, Ziffern und _. Großbuchstaben werden klein geschrieben.
profile-first-name = Vorname
profile-middle-name = Zweiter Vorname
profile-surname = Nachname
profile-birthday = Geburtstag
profile-optional = { $label } (optional)
profile-birthday-hint = Jahr-Monat-Tag, zum Beispiel { $example }.
profile-choose-date = Datum wählen
profile-ok = OK
profile-cancel = Abbrechen
profile-remove-birthday = Geburtstag entfernen
profile-save = Profil speichern
profile-saving = Wird gespeichert…
profile-picture = Profilbild
profile-your-photo = Dein Foto
profile-your-initials = Deine Initialen: { $initials }
profile-upload = Foto hochladen
profile-replace = Foto ersetzen
profile-remove-photo = Foto entfernen
profile-uploading = Das Bild wird gespeichert…
profile-picture-hint = JPEG, PNG oder WebP, bis 5 MB.
profile-region = Sprache und Region
profile-region-note = Änderungen werden sofort gespeichert und gelten auf all deinen Geräten.
region-language = App-Sprache
region-format = Datums- und Zahlenformat
region-currency = Währung
region-first-weekday = Erster Wochentag
region-from-device = Von deinem Gerät
region-use-device = Geräteeinstellung verwenden
weekday-monday = Montag
weekday-tuesday = Dienstag
weekday-wednesday = Mittwoch
weekday-thursday = Donnerstag
weekday-friday = Freitag
weekday-saturday = Samstag
weekday-sunday = Sonntag
currency-eur = Euro
currency-usd = US-Dollar
currency-gbp = Britisches Pfund
currency-chf = Schweizer Franken
currency-aud = Australischer Dollar
currency-brl = Brasilianischer Real
currency-cad = Kanadischer Dollar
currency-cny = Chinesischer Yuan
currency-czk = Tschechische Krone
currency-dkk = Dänische Krone
currency-huf = Ungarischer Forint
currency-inr = Indische Rupie
currency-jpy = Japanischer Yen
currency-mxn = Mexikanischer Peso
currency-nok = Norwegische Krone
currency-nzd = Neuseeland-Dollar
currency-pln = Polnischer Złoty
currency-sek = Schwedische Krone
currency-try = Türkische Lira
currency-zar = Südafrikanischer Rand

## Households and spaces

screen-household = Haushalt
space-switch = Bereich
space-personal = Persönlich
space-loading = Wird geladen…
space-new = Neuer Haushalt oder per Link beitreten
space-current = Bereich: { $name }
household-create-title = Neuer Haushalt
household-create-note = In einem Haushalt teilt ihr Dinge miteinander. Du übernimmst die Leitung.
household-name = Name
household-name-error = Gib einen Namen mit höchstens { $max } Zeichen ein.
household-create = Haushalt erstellen
household-creating = Haushalt wird erstellt…
household-link-title = Einem Haushalt beitreten
household-link-label = Einladungslink
household-link-open = Einladung öffnen
household-members = Mitglieder
household-members-loading = Mitglieder werden geladen…
household-member-unnamed = Jemand ohne Benutzernamen
household-member-you = Du
household-role-owner = Leitung
household-role-member = Mitglied
household-remove = Entfernen
household-remove-label = { $name } entfernen
household-removing = Wird entfernt…
household-remove-title = { $name } entfernen?
household-remove-note = Der Zugriff auf { $name } endet sofort. Eine neue Einladung macht den Beitritt wieder möglich.
household-leave = Haushalt verlassen
household-leaving = Wird verlassen…
household-leave-title = { $name } verlassen?
household-leave-note = Dein Zugriff endet sofort. Mit einer neuen Einladung kannst du wieder beitreten.
household-leave-last-note = Du bist das einzige Mitglied, daher wird der Haushalt gelöscht. Das lässt sich nicht rückgängig machen.
household-cancel = Abbrechen
household-invites-note = Mit jedem Link kann eine Person mit Konto einmal beitreten. Verschicke ihn, wie du magst.
info-joined = Du bist { $name } beigetreten.
info-no-longer-member = Du bist kein Mitglied von { $name } mehr.

## A household invite that was opened

join-title = { $name } lädt dich zu { $household } ein
join-title-unnamed = Du bist zu { $household } eingeladen
join-note = Nimm an, um diesen Haushalt mit seinen Mitgliedern zu teilen.
join-sign-in-open = Melde dich an oder erstelle ein Konto, um zu antworten.
join-sign-in-invite = Melde dich an, um zu antworten. Ohne Konto bitte die Administration dieses Servers um eine Einladung und komm dann zu diesem Link zurück.
join-accept = Annehmen
join-decline = Ablehnen
join-open-app = In der App öffnen
join-joining = Beitritt läuft…
join-unchecked = Die Einladung konnte nicht geprüft werden. Öffne den Link erneut, um es noch einmal zu versuchen.

## Aufgaben
tasks-someone = Jemand
# $title ist der Titel der Aufgabe.
tasks-complete = „{ $title }“ als erledigt markieren
tasks-reopen = „{ $title }“ als nicht erledigt markieren
tasks-sync-offline = Du bist offline. Änderungen werden auf diesem Gerät gespeichert.
# $count ist eine ganze Zahl von Änderungen.
tasks-sync-offline-waiting = { $count ->
    [one] Du bist offline. { $count } Änderung wird gesendet, sobald du wieder online bist.
   *[other] Du bist offline. { $count } Änderungen werden gesendet, sobald du wieder online bist.
}
tasks-sync-waiting = { $count ->
    [one] { $count } Änderung wird gesendet …
   *[other] { $count } Änderungen werden gesendet …
}
error-task-refused = Der Server hat eine Änderung an einer Aufgabe nicht angenommen, sie wurde verworfen. { $reason }
error-task-title = Eine Aufgabe braucht einen Titel mit 1 bis 200 Zeichen.
error-task-note = Eine Notiz darf bis zu 2000 Zeichen haben.
error-task-due = Der Fälligkeitstag ist kein Datum.
error-task-assignee = Nur ein Mitglied des Haushalts kann eine Aufgabe bekommen, und eine persönliche Aufgabe hat niemanden, dem sie zugewiesen werden kann.
tasks-add-heading = Neue Aufgabe
tasks-field-title = Titel
tasks-field-note = Notiz
tasks-field-due = Fälligkeitstag
tasks-due-hint = Schreibe den Tag so: 2026-12-24
tasks-field-assignee = Zugewiesen an
tasks-assignee-nobody = Niemand
tasks-add = Aufgabe hinzufügen
tasks-cancel = Abbrechen
# $date ist ein Tag, für die Region geschrieben.
tasks-due = Fällig { $date }
# $name ist der Handle einer Person.
tasks-for = Für { $name }
tasks-overdue = Überfällig
tasks-waiting = Noch nicht gesendet
tasks-empty-home-title = Hier gibt es noch keine Aufgaben
tasks-empty-home-note = Füge oben die erste hinzu. Das geht auch ohne Verbindung.
tasks-empty-today-title = Heute ist nichts fällig
tasks-empty-today-note = Offene Aufgaben, die heute oder früher fällig sind, erscheinen hier aus allen deinen Bereichen.

## Kontakte
contacts-heading = Kontakte
contacts-search = Kontakte durchsuchen
contacts-add-heading = Neuer Kontakt
contacts-edit-heading = Kontakt bearbeiten
contacts-field-name = Name
contacts-field-role = Rolle
contacts-field-phone = Telefon
contacts-field-email = E-Mail
contacts-field-note = Notiz
contacts-add = Kontakt hinzufügen
contacts-save = Speichern
contacts-cancel = Abbrechen
contacts-edit = Bearbeiten
contacts-delete = Löschen
contacts-call-short = Anrufen
contacts-write-short = E-Mail
# $name ist der Name des Kontakts.
contacts-call = Anrufen: { $name }
contacts-write = E-Mail an { $name }
contacts-edit-named = Bearbeiten: { $name }
contacts-delete-named = Löschen: { $name }
contacts-empty-title = Hier gibt es noch keine Kontakte
contacts-empty-note = Füge oben die Nummern von Ärzten, Schulen und Handwerkern hinzu. Das geht auch ohne Verbindung.
contacts-no-match-title = Kein Kontakt gefunden
contacts-no-match-note = Zu deiner Suche passt nichts.
error-contact-refused = Der Server hat eine Änderung an einem Kontakt nicht angenommen, sie wurde verworfen. { $reason }
error-contact-name = Ein Kontakt braucht einen Namen mit 1 bis 200 Zeichen.
error-contact-email = Das ist keine E-Mail-Adresse. Schreibe sie so: name@example.org.
error-contact-phone = Das ist keine Telefonnummer. Nutze Ziffern, gern mit einem + am Anfang.
error-contact-long = Rolle und Telefonnummer dürfen bis zu 200 Zeichen haben, die Notiz bis zu 2000.

## Inventar
inventory-heading = Inventar
inventory-search = Inventar durchsuchen
inventory-add-heading = Neuer Gegenstand
inventory-edit-heading = Gegenstand bearbeiten
inventory-field-name = Name
inventory-field-place = Ort
inventory-field-quantity = Anzahl
inventory-field-note = Notiz
inventory-add = Gegenstand hinzufügen
inventory-save = Speichern
inventory-cancel = Abbrechen
inventory-edit = Bearbeiten
inventory-delete = Löschen
# $name is the item's name.
inventory-edit-named = Bearbeiten: { $name }
inventory-delete-named = Löschen: { $name }
inventory-empty-title = Hier gibt es noch keine Gegenstände
inventory-empty-note = Füge oben hinzu, was du besitzt und wo es liegt, damit du es später findest. Das geht auch ohne Verbindung.
inventory-no-match-title = Kein Gegenstand gefunden
inventory-no-match-note = Zu deiner Suche passt nichts. Jedes Wort, das du eingibst, muss in Name, Ort oder Notiz vorkommen.
error-item-refused = Der Server hat eine Änderung an einem Gegenstand nicht angenommen, sie wurde verworfen. { $reason }
error-item-name = Ein Gegenstand braucht einen Namen mit 1 bis 200 Zeichen.
error-item-quantity = Die Anzahl muss eine ganze Zahl von 1 bis 1000000 sein.
error-item-long = Der Ort darf bis zu 200 Zeichen haben, die Notiz bis zu 2000.

## Notizen
error-note-refused = Der Server hat eine Änderung an einer Notiz nicht angenommen, sie wurde verworfen. { $reason }
error-note-empty = Eine Notiz braucht einen Titel oder etwas Text.
error-note-title = Der Titel einer Notiz darf bis zu 200 Zeichen haben.
error-note-text = Eine Notiz darf bis zu 20000 Zeichen haben.
notes-add-heading = Neue Notiz
notes-field-title = Titel
notes-field-text = Text
notes-add = Notiz hinzufügen
notes-save = Speichern
notes-cancel = Abbrechen
notes-edit = Bearbeiten
notes-edit-heading = Notiz bearbeiten
notes-delete = Löschen
# $heading is the note's title or first line.
notes-edit-label = Notiz „{ $heading }“ bearbeiten
# $heading is the note's title or first line.
notes-delete-label = Notiz „{ $heading }“ löschen
notes-search = Notizen durchsuchen
notes-waiting = Noch nicht gesendet
notes-empty-title = Hier gibt es noch keine Notizen
notes-empty-note = Füge oben die erste hinzu. Das geht auch ohne Verbindung.
notes-no-match-title = Keine Notiz passt
notes-no-match-note = Versuche ein anderes Wort.
notes-heading = Notizen

## Wiederkehrende Aufgaben
routine-kind-chore = Hausarbeit
routine-kind-maintenance = Wartung
routine-kind-plant = Pflanze
routine-kind-pet = Haustier
routine-filter-all = Alle
routine-filter-chore = Hausarbeit
routine-filter-maintenance = Wartung
routine-filter-plant = Pflanzen
routine-filter-pet = Haustiere
routine-section-todo = Zu erledigen
routine-section-later = Später
# $count is a whole number of days.
routine-every = { $count ->
    [one] Jeden Tag
   *[other] Alle { $count } Tage
}
# $count is a whole number of days.
routine-late = { $count ->
    [one] { $count } Tag überfällig
   *[other] { $count } Tage überfällig
}
routine-due-today = Heute fällig
# $count is a whole number of days, 2 or more.
routine-in = { $count ->
    [one] Morgen fällig
   *[other] In { $count } Tagen fällig
}
# $date is a day, written for the locale.
routine-checked = Zuletzt erledigt am { $date }
routine-never = Noch nie erledigt
# $title is the task's title.
routine-check = Erledigt: { $title }
routine-undo = Zurücknehmen: { $title }
routine-edit = Bearbeiten: { $title }
routine-delete = Löschen: { $title }
routine-delete-button = Löschen
# $title is the task's title.
routine-delete-title = „{ $title }“ löschen?
routine-delete-note = Die wiederkehrende Aufgabe wird für alle in diesem Bereich entfernt. Das lässt sich nicht rückgängig machen.
routine-save = Speichern
routine-cancel = Abbrechen
routine-add-heading = Neue wiederkehrende Aufgabe
routine-edit-heading = Wiederkehrende Aufgabe bearbeiten
routine-field-kind = Art
routine-field-every = Wiederholen alle (Tage)
routine-every-hint = Eine ganze Zahl von 1 bis 365
routine-add = Wiederkehrende Aufgabe hinzufügen
routine-empty-todo-title = Nichts zu tun
routine-empty-todo-note = Hier ist vorerst alles erledigt.
routine-empty-later-title = Nichts für später
routine-empty-later-note = Abgehakte Aufgaben warten hier, bis sie wieder fällig sind.
error-task-interval = Eine wiederkehrende Aufgabe wiederholt sich alle 1 bis 365 Tage.

## Gemeinsamer Kalender
# $date ist ein ausgeschriebener Tag, $count die Zahl der Einträge.
calendar-day-label = { $count ->
    [0] { $date }, keine Einträge
    [one] { $date }, { $count } Eintrag
   *[other] { $date }, { $count } Einträge
}
calendar-color-recipes = Rot
calendar-color-cooking = Bernstein
calendar-color-money = Grün
calendar-color-home = Violett
error-entry-refused = Der Server hat eine Änderung an einem Kalendereintrag nicht angenommen, sie wurde verworfen. { $reason }
error-entry-title = Ein Eintrag braucht einen Titel mit 1 bis 200 Zeichen und einen Haushalt, dem du angehörst.
error-entry-color = Wähle eine der angebotenen Farben.
error-entry-day = Der Tag ist kein Datum.
calendar-heading = Kalender
calendar-previous = Vorheriger Monat
calendar-next = Nächster Monat
calendar-go-today = Zu heute springen
calendar-today = Heute
calendar-tomorrow = Morgen
calendar-add-heading = Neuer Eintrag
calendar-edit-heading = Eintrag bearbeiten
calendar-field-title = Titel
calendar-field-color = Farbe
calendar-field-day = Tag
calendar-field-space = Kalender
calendar-space-fixed = Der Kalender lässt sich später nicht mehr ändern.
calendar-add = Eintrag hinzufügen
calendar-save = Speichern
calendar-cancel = Abbrechen
calendar-edit = Bearbeiten
calendar-delete = Löschen
# $title ist der Titel des Eintrags.
calendar-edit-label = „{ $title }“ bearbeiten
calendar-delete-label = „{ $title }“ löschen
# $name ist der Handle einer Person.
calendar-by = Von { $name }
calendar-empty-day = An diesem Tag steht nichts an.
calendar-empty-today = Heute steht nichts an.
calendar-empty-tomorrow = Morgen steht nichts an.
calendar-pick-day = Wähle einen Tag, um seine Einträge zu sehen.

# French. Same keys and placeholders as en.ftl.

## The language itself, as its speakers write it

language-name = Français

## Formats used by the i18n crate

amount = { $code ->
    [EUR] { $sign }{ $number }{" "}€
    [GBP] { $sign }{ $number }{" "}£GB
    [USD] { $sign }{ $number }{" "}$US
   *[other] { $sign }{ $number }{" "}{ $code }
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
action-dismiss = Fermer

## Connection status

status-signed-out = Déconnecté
status-signing-in = Connexion en cours…
status-connecting = Connexion au serveur…
status-online = En ligne
status-reconnecting = Reconnexion (tentative { $attempt })…
status-offline = Hors ligne
status-update-required = Mise à jour nécessaire

## Errors reported by the core

error-saved-session = Impossible de lire la session enregistrée.
error-sign-in-refused = E-mail ou mot de passe incorrect.
error-sign-in-failed = Échec de la connexion. { $reason }
error-load-channels = Impossible de charger les canaux. { $reason }
error-load-messages = Impossible de charger les messages. { $reason }
error-load-settings = Impossible de charger les réglages du serveur. { $reason }
error-save-settings = Impossible d’enregistrer les réglages du serveur. { $reason }
error-session-expired = Ta session a expiré. Reconnecte-toi.
error-registration-closed = Ce serveur n’accepte de nouveaux comptes que sur invitation.
error-load-invites = Impossible de charger les invitations. { $reason }
error-create-invite = Impossible de créer l’invitation. { $reason }
error-cancel-invite = Impossible d’annuler l’invitation. { $reason }
error-check-invite = Impossible de vérifier le lien d’invitation. { $reason }
error-invite-unknown = Ce lien d’invitation n’est pas valide.
error-invite-used = Ce lien d’invitation a déjà été utilisé.
error-invite-expired = Ce lien d’invitation a expiré.
error-invite-cancelled = Ce lien d’invitation a été annulé.
error-load-households = Impossible de charger vos foyers. { $reason }
error-create-household = Impossible de créer le foyer. { $reason }
error-remove-member = Impossible de modifier les membres. { $reason }
error-accept-invite = Impossible d’accepter l’invitation. { $reason }
error-not-an-invite-link = Ce n’est pas un lien d’invitation à un foyer.
error-owner-must-stay = En tant que seul propriétaire, vous pourrez partir une fois les autres membres retirés.
error-not-owner = Seul un propriétaire du foyer peut le faire.
error-email-taken = Cet e-mail est déjà enregistré.
error-invalid-email = Ce n’est pas une adresse e-mail.
error-weak-password = Le mot de passe doit comporter de 8 à 256 caractères.
error-password-refused = Le mot de passe actuel est incorrect.
info-password-changed = Votre mot de passe a été changé. Les autres appareils sont déconnectés.
error-message-limit = Les messages sont limités à { $max } caractères.
error-update-required = Cette app et le serveur utilisent des versions de protocole différentes. Mets l’app à jour.
error-unknown-channel = Ce canal n’existe pas.
error-empty-message = Le message est vide.
error-message-too-long = Le message est trop long.
error-rate-limited = Tu envoies des messages trop vite.
error-bad-request = Le serveur n’a pas compris la demande.
error-server = Le serveur a signalé une erreur.
reason-unreachable = Le serveur est injoignable.
reason-status = Le serveur a répondu avec l’erreur { $status }.
reason-unreadable = La réponse du serveur est illisible.

## Sign-in

login-email = E-mail
login-password = Mot de passe
login-password-hint = Au moins 8 caractères.
login-register = Créer un compte
login-creating = Création du compte…
login-to-register = Nouveau ? Créez un compte
login-to-sign-in = Déjà un compte ? Connectez-vous
login-first-account = Le premier compte d’un serveur en devient l’administrateur.
login-sign-in = Se connecter
login-signing-in = Connexion en cours…

## Navigation and screens

nav-areas = Espaces
nav-search = Rechercher
nav-add = Ajouter
area-today = Aujourd’hui
area-kitchen = Cuisine
area-money = Argent
area-home = Maison
screen-settings = Réglages
screen-appearance = Apparence
screen-about = À propos
screen-admin = Serveur
action-back-to-settings = Retour aux réglages
action-back-to-home = Retour à l'aperçu
home-section-tasks = Tâches
home-section-contacts = Contacts
home-section-inventory = Inventaire
home-section-notes = Notes
home-section-routines = Routines
home-section-calendar = Calendrier

today-empty-title = Rien pour aujourd’hui
today-empty-note = Ce qui est à faire apparaîtra ici. Aucune fonction n’ajoute encore rien.
kitchen-empty-title = La cuisine est vide
kitchen-empty-note = Les recettes, les menus et les courses ne sont pas encore là.
money-empty-title = Pas encore de questions d’argent
money-empty-note = Les dépenses, les budgets et les factures ne sont pas encore là.
home-empty-title = Rien à la maison pour l’instant
home-empty-note = Les tâches, le calendrier et les notes ne sont pas encore là.

admin-registration = Inscription
admin-registration-note = Qui peut créer un compte sur ce serveur.
admin-registration-open = Ouverte
admin-registration-open-note = Toute personne qui peut joindre ce serveur peut créer un compte.
admin-registration-invite = Sur invitation
admin-registration-invite-note = Les nouveaux comptes nécessitent un lien d’invitation.
admin-registration-now-open = Réglage actuel : ouverte.
admin-registration-now-invite = Réglage actuel : sur invitation.
admin-registration-loading = Chargement du réglage actuel…
admin-registration-saving = Enregistrement…
admin-registration-unknown = Le réglage actuel n’est pas connu.
admin-invites = Invitations
admin-invites-note = Chaque lien permet à une personne de créer un compte, une seule fois. Envoyez-le comme vous voulez.
admin-invite-validity = Le lien fonctionne pendant
# $count is a whole number of days.
admin-invite-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}
admin-invite-create = Créer un lien d’invitation
admin-invite-creating = Création du lien…
admin-invite-new = Nouveau lien d’invitation
admin-invite-new-note = Copiez-le maintenant. Il ne pourra plus être affiché.
admin-invite-copy = Copier le lien
admin-invite-copied = Lien copié.
admin-invite-copy-failed = Copie impossible. Sélectionnez le lien et copiez-le vous-même.
admin-invites-open = Invitations ouvertes
admin-invites-none = Aucune invitation ouverte.
admin-invites-loading = Chargement des invitations…
admin-invites-unknown = Les invitations ouvertes ne sont pas connues.
# $date is a formatted date and time.
admin-invite-created = Créée le { $date }
admin-invite-expires = Expire le { $date }
admin-invite-cancel = Annuler l’invitation
admin-invite-cancel-label = Annuler l’invitation créée le { $date }
admin-invite-cancelling = Annulation…

## An invite link that was opened: only on the web

invite-title = Invitation
invite-checking = Vérification du lien d’invitation…
invite-welcome = Vous êtes invité. Créez votre compte.
invite-signed-in = Vous êtes connecté. Un lien d’invitation sert à créer un nouveau compte : déconnectez-vous pour l’utiliser.
invite-ask-again = Demandez-en un nouveau à la personne qui vous l’a envoyé.

not-found-title = Page introuvable
not-found-note = Il n’y a rien à cette adresse.
not-found-home = Aller à la page d’accueil

## Settings

settings-appearance = Apparence
appearance-system = Système
appearance-light = Clair
appearance-dark = Sombre
settings-saved-on-device = Enregistré sur cet appareil.
settings-profile-note = Nom, photo, langue, mot de passe et déconnexion.
settings-appearance-note = Clair ou sombre, sur cet appareil.
settings-server-note = Inscription et invitations de ce serveur.
settings-about-note = Licences des polices.
settings-households-note = Créez un foyer, rejoignez-en un avec un lien et voyez qui en fait partie.
settings-font-licences = Licences des polices
settings-hide-font-licences = Masquer les licences des polices
settings-sign-out = Se déconnecter
settings-password = Mot de passe
settings-current-password = Mot de passe actuel
settings-new-password = Nouveau mot de passe
settings-change-password = Changer le mot de passe
settings-changing-password = Changement du mot de passe…
settings-fonts = Polices :
licence-newsreader = Licence de Newsreader
licence-figtree = Licence de Figtree
licence-missing = Le texte de licence { $file } manque dans cette version.


## Text the operating system shows

ios-local-network-usage = Se connecte à ton serveur Household.

error-load-profile = Impossible de charger votre profil. { $reason }
error-save-profile = Impossible d’enregistrer votre profil. { $reason }
info-profile-saved = Votre profil a été enregistré.
error-handle-rules = Un pseudo compte de 3 à 30 caractères : de a à z, des chiffres et des tirets bas.
error-handle-taken = Ce pseudo est déjà pris. Essayez-en un autre.
error-first-name-missing = Saisissez votre prénom.
error-name-unusable = Un nom compte au plus 100 caractères, sans retour à la ligne.
error-birthday-invalid = Saisissez une date à partir de 1900, sous la forme année-mois-jour.
error-birthday-future = Une date de naissance ne peut pas être dans le futur.
error-picture-too-large = Cette image est trop grande. Choisissez-en une de 5 Mo au plus.
error-not-an-image = Ce fichier n’est pas une image JPEG, PNG ou WebP.
error-file-unreadable = Impossible de lire le fichier.
screen-profile = Profil
onboarding-welcome-title = Bonjour et bienvenue.
onboarding-welcome-note = Quelques questions pour créer votre profil. Cela prend environ une minute.
onboarding-start = Commencer
onboarding-progress = Étape { $number } sur { $total }
onboarding-back = Retour
onboarding-skip = Passer
onboarding-continue = Continuer
onboarding-handle-title = Choisissez un pseudo
onboarding-handle-note = C’est la seule chose que les autres voient de vous.
onboarding-name-title = Comment vous appelez-vous ?
onboarding-private-note = Vous seul pouvez le voir.
onboarding-region-note = Repris de votre appareil. Modifiez ce qui ne convient pas.
onboarding-picture-title = Ajoutez une photo
onboarding-picture-note = Vous seul pouvez la voir. Sans photo, vos initiales s’affichent.
onboarding-birthday-title = Quelle est votre date de naissance ?
onboarding-done-title = C’est terminé !
onboarding-done-note = Votre profil est enregistré, @{ $handle }. Vous pouvez le modifier à tout moment sur votre page de profil.
onboarding-enter = Aller à Household
profile-loading = Chargement de votre profil…
profile-handle = Pseudo
profile-handle-hint = De 3 à 30 caractères : de a à z, chiffres et _. Les majuscules deviennent des minuscules.
profile-first-name = Prénom
profile-middle-name = Deuxième prénom
profile-surname = Nom de famille
profile-birthday = Date de naissance
profile-optional = { $label } (facultatif)
profile-birthday-hint = Année-mois-jour, par exemple { $example }.
profile-choose-date = Choisir une date
profile-ok = OK
profile-cancel = Annuler
profile-remove-birthday = Supprimer la date de naissance
profile-save = Enregistrer le profil
profile-saving = Enregistrement…
profile-picture = Photo de profil
profile-your-photo = Votre photo
profile-your-initials = Vos initiales : { $initials }
profile-upload = Importer une photo
profile-replace = Remplacer la photo
profile-remove-photo = Supprimer la photo
profile-uploading = Enregistrement de l’image…
profile-picture-hint = JPEG, PNG ou WebP, 5 Mo au plus.
profile-region = Langue et région
profile-region-note = Les changements sont enregistrés aussitôt, sur tous vos appareils.
region-language = Langue de l’application
region-format = Format des dates et des nombres
region-currency = Devise
region-first-weekday = Premier jour de la semaine
region-from-device = De votre appareil
region-use-device = Utiliser le réglage de l’appareil
weekday-monday = Lundi
weekday-tuesday = Mardi
weekday-wednesday = Mercredi
weekday-thursday = Jeudi
weekday-friday = Vendredi
weekday-saturday = Samedi
weekday-sunday = Dimanche
currency-eur = Euro
currency-usd = Dollar américain
currency-gbp = Livre sterling
currency-chf = Franc suisse
currency-aud = Dollar australien
currency-brl = Réal brésilien
currency-cad = Dollar canadien
currency-cny = Yuan chinois
currency-czk = Couronne tchèque
currency-dkk = Couronne danoise
currency-huf = Forint hongrois
currency-inr = Roupie indienne
currency-jpy = Yen japonais
currency-mxn = Peso mexicain
currency-nok = Couronne norvégienne
currency-nzd = Dollar néo-zélandais
currency-pln = Zloty polonais
currency-sek = Couronne suédoise
currency-try = Livre turque
currency-zar = Rand sud-africain

## Households and spaces

screen-household = Foyer
space-switch = Espace
space-personal = Personnel
space-loading = Chargement…
space-new = Nouveau foyer ou rejoindre avec un lien
space-current = Espace : { $name }
household-create-title = Nouveau foyer
household-create-note = Un foyer partage des choses entre ses membres. Vous en serez propriétaire.
household-name = Nom
household-name-error = Saisissez un nom de { $max } caractères au plus.
household-create = Créer le foyer
household-creating = Création du foyer…
household-link-title = Rejoindre un foyer
household-link-label = Lien d’invitation
household-link-open = Ouvrir l’invitation
household-members = Membres
household-members-loading = Chargement des membres…
household-member-unnamed = Une personne sans identifiant
household-member-you = Vous
household-role-owner = Propriétaire
household-role-member = Membre
household-remove = Retirer
household-remove-label = Retirer { $name }
household-removing = Retrait…
household-remove-title = Retirer { $name } ?
household-remove-note = L’accès à { $name } s’arrête aussitôt. Une nouvelle invitation permet de revenir.
household-leave = Quitter le foyer
household-leaving = Départ…
household-leave-title = Quitter { $name } ?
household-leave-note = Votre accès s’arrête aussitôt. Une nouvelle invitation vous permet de revenir.
household-leave-last-note = Vous en êtes le seul membre : le foyer sera supprimé. C’est irréversible.
household-cancel = Annuler
household-invites-note = Chaque lien permet à une personne ayant un compte de rejoindre le foyer, une seule fois. Envoyez-le comme vous voulez.
info-joined = Vous avez rejoint { $name }.
info-no-longer-member = Vous n’êtes plus membre de { $name }.

## A household invite that was opened

join-title = { $name } vous invite dans { $household }
join-title-unnamed = Vous êtes invité dans { $household }
join-note = Acceptez pour partager ce foyer avec ses membres.
join-sign-in-open = Connectez-vous ou créez un compte pour répondre.
join-sign-in-invite = Connectez-vous pour répondre. Sans compte, demandez une invitation à l’administration de ce serveur, puis revenez à ce lien.
join-accept = Accepter
join-decline = Refuser
join-open-app = Ouvrir dans l’application
join-joining = Adhésion en cours…
join-unchecked = L’invitation n’a pas pu être vérifiée. Rouvrez le lien pour réessayer.

## Tâches
tasks-someone = Quelqu’un
# $title est le titre de la tâche.
tasks-complete = Marquer « { $title } » comme faite
tasks-reopen = Marquer « { $title } » comme non faite
tasks-sync-offline = Vous êtes hors ligne. Les modifications sont enregistrées sur cet appareil.
# $count est un nombre entier de modifications.
tasks-sync-offline-waiting = { $count ->
    [one] Vous êtes hors ligne. { $count } modification sera envoyée au retour de la connexion.
   *[other] Vous êtes hors ligne. { $count } modifications seront envoyées au retour de la connexion.
}
tasks-sync-waiting = { $count ->
    [one] Envoi de { $count } modification…
   *[other] Envoi de { $count } modifications…
}
error-task-refused = Le serveur n’a pas accepté une modification d’une tâche, elle a été abandonnée. { $reason }
error-task-title = Une tâche a besoin d’un titre de 1 à 200 caractères.
error-task-note = Une note peut avoir jusqu’à 2000 caractères.
error-task-due = L’échéance n’est pas une date.
error-task-assignee = Seul un membre du foyer peut recevoir une tâche, et une tâche personnelle n’a personne à qui l’attribuer.
tasks-add-heading = Nouvelle tâche
tasks-field-title = Titre
tasks-field-note = Note
tasks-field-due = Jour d’échéance
tasks-due-hint = Écrivez le jour ainsi : 2026-12-24
tasks-field-assignee = Attribuée à
tasks-assignee-nobody = Personne
tasks-add = Ajouter la tâche
tasks-cancel = Annuler
# $date est un jour, écrit selon la région.
tasks-due = Échéance : { $date }
# $name est le pseudo d’une personne.
tasks-for = Pour { $name }
tasks-overdue = En retard
tasks-waiting = Pas encore envoyée
tasks-empty-home-title = Aucune tâche ici pour l’instant
tasks-empty-home-note = Ajoutez la première ci-dessus. Cela fonctionne sans connexion.
tasks-empty-today-title = Rien à faire aujourd’hui
tasks-empty-today-note = Les tâches ouvertes dues aujourd’hui ou avant, de tous vos espaces, apparaissent ici.

## Contacts
contacts-heading = Contacts
contacts-search = Rechercher des contacts
contacts-add-heading = Nouveau contact
contacts-edit-heading = Modifier le contact
contacts-field-name = Nom
contacts-field-role = Fonction
contacts-field-phone = Téléphone
contacts-field-email = E-mail
contacts-field-note = Note
contacts-add = Ajouter le contact
contacts-save = Enregistrer
contacts-cancel = Annuler
contacts-edit = Modifier
contacts-delete = Supprimer
contacts-call-short = Appeler
contacts-write-short = E-mail
# $name est le nom du contact.
contacts-call = Appeler { $name }
contacts-write = E-mail à { $name }
contacts-edit-named = Modifier { $name }
contacts-delete-named = Supprimer { $name }
contacts-empty-title = Aucun contact pour l’instant
contacts-empty-note = Ajoutez ci-dessus les numéros des médecins, des écoles et des artisans. Cela fonctionne sans connexion.
contacts-no-match-title = Aucun contact trouvé
contacts-no-match-note = Rien ne correspond à votre recherche.
error-contact-refused = Le serveur n’a pas accepté une modification d’un contact, elle a été abandonnée. { $reason }
error-contact-name = Un contact a besoin d’un nom de 1 à 200 caractères.
error-contact-email = Ce n’est pas une adresse e-mail. Écrivez-la ainsi : nom@example.org.
error-contact-phone = Ce n’est pas un numéro de téléphone. Utilisez des chiffres, avec un + au début si vous voulez.
error-contact-long = La fonction et le téléphone peuvent avoir jusqu’à 200 caractères, la note jusqu’à 2000.

## Inventaire
inventory-heading = Inventaire
inventory-search = Rechercher dans l'inventaire
inventory-add-heading = Nouvel objet
inventory-edit-heading = Modifier l'objet
inventory-field-name = Nom
inventory-field-place = Lieu
inventory-field-quantity = Quantité
inventory-field-note = Note
inventory-add = Ajouter l'objet
inventory-save = Enregistrer
inventory-cancel = Annuler
inventory-edit = Modifier
inventory-delete = Supprimer
# $name is the item's name.
inventory-edit-named = Modifier { $name }
inventory-delete-named = Supprimer { $name }
inventory-empty-title = Aucun objet ici pour l'instant
inventory-empty-note = Ajoutez ci-dessus ce que vous possédez et où cela se trouve, pour le retrouver plus tard. Cela fonctionne sans connexion.
inventory-no-match-title = Aucun objet trouvé
inventory-no-match-note = Rien ne correspond à votre recherche. Chaque mot saisi doit se trouver dans le nom, le lieu ou la note.
error-item-refused = Le serveur n'a pas accepté une modification d'un objet, elle a donc été abandonnée. { $reason }
error-item-name = Un objet a besoin d'un nom de 1 à 200 caractères.
error-item-quantity = La quantité doit être un nombre entier de 1 à 1000000.
error-item-long = Le lieu peut compter jusqu'à 200 caractères et la note jusqu'à 2000.

## Notes
error-note-refused = Le serveur n’a pas accepté une modification d’une note, elle a donc été abandonnée. { $reason }
error-note-empty = Une note a besoin d’un titre ou d’un peu de texte.
error-note-title = Le titre d’une note peut compter jusqu’à 200 caractères.
error-note-text = Une note peut compter jusqu’à 20000 caractères.
notes-add-heading = Nouvelle note
notes-field-title = Titre
notes-field-text = Texte
notes-add = Ajouter la note
notes-save = Enregistrer
notes-cancel = Annuler
notes-edit = Modifier
notes-edit-heading = Modifier la note
notes-delete = Supprimer
# $heading is the note's title or first line.
notes-edit-label = Modifier la note « { $heading } »
# $heading is the note's title or first line.
notes-delete-label = Supprimer la note « { $heading } »
notes-search = Rechercher des notes
notes-waiting = Pas encore envoyée
notes-empty-title = Aucune note ici pour l’instant
notes-empty-note = Ajoutez la première ci-dessus. Cela fonctionne sans connexion.
notes-no-match-title = Aucune note ne correspond
notes-no-match-note = Essayez un autre mot.
notes-heading = Notes

## Tâches récurrentes
routine-kind-chore = Corvée
routine-kind-maintenance = Entretien
routine-kind-plant = Plante
routine-kind-pet = Animal
routine-filter-all = Toutes
routine-filter-chore = Corvées
routine-filter-maintenance = Entretien
routine-filter-plant = Plantes
routine-filter-pet = Animaux
routine-section-todo = À faire
routine-section-later = Plus tard
# $count is a whole number of days.
routine-every = { $count ->
    [one] Tous les jours
   *[other] Tous les { $count } jours
}
# $count is a whole number of days.
routine-late = { $count ->
    [one] { $count } jour de retard
   *[other] { $count } jours de retard
}
routine-due-today = À faire aujourd’hui
# $count is a whole number of days, 2 or more.
routine-in = { $count ->
    [one] À faire demain
   *[other] À faire dans { $count } jours
}
# $date is a day, written for the locale.
routine-checked = Dernière fois : { $date }
routine-never = Jamais cochée
# $title is the task's title.
routine-check = Fait: { $title }
routine-undo = Annuler: { $title }
routine-edit = Modifier: { $title }
routine-delete = Supprimer: { $title }
routine-delete-button = Supprimer
# $title is the task's title.
routine-delete-title = Supprimer « { $title } » ?
routine-delete-note = La tâche récurrente est supprimée pour tous les membres de cet espace. Cette action est irréversible.
routine-save = Enregistrer
routine-cancel = Annuler
routine-add-heading = Nouvelle tâche récurrente
routine-edit-heading = Modifier la tâche récurrente
routine-field-kind = Type
routine-field-every = Répéter tous les (jours)
routine-every-hint = Un nombre entier de 1 à 365
routine-add = Ajouter la tâche récurrente
routine-empty-todo-title = Rien à faire
routine-empty-todo-note = Tout est à jour pour l’instant.
routine-empty-later-title = Rien pour plus tard
routine-empty-later-note = Les tâches cochées attendent ici jusqu’à leur prochaine échéance.
error-task-interval = Une tâche récurrente se répète tous les 1 à 365 jours.

## Calendrier partagé
# $date est un jour écrit en toutes lettres, $count le nombre d'entrées.
calendar-day-label = { $count ->
    [0] { $date }, aucune entrée
    [one] { $date }, { $count } entrée
   *[other] { $date }, { $count } entrées
}
calendar-color-recipes = Rouge
calendar-color-cooking = Ambre
calendar-color-money = Vert
calendar-color-home = Violet
error-entry-refused = Le serveur n’a pas accepté une modification d’une entrée du calendrier, elle a été abandonnée. { $reason }
error-entry-title = Une entrée a besoin d’un titre de 1 à 200 caractères et d’un foyer dont vous faites partie.
error-entry-color = Choisissez l’une des couleurs proposées.
error-entry-day = Le jour n’est pas une date.
calendar-heading = Calendrier
calendar-previous = Mois précédent
calendar-next = Mois suivant
calendar-go-today = Aller à aujourd’hui
calendar-today = Aujourd’hui
calendar-tomorrow = Demain
calendar-add-heading = Nouvelle entrée
calendar-edit-heading = Modifier l’entrée
calendar-field-title = Titre
calendar-field-color = Couleur
calendar-field-day = Jour
calendar-field-space = Calendrier
calendar-space-fixed = Le calendrier ne pourra plus être changé ensuite.
calendar-add = Ajouter l’entrée
calendar-save = Enregistrer
calendar-cancel = Annuler
calendar-edit = Modifier
calendar-delete = Supprimer
# $title est le titre de l'entrée.
calendar-edit-label = Modifier « { $title } »
calendar-delete-label = Supprimer « { $title } »
# $name est le pseudo d'une personne.
calendar-by = Par { $name }
calendar-empty-day = Rien ce jour-là.
calendar-empty-today = Rien aujourd’hui.
calendar-empty-tomorrow = Rien demain.
calendar-pick-day = Choisissez un jour pour voir ses entrées.

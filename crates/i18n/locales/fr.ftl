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
action-done = Fait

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
area-today = Aujourd’hui
area-kitchen = Cuisine
area-money = Argent
area-home = Maison
screen-settings = Réglages
screen-components = Composants de design
screen-admin = Administration
action-back-to-settings = Retour aux réglages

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
admin-registration-invite-note = Tout nouveau compte exige un lien d’invitation. Les invitations n’existent pas encore : personne de nouveau ne peut s’inscrire.
admin-registration-now-open = Réglage actuel : ouverte.
admin-registration-now-invite = Réglage actuel : sur invitation.
admin-registration-loading = Chargement du réglage actuel…
admin-registration-saving = Enregistrement…
admin-registration-unknown = Le réglage actuel n’est pas connu.

not-found-title = Page introuvable
not-found-note = Il n’y a rien à cette adresse.
not-found-home = Aller à la page d’accueil

## Settings

settings-appearance = Apparence
appearance-system = Système
appearance-light = Clair
appearance-dark = Sombre
settings-saved-on-device = Enregistré sur cet appareil.
settings-language = Langue
language-device = Langue de l’appareil
settings-more = Plus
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

## Design components: example data only

gallery-note = Exemples uniquement. Rien n’est enregistré ici.
gallery-buttons = Boutons
button-solid = Plein
button-quiet = Discret
button-outline = Contour
button-small = Petit
button-disabled = Désactivé : simple exemple
action-add = Ajouter
gallery-segmented = Contrôle segmenté
range-week = Semaine
range-month = Mois
range-year = Année
gallery-week-strip = Bande de la semaine
gallery-chips = Pastilles d’espace
chip-recipes = Recettes
chip-cooking = Cuisiner
gallery-checklist = Liste à cocher
item-oat-milk = Boisson à l’avoine
item-lemons = Citrons
quantity-litres = { $amount } l
gallery-meter = Jauge
meter-spent = { $spent } sur { $budget }
field-recipe-name = Nom de la recette
example-recipe = Orzo au citron
field-amount = Montant
error-not-a-number = Saisis un nombre, par exemple { $example }
token-weeks = { $count ->
    [one] semaine
   *[other] semaines
}
chore-water-plants = Arroser les plantes
chore-every-friday = chaque vendredi
hint-suggestion = Suggestion
hint-thursday-free = Jeudi est libre.
hint-show-me = Voir
hint-not-now = Pas maintenant

## Text the operating system shows

ios-local-network-usage = Se connecte à ton serveur Household.

# English. The reference catalog: every other language has exactly its keys
# and placeholders. See docs/TRANSLATIONS.md.

## The language itself, as its speakers write it

language-name = English

## Formats used by the i18n crate

# $sign is empty or a minus sign, $number the amount without a sign, $code
# the ISO 4217 currency code.
amount = { $code ->
    [EUR] { $sign }€{ $number }
    [GBP] { $sign }£{ $number }
    [USD] { $sign }${ $number }
   *[other] { $sign }{ $code }{" "}{ $number }
}
# $hours and $minutes are whole numbers; one of them may be 0.
duration = { $hours ->
    [0] { $minutes } min
   *[other] { $minutes ->
        [0] { $hours } h
       *[other] { $hours } h { $minutes } min
    }
}

## Shared

app-name = Household
action-dismiss = Dismiss

## Connection status

status-signed-out = Signed out
status-signing-in = Signing in…
status-connecting = Connecting…
status-online = Online
status-reconnecting = Reconnecting (attempt { $attempt })…
status-offline = Offline
status-update-required = Update required

## Errors reported by the core

error-saved-session = Could not read the saved session.
error-sign-in-refused = Wrong email or password.
error-sign-in-failed = Sign-in failed. { $reason }
error-load-channels = Could not load channels. { $reason }
error-load-messages = Could not load messages. { $reason }
error-load-settings = Could not load the server settings. { $reason }
error-save-settings = Could not save the server settings. { $reason }
error-session-expired = Your session has expired. Sign in again.
error-registration-closed = This server only accepts new accounts through an invite.
error-load-invites = Could not load the invites. { $reason }
error-create-invite = Could not create the invite. { $reason }
error-cancel-invite = Could not cancel the invite. { $reason }
error-check-invite = Could not check the invite link. { $reason }
error-invite-unknown = This invite link is not valid.
error-invite-used = This invite link has already been used.
error-invite-expired = This invite link has expired.
error-invite-cancelled = This invite link was cancelled.
error-load-households = Could not load your households. { $reason }
error-create-household = Could not create the household. { $reason }
error-remove-member = Could not change the members. { $reason }
error-accept-invite = Could not accept the invite. { $reason }
error-not-an-invite-link = That is not a household invite link.
error-owner-must-stay = As the only owner you can leave once the other members are removed.
error-not-owner = Only an owner of the household can do that.
error-email-taken = That email is already registered.
error-invalid-email = That is not an email address.
error-weak-password = The password needs 8 to 256 characters.
error-password-refused = The current password is wrong.
info-password-changed = Your password was changed. Other devices are signed out.
error-message-limit = Messages are limited to { $max } characters.
error-update-required = This app and the server use different protocol versions. Please update.
error-unknown-channel = That channel does not exist.
error-empty-message = The message is empty.
error-message-too-long = The message is too long.
error-rate-limited = You are sending messages too quickly.
error-bad-request = The server did not understand the request.
error-server = The server reported an error.
reason-unreachable = The server could not be reached.
reason-status = The server answered with error { $status }.
reason-unreadable = The server's answer could not be read.

## Sign-in

login-email = Email
login-password = Password
login-password-hint = At least 8 characters.
login-register = Create account
login-creating = Creating account…
login-to-register = New here? Create an account
login-to-sign-in = Already have an account? Sign in
login-first-account = The first account on a server becomes its admin.
login-sign-in = Sign in
login-signing-in = Signing in…

## Navigation and screens

nav-areas = Areas
nav-search = Search
nav-add = Add
area-today = Today
area-kitchen = Kitchen
area-money = Money
area-home = Home
screen-settings = Settings
screen-appearance = Appearance
screen-about = About
screen-admin = Server
action-back-to-settings = Back to settings
action-back-to-home = Back to overview
home-section-tasks = Tasks
home-section-contacts = Contacts
home-section-inventory = Inventory
home-section-notes = Notes
home-section-routines = Routines
home-section-calendar = Calendar

today-empty-title = Nothing for today yet
today-empty-note = Things that are due will show up here. No feature adds any yet.
kitchen-empty-title = The kitchen is empty
kitchen-empty-note = Recipes, meal plans and shopping are not built yet.
money-empty-title = No money matters yet
money-empty-note = Expenses, budgets and bills are not built yet.
home-empty-title = Nothing at home yet
home-empty-note = Tasks, the calendar and notes are not built yet.

## Admin: only on the web

admin-registration = Registration
admin-registration-note = Who may create an account on this server.
admin-registration-open = Open
admin-registration-open-note = Anyone who can reach this server can create an account.
admin-registration-invite = Invite only
admin-registration-invite-note = New accounts need an invite link.
admin-registration-now-open = Current setting: open.
admin-registration-now-invite = Current setting: invite only.
admin-registration-loading = Loading the current setting…
admin-registration-saving = Saving…
admin-registration-unknown = The current setting is not known.
admin-invites = Invites
admin-invites-note = Each link lets one person create an account, once. Send it any way you like.
admin-invite-validity = The link works for
# $count is a whole number of days.
admin-invite-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}
admin-invite-create = Create invite link
admin-invite-creating = Creating the link…
admin-invite-new = New invite link
admin-invite-new-note = Copy it now. It cannot be shown again.
admin-invite-copy = Copy link
admin-invite-copied = Link copied.
admin-invite-copy-failed = Could not copy. Select the link and copy it yourself.
admin-invites-open = Open invites
admin-invites-none = There are no open invites.
admin-invites-loading = Loading the invites…
admin-invites-unknown = The open invites are not known.
# $date is a formatted date and time.
admin-invite-created = Created { $date }
admin-invite-expires = Expires { $date }
admin-invite-cancel = Cancel invite
admin-invite-cancel-label = Cancel invite created { $date }
admin-invite-cancelling = Cancelling…

## An invite link that was opened: only on the web

invite-title = Invitation
invite-checking = Checking the invite link…
invite-welcome = You are invited. Create your account.
invite-signed-in = You are signed in. An invite link is for a new account: sign out to use it.
invite-ask-again = Ask whoever sent it for a new one.

## An address that names no page

not-found-title = Page not found
not-found-note = There is nothing at this address.
not-found-home = Go to the start page

## Settings

settings-appearance = Appearance
appearance-system = System
appearance-light = Light
appearance-dark = Dark
settings-saved-on-device = Saved on this device.
settings-profile-note = Your name, picture, language, password and sign-out.
settings-appearance-note = Light or dark, on this device.
settings-server-note = Registration and invites for this server.
settings-about-note = Font licences.
settings-households-note = Create a household, join one with a link, and see who is in it.
settings-font-licences = Font licences
settings-hide-font-licences = Hide font licences
settings-sign-out = Sign out
settings-password = Password
settings-current-password = Current password
settings-new-password = New password
settings-change-password = Change password
settings-changing-password = Changing password…
settings-fonts = Fonts:
licence-newsreader = Newsreader licence
licence-figtree = Figtree licence
licence-missing = The licence text { $file } is missing from this build.


## Text the operating system shows

ios-local-network-usage = Connects to your household server.

## Profile and the first-run wizard

error-load-profile = Could not load your profile. { $reason }
error-save-profile = Could not save your profile. { $reason }
info-profile-saved = Your profile was saved.
error-handle-rules = A handle has 3 to 30 characters: a to z, digits and underscores.
error-handle-taken = That handle is already taken. Try another one.
error-first-name-missing = Enter your first name.
error-name-unusable = A name has at most 100 characters and no line breaks.
error-birthday-invalid = Enter a date from 1900 on, as year-month-day.
error-birthday-future = A birthday cannot be in the future.
error-picture-too-large = That picture is too large. Choose one up to 5 MB.
error-not-an-image = That file is not a JPEG, PNG or WebP picture.
error-file-unreadable = The file could not be read.
screen-profile = Profile
onboarding-welcome-title = Hello, and welcome.
onboarding-welcome-note = A few questions to set up your profile. It takes about a minute.
onboarding-start = Get started
# $number and $total are counts of wizard steps.
onboarding-progress = Step { $number } of { $total }
onboarding-back = Back
onboarding-skip = Skip
onboarding-continue = Continue
onboarding-handle-title = Choose a handle
onboarding-handle-note = It is the only thing other people see about you.
onboarding-name-title = What is your name?
onboarding-private-note = Only you can see it.
onboarding-region-note = Filled in from your device. Change anything that is not right.
onboarding-picture-title = Add a picture
onboarding-picture-note = Only you can see it. Without one, your initials are shown.
onboarding-birthday-title = When is your birthday?
onboarding-done-title = All done!
onboarding-done-note = Your profile is saved, @{ $handle }. You can change it any time on your profile page.
onboarding-enter = Go to Household
profile-loading = Loading your profile…
profile-handle = Handle
profile-handle-hint = 3 to 30 characters: a to z, digits and _. Capitals become small letters.
profile-first-name = First name
profile-middle-name = Middle name
profile-surname = Surname
profile-birthday = Birthday
profile-optional = { $label } (optional)
profile-birthday-hint = Year-month-day, such as { $example }.
profile-choose-date = Choose a date
profile-ok = OK
profile-cancel = Cancel
profile-remove-birthday = Remove birthday
profile-save = Save profile
profile-saving = Saving…
profile-picture = Profile picture
profile-your-photo = Your photo
profile-your-initials = Your initials: { $initials }
profile-upload = Upload photo
profile-replace = Replace photo
profile-remove-photo = Remove photo
profile-uploading = Saving the picture…
profile-picture-hint = JPEG, PNG or WebP, up to 5 MB.
profile-region = Language and region
profile-region-note = Changes are saved right away, on all your devices.
region-language = App language
region-format = Date and number format
region-currency = Currency
region-first-weekday = First day of the week
region-from-device = From your device
region-use-device = Use device setting
weekday-monday = Monday
weekday-tuesday = Tuesday
weekday-wednesday = Wednesday
weekday-thursday = Thursday
weekday-friday = Friday
weekday-saturday = Saturday
weekday-sunday = Sunday
currency-eur = Euro
currency-usd = US dollar
currency-gbp = Pound sterling
currency-chf = Swiss franc
currency-aud = Australian dollar
currency-brl = Brazilian real
currency-cad = Canadian dollar
currency-cny = Chinese yuan
currency-czk = Czech koruna
currency-dkk = Danish krone
currency-huf = Hungarian forint
currency-inr = Indian rupee
currency-jpy = Japanese yen
currency-mxn = Mexican peso
currency-nok = Norwegian krone
currency-nzd = New Zealand dollar
currency-pln = Polish złoty
currency-sek = Swedish krona
currency-try = Turkish lira
currency-zar = South African rand

## Households and spaces

screen-household = Household
space-switch = Space
space-personal = Personal
space-loading = Loading…
space-new = New household or join with a link
space-current = Space: { $name }
household-create-title = New household
household-create-note = A household shares things with the people in it. You become its owner.
household-name = Name
household-name-error = Enter a name of at most { $max } characters.
household-create = Create household
household-creating = Creating the household…
household-link-title = Join a household
household-link-label = Invite link
household-link-open = Open invite
household-members = Members
household-members-loading = Loading the members…
household-member-unnamed = Someone without a handle
household-member-you = You
household-role-owner = Owner
household-role-member = Member
household-remove = Remove
household-remove-label = Remove { $name }
household-removing = Removing…
household-remove-title = Remove { $name }?
household-remove-note = They lose access to { $name } at once. A new invite lets them back in.
household-leave = Leave household
household-leaving = Leaving…
household-leave-title = Leave { $name }?
household-leave-note = You lose access at once. A new invite lets you back in.
household-leave-last-note = You are its only member, so the household is deleted. This cannot be undone.
household-cancel = Cancel
household-invites-note = Each link lets one person with an account join, once. Send it any way you like.
info-joined = You joined { $name }.
info-no-longer-member = You are no longer a member of { $name }.

## A household invite that was opened

join-title = { $name } invites you to { $household }
join-title-unnamed = You are invited to { $household }
join-note = Accept to share this household with its members.
join-sign-in-open = Sign in or create an account to answer.
join-sign-in-invite = Sign in to answer. Without an account, ask this server's admin for an invite, then come back to this link.
join-accept = Accept
join-decline = Decline
join-open-app = Open in the app
join-joining = Joining…
join-unchecked = The invite could not be checked. Open the link again to retry.

## To-do tasks
tasks-someone = Someone
# $title is the task's title.
tasks-complete = Mark “{ $title }” as done
tasks-reopen = Mark “{ $title }” as not done
tasks-sync-offline = You are offline. Changes are saved on this device.
# $count is a whole number of changes.
tasks-sync-offline-waiting = { $count ->
    [one] You are offline. { $count } change will be sent when you are back online.
   *[other] You are offline. { $count } changes will be sent when you are back online.
}
tasks-sync-waiting = { $count ->
    [one] Sending { $count } change…
   *[other] Sending { $count } changes…
}
error-task-refused = The server did not accept a change to a task, so it was dropped. { $reason }
error-task-title = A task needs a title of 1 to 200 characters.
error-task-note = A note can have up to 2000 characters.
error-task-due = The due day is not a date.
error-task-assignee = Only a member of the household can be given a task, and a personal task has no one to give it to.
tasks-add-heading = New task
tasks-field-title = Title
tasks-field-note = Note
tasks-field-due = Due day
tasks-due-hint = Write the day like 2026-12-24
tasks-field-assignee = Assigned to
tasks-assignee-nobody = Nobody
tasks-add = Add task
tasks-cancel = Cancel
# $date is a day, written for the locale.
tasks-due = Due { $date }
# $name is a person's handle.
tasks-for = For { $name }
tasks-overdue = Overdue
tasks-waiting = Not sent yet
tasks-empty-home-title = No tasks here yet
tasks-empty-home-note = Add the first one above. It works without a connection.
tasks-empty-today-title = Nothing due today
tasks-empty-today-note = Open tasks due today or earlier, from all your spaces, show up here.

## Contacts
contacts-heading = Contacts
contacts-search = Search contacts
contacts-add-heading = New contact
contacts-edit-heading = Edit contact
contacts-field-name = Name
contacts-field-role = Role
contacts-field-phone = Phone
contacts-field-email = Email
contacts-field-note = Note
contacts-add = Add contact
contacts-save = Save
contacts-cancel = Cancel
contacts-edit = Edit
contacts-delete = Delete
contacts-call-short = Call
contacts-write-short = Email
# $name is the contact's name.
contacts-call = Call { $name }
contacts-write = Email { $name }
contacts-edit-named = Edit { $name }
contacts-delete-named = Delete { $name }
contacts-empty-title = No contacts here yet
contacts-empty-note = Add the numbers of doctors, schools and craftspeople above. It works without a connection.
contacts-no-match-title = No contact found
contacts-no-match-note = Nothing matches your search.
error-contact-refused = The server did not accept a change to a contact, so it was dropped. { $reason }
error-contact-name = A contact needs a name of 1 to 200 characters.
error-contact-email = That is not an email address. Write it like name@example.org.
error-contact-phone = That is not a phone number. Use digits, with a leading + if you like.
error-contact-long = A role or phone number can have up to 200 characters and a note up to 2000.

## Inventory
inventory-heading = Inventory
inventory-search = Search inventory
inventory-add-heading = New item
inventory-edit-heading = Edit item
inventory-field-name = Name
inventory-field-place = Place
inventory-field-quantity = Quantity
inventory-field-note = Note
inventory-add = Add item
inventory-save = Save
inventory-cancel = Cancel
inventory-edit = Edit
inventory-delete = Delete
# $name is the item's name.
inventory-edit-named = Edit { $name }
inventory-delete-named = Delete { $name }
inventory-empty-title = No items here yet
inventory-empty-note = Add what you own and where it is above, so you can find it later. It works without a connection.
inventory-no-match-title = No item found
inventory-no-match-note = Nothing matches your search. Every word you type has to be found in the name, place or note.
error-item-refused = The server did not accept a change to an item, so it was dropped. { $reason }
error-item-name = An item needs a name of 1 to 200 characters.
error-item-quantity = The quantity must be a whole number from 1 to 1000000.
error-item-long = A place can have up to 200 characters and a note up to 2000.

## Notes
error-note-refused = The server did not accept a change to a note, so it was dropped. { $reason }
error-note-empty = A note needs a title or some text.
error-note-title = A note title can have up to 200 characters.
error-note-text = A note can have up to 20000 characters.
notes-add-heading = New note
notes-field-title = Title
notes-field-text = Text
notes-add = Add note
notes-save = Save
notes-cancel = Cancel
notes-edit = Edit
notes-edit-heading = Edit note
notes-delete = Delete
# $heading is the note's title or first line.
notes-edit-label = Edit note “{ $heading }”
# $heading is the note's title or first line.
notes-delete-label = Delete note “{ $heading }”
notes-search = Search notes
notes-waiting = Not sent yet
notes-empty-title = No notes here yet
notes-empty-note = Add the first one above. It works without a connection.
notes-no-match-title = No note matches
notes-no-match-note = Try another word.
notes-heading = Notes

## Recurring tasks
routine-kind-chore = Chore
routine-kind-maintenance = Maintenance
routine-kind-plant = Plant
routine-kind-pet = Pet
routine-filter-all = All
routine-filter-chore = Chores
routine-filter-maintenance = Maintenance
routine-filter-plant = Plants
routine-filter-pet = Pets
routine-section-todo = To do
routine-section-later = Later
# $count is a whole number of days.
routine-every = { $count ->
    [one] Every day
   *[other] Every { $count } days
}
# $count is a whole number of days.
routine-late = { $count ->
    [one] { $count } day late
   *[other] { $count } days late
}
routine-due-today = Due today
# $count is a whole number of days, 2 or more.
routine-in = { $count ->
    [one] Due tomorrow
   *[other] Due in { $count } days
}
# $date is a day, written for the locale.
routine-checked = Last checked { $date }
routine-never = Never checked
# $title is the task's title.
routine-check = Done: { $title }
routine-undo = Take back: { $title }
routine-edit = Edit: { $title }
routine-delete = Delete: { $title }
routine-delete-button = Delete
# $title is the task's title.
routine-delete-title = Delete “{ $title }”?
routine-delete-note = The recurring task is removed for everyone in this space. This cannot be undone.
routine-save = Save
routine-cancel = Cancel
routine-add-heading = New recurring task
routine-edit-heading = Edit recurring task
routine-field-kind = Kind
routine-field-every = Repeat every (days)
routine-every-hint = A whole number from 1 to 365
routine-add = Add recurring task
routine-empty-todo-title = Nothing to do
routine-empty-todo-note = Everything here is done for now.
routine-empty-later-title = Nothing later
routine-empty-later-note = Tasks you check off wait here until they are due again.
error-task-interval = A recurring task repeats every 1 to 365 days.

## Shared calendar
# $date is a day written out, $count a whole number of entries.
calendar-day-label = { $count ->
    [0] { $date }, no entries
    [one] { $date }, { $count } entry
   *[other] { $date }, { $count } entries
}
calendar-color-recipes = Red
calendar-color-cooking = Amber
calendar-color-money = Green
calendar-color-home = Purple
error-entry-refused = The server did not accept a change to a calendar entry, so it was dropped. { $reason }
error-entry-title = An entry needs a title of 1 to 200 characters, and a household that you belong to.
error-entry-color = Choose one of the colours offered.
error-entry-day = The day is not a date.
calendar-heading = Calendar
calendar-previous = Previous month
calendar-next = Next month
calendar-go-today = Go to today
calendar-today = Today
calendar-tomorrow = Tomorrow
calendar-add-heading = New entry
calendar-edit-heading = Edit entry
calendar-field-title = Title
calendar-field-color = Colour
calendar-field-day = Day
calendar-field-space = Calendar
calendar-space-fixed = The calendar cannot be changed later.
calendar-add = Add entry
calendar-save = Save
calendar-cancel = Cancel
calendar-edit = Edit
calendar-delete = Delete
# $title is the entry's title.
calendar-edit-label = Edit “{ $title }”
calendar-delete-label = Delete “{ $title }”
# $name is a person's handle.
calendar-by = By { $name }
calendar-empty-day = Nothing on this day.
calendar-empty-today = Nothing today.
calendar-empty-tomorrow = Nothing tomorrow.
calendar-pick-day = Choose a day to see its entries.

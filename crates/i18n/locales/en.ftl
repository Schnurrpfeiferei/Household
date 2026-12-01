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
action-done = Done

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
area-today = Today
area-kitchen = Kitchen
area-money = Money
area-home = Home
screen-settings = Settings
screen-components = Design components
screen-admin = Admin
action-back-to-settings = Back to settings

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
admin-registration-invite-note = New accounts need an invite link. Invites are not built yet, so nobody new can register.
admin-registration-now-open = Current setting: open.
admin-registration-now-invite = Current setting: invite only.
admin-registration-loading = Loading the current setting…
admin-registration-saving = Saving…
admin-registration-unknown = The current setting is not known.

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
settings-language = Language
language-device = Device language
settings-more = More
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

## Design components: example data only

gallery-note = Examples only. Nothing here is saved.
gallery-buttons = Buttons
button-solid = Solid
button-quiet = Quiet
button-outline = Outline
button-small = Small
button-disabled = Disabled: example only
action-add = Add
gallery-segmented = Segmented control
range-week = Week
range-month = Month
range-year = Year
gallery-week-strip = Week strip
gallery-chips = Area chips
chip-recipes = Recipes
chip-cooking = Cooking
gallery-checklist = Checklist
item-oat-milk = Oat milk
item-lemons = Lemons
# $amount is a formatted number.
quantity-litres = { $amount } l
gallery-meter = Meter
# $spent and $budget are formatted amounts.
meter-spent = { $spent } of { $budget }
field-recipe-name = Recipe name
example-recipe = Lemon orzo
field-amount = Amount
# $example is a formatted number.
error-not-a-number = Enter a number, like { $example }
token-weeks = { $count ->
    [one] week
   *[other] weeks
}
chore-water-plants = Water the plants
chore-every-friday = every Friday
hint-suggestion = Suggestion
hint-thursday-free = Thursday is free.
hint-show-me = Show me
hint-not-now = Not now

## Text the operating system shows

ios-local-network-usage = Connects to your household server.

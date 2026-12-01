# Spanish. Same keys and placeholders as en.ftl.

## The language itself, as its speakers write it

language-name = Español

## Formats used by the i18n crate

amount = { $code ->
    [EUR] { $sign }{ $number }{" "}€
    [GBP] { $sign }{ $number }{" "}GBP
    [USD] { $sign }{ $number }{" "}US$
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
action-dismiss = Descartar
action-done = Hecho

## Connection status

status-signed-out = Sesión cerrada
status-signing-in = Iniciando sesión…
status-connecting = Conectando…
status-online = En línea
status-reconnecting = Reconectando (intento { $attempt })…
status-offline = Sin conexión
status-update-required = Actualización necesaria

## Errors reported by the core

error-saved-session = No se pudo leer la sesión guardada.
error-sign-in-refused = Correo o contraseña incorrectos.
error-sign-in-failed = No se pudo iniciar sesión. { $reason }
error-load-channels = No se pudieron cargar los canales. { $reason }
error-load-messages = No se pudieron cargar los mensajes. { $reason }
error-load-settings = No se pudieron cargar los ajustes del servidor. { $reason }
error-save-settings = No se pudieron guardar los ajustes del servidor. { $reason }
error-session-expired = Tu sesión ha caducado. Vuelve a iniciar sesión.
error-registration-closed = Este servidor solo acepta cuentas nuevas con una invitación.
error-email-taken = Ese correo ya está registrado.
error-invalid-email = Eso no es una dirección de correo.
error-weak-password = La contraseña necesita entre 8 y 256 caracteres.
error-password-refused = La contraseña actual es incorrecta.
info-password-changed = Se cambió tu contraseña. Se cerró la sesión en los demás dispositivos.
error-message-limit = Los mensajes tienen un máximo de { $max } caracteres.
error-update-required = Esta app y el servidor usan versiones de protocolo distintas. Actualiza la app.
error-unknown-channel = Ese canal no existe.
error-empty-message = El mensaje está vacío.
error-message-too-long = El mensaje es demasiado largo.
error-rate-limited = Estás enviando mensajes demasiado rápido.
error-bad-request = El servidor no entendió la solicitud.
error-server = El servidor informó de un error.
reason-unreachable = No se pudo contactar con el servidor.
reason-status = El servidor respondió con el error { $status }.
reason-unreadable = No se pudo leer la respuesta del servidor.

## Sign-in

login-email = Correo electrónico
login-password = Contraseña
login-password-hint = Al menos 8 caracteres.
login-register = Crear cuenta
login-creating = Creando la cuenta…
login-to-register = ¿Eres nuevo? Crea una cuenta
login-to-sign-in = ¿Ya tienes cuenta? Inicia sesión
login-first-account = La primera cuenta de un servidor pasa a ser su administradora.
login-sign-in = Iniciar sesión
login-signing-in = Iniciando sesión…

## Navigation and screens

nav-areas = Áreas
area-today = Hoy
area-kitchen = Cocina
area-money = Dinero
area-home = Casa
screen-settings = Ajustes
screen-components = Componentes de diseño
screen-admin = Administración
action-back-to-settings = Volver a ajustes

today-empty-title = Nada para hoy todavía
today-empty-note = Aquí aparecerá lo que toque hacer. Ninguna función añade nada aún.
kitchen-empty-title = La cocina está vacía
kitchen-empty-note = Las recetas, los menús y la compra aún no existen.
money-empty-title = Aún no hay asuntos de dinero
money-empty-note = Los gastos, presupuestos y facturas aún no existen.
home-empty-title = Aún no hay nada en casa
home-empty-note = Las tareas, el calendario y las notas aún no existen.

admin-registration = Registro
admin-registration-note = Quién puede crear una cuenta en este servidor.
admin-registration-open = Abierto
admin-registration-open-note = Cualquiera que llegue a este servidor puede crear una cuenta.
admin-registration-invite = Solo con invitación
admin-registration-invite-note = Las cuentas nuevas necesitan un enlace de invitación. Las invitaciones aún no existen, así que nadie nuevo puede registrarse.
admin-registration-now-open = Ajuste actual: abierto.
admin-registration-now-invite = Ajuste actual: solo con invitación.
admin-registration-loading = Cargando el ajuste actual…
admin-registration-saving = Guardando…
admin-registration-unknown = No se conoce el ajuste actual.

not-found-title = Página no encontrada
not-found-note = No hay nada en esta dirección.
not-found-home = Ir a la página de inicio

## Settings

settings-appearance = Apariencia
appearance-system = Sistema
appearance-light = Claro
appearance-dark = Oscuro
settings-saved-on-device = Guardado en este dispositivo.
settings-language = Idioma
language-device = Idioma del dispositivo
settings-more = Más
settings-font-licences = Licencias de fuentes
settings-hide-font-licences = Ocultar licencias de fuentes
settings-sign-out = Cerrar sesión
settings-password = Contraseña
settings-current-password = Contraseña actual
settings-new-password = Contraseña nueva
settings-change-password = Cambiar contraseña
settings-changing-password = Cambiando la contraseña…
settings-fonts = Fuentes:
licence-newsreader = Licencia de Newsreader
licence-figtree = Licencia de Figtree
licence-missing = Falta el texto de licencia { $file } en esta compilación.

## Design components: example data only

gallery-note = Solo ejemplos. Aquí no se guarda nada.
gallery-buttons = Botones
button-solid = Relleno
button-quiet = Discreto
button-outline = Contorno
button-small = Pequeño
button-disabled = Desactivado: solo un ejemplo
action-add = Añadir
gallery-segmented = Control segmentado
range-week = Semana
range-month = Mes
range-year = Año
gallery-week-strip = Tira semanal
gallery-chips = Etiquetas de área
chip-recipes = Recetas
chip-cooking = Cocinar
gallery-checklist = Lista de comprobación
item-oat-milk = Bebida de avena
item-lemons = Limones
quantity-litres = { $amount } l
gallery-meter = Indicador
meter-spent = { $spent } de { $budget }
field-recipe-name = Nombre de la receta
example-recipe = Orzo al limón
field-amount = Importe
error-not-a-number = Escribe un número, por ejemplo { $example }
token-weeks = { $count ->
    [one] semana
   *[other] semanas
}
chore-water-plants = Regar las plantas
chore-every-friday = cada viernes
hint-suggestion = Sugerencia
hint-thursday-free = El jueves está libre.
hint-show-me = Ver
hint-not-now = Ahora no

## Text the operating system shows

ios-local-network-usage = Se conecta a tu servidor de Household.

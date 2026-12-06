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
error-load-invites = No se pudieron cargar las invitaciones. { $reason }
error-create-invite = No se pudo crear la invitación. { $reason }
error-cancel-invite = No se pudo anular la invitación. { $reason }
error-check-invite = No se pudo comprobar el enlace de invitación. { $reason }
error-invite-unknown = Este enlace de invitación no es válido.
error-invite-used = Este enlace de invitación ya se ha usado.
error-invite-expired = Este enlace de invitación ha caducado.
error-invite-cancelled = Este enlace de invitación se ha anulado.
error-load-households = No se pudieron cargar tus hogares. { $reason }
error-create-household = No se pudo crear el hogar. { $reason }
error-remove-member = No se pudieron cambiar los miembros. { $reason }
error-accept-invite = No se pudo aceptar la invitación. { $reason }
error-not-an-invite-link = Eso no es un enlace de invitación a un hogar.
error-owner-must-stay = Como única persona propietaria, podrás salir cuando se haya quitado a los demás miembros.
error-not-owner = Solo puede hacerlo quien es propietario del hogar.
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
nav-search = Buscar
nav-add = Añadir
area-today = Hoy
area-kitchen = Cocina
area-money = Dinero
area-home = Casa
screen-settings = Ajustes
screen-appearance = Apariencia
screen-about = Acerca de
screen-admin = Servidor
action-back-to-settings = Volver a ajustes
action-back-to-home = Volver al resumen
home-section-tasks = Tareas
home-section-contacts = Contactos
home-section-inventory = Inventario
home-section-notes = Notas
home-section-routines = Rutinas
home-section-calendar = Calendario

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
admin-registration-invite-note = Las cuentas nuevas necesitan un enlace de invitación.
admin-registration-now-open = Ajuste actual: abierto.
admin-registration-now-invite = Ajuste actual: solo con invitación.
admin-registration-loading = Cargando el ajuste actual…
admin-registration-saving = Guardando…
admin-registration-unknown = No se conoce el ajuste actual.
admin-invites = Invitaciones
admin-invites-note = Cada enlace permite que una persona cree una cuenta, una sola vez. Envíalo como quieras.
admin-invite-validity = El enlace funciona durante
# $count is a whole number of days.
admin-invite-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}
admin-invite-create = Crear enlace de invitación
admin-invite-creating = Creando el enlace…
admin-invite-new = Nuevo enlace de invitación
admin-invite-new-note = Cópialo ahora. No se puede volver a mostrar.
admin-invite-copy = Copiar enlace
admin-invite-copied = Enlace copiado.
admin-invite-copy-failed = No se pudo copiar. Selecciona el enlace y cópialo tú.
admin-invites-open = Invitaciones abiertas
admin-invites-none = No hay invitaciones abiertas.
admin-invites-loading = Cargando las invitaciones…
admin-invites-unknown = No se conocen las invitaciones abiertas.
# $date is a formatted date and time.
admin-invite-created = Creada: { $date }
admin-invite-expires = Caduca: { $date }
admin-invite-cancel = Anular invitación
admin-invite-cancel-label = Anular invitación creada: { $date }
admin-invite-cancelling = Anulando…

## An invite link that was opened: only on the web

invite-title = Invitación
invite-checking = Comprobando el enlace de invitación…
invite-welcome = Tienes una invitación. Crea tu cuenta.
invite-signed-in = Has iniciado sesión. Un enlace de invitación es para una cuenta nueva: cierra la sesión para usarlo.
invite-ask-again = Pide uno nuevo a quien te lo envió.

not-found-title = Página no encontrada
not-found-note = No hay nada en esta dirección.
not-found-home = Ir a la página de inicio

## Settings

settings-appearance = Apariencia
appearance-system = Sistema
appearance-light = Claro
appearance-dark = Oscuro
settings-saved-on-device = Guardado en este dispositivo.
settings-profile-note = Nombre, foto, idioma, contraseña y cierre de sesión.
settings-appearance-note = Claro u oscuro, en este dispositivo.
settings-server-note = Registro e invitaciones de este servidor.
settings-about-note = Licencias de fuentes.
settings-households-note = Crea un hogar, únete a uno con un enlace y mira quién forma parte.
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


## Text the operating system shows

ios-local-network-usage = Se conecta a tu servidor de Household.

error-load-profile = No se pudo cargar tu perfil. { $reason }
error-save-profile = No se pudo guardar tu perfil. { $reason }
info-profile-saved = Tu perfil se ha guardado.
error-handle-rules = Un alias tiene de 3 a 30 caracteres: de la a a la z, cifras y guiones bajos.
error-handle-taken = Ese alias ya está en uso. Prueba otro.
error-first-name-missing = Escribe tu nombre.
error-name-unusable = Un nombre tiene como máximo 100 caracteres y ningún salto de línea.
error-birthday-invalid = Escribe una fecha a partir de 1900, como año-mes-día.
error-birthday-future = Un cumpleaños no puede estar en el futuro.
error-picture-too-large = Esa imagen es demasiado grande. Elige una de hasta 5 MB.
error-not-an-image = Ese archivo no es una imagen JPEG, PNG o WebP.
error-file-unreadable = No se pudo leer el archivo.
screen-profile = Perfil
onboarding-welcome-title = Hola, te damos la bienvenida.
onboarding-welcome-note = Unas preguntas para preparar tu perfil. Lleva alrededor de un minuto.
onboarding-start = Empezar
onboarding-progress = Paso { $number } de { $total }
onboarding-back = Atrás
onboarding-skip = Omitir
onboarding-continue = Continuar
onboarding-handle-title = Elige un alias
onboarding-handle-note = Es lo único que las demás personas ven de ti.
onboarding-name-title = ¿Cómo te llamas?
onboarding-private-note = Solo tú puedes verlo.
onboarding-region-note = Tomado de tu dispositivo. Cambia lo que no encaje.
onboarding-picture-title = Añade una foto
onboarding-picture-note = Solo tú puedes verla. Sin foto se muestran tus iniciales.
onboarding-birthday-title = ¿Cuándo es tu cumpleaños?
onboarding-done-title = ¡Todo listo!
onboarding-done-note = Tu perfil está guardado, @{ $handle }. Puedes cambiarlo cuando quieras en tu página de perfil.
onboarding-enter = Ir a Household
profile-loading = Cargando tu perfil…
profile-handle = Alias
profile-handle-hint = De 3 a 30 caracteres: de la a a la z, cifras y _. Las mayúsculas pasan a minúsculas.
profile-first-name = Nombre
profile-middle-name = Segundo nombre
profile-surname = Apellidos
profile-birthday = Cumpleaños
profile-optional = { $label } (opcional)
profile-birthday-hint = Año-mes-día, por ejemplo { $example }.
profile-choose-date = Elegir fecha
profile-ok = Aceptar
profile-cancel = Cancelar
profile-remove-birthday = Quitar cumpleaños
profile-save = Guardar perfil
profile-saving = Guardando…
profile-picture = Foto de perfil
profile-your-photo = Tu foto
profile-your-initials = Tus iniciales: { $initials }
profile-upload = Subir foto
profile-replace = Cambiar foto
profile-remove-photo = Quitar foto
profile-uploading = Guardando la imagen…
profile-picture-hint = JPEG, PNG o WebP, hasta 5 MB.
profile-region = Idioma y región
profile-region-note = Los cambios se guardan al momento, en todos tus dispositivos.
region-language = Idioma de la aplicación
region-format = Formato de fecha y números
region-currency = Moneda
region-first-weekday = Primer día de la semana
region-from-device = De tu dispositivo
region-use-device = Usar el ajuste del dispositivo
weekday-monday = Lunes
weekday-tuesday = Martes
weekday-wednesday = Miércoles
weekday-thursday = Jueves
weekday-friday = Viernes
weekday-saturday = Sábado
weekday-sunday = Domingo
currency-eur = Euro
currency-usd = Dólar estadounidense
currency-gbp = Libra esterlina
currency-chf = Franco suizo
currency-aud = Dólar australiano
currency-brl = Real brasileño
currency-cad = Dólar canadiense
currency-cny = Yuan chino
currency-czk = Corona checa
currency-dkk = Corona danesa
currency-huf = Forinto húngaro
currency-inr = Rupia india
currency-jpy = Yen japonés
currency-mxn = Peso mexicano
currency-nok = Corona noruega
currency-nzd = Dólar neozelandés
currency-pln = Esloti polaco
currency-sek = Corona sueca
currency-try = Lira turca
currency-zar = Rand sudafricano

## Households and spaces

screen-household = Hogar
space-switch = Espacio
space-personal = Personal
space-loading = Cargando…
space-new = Nuevo hogar o unirse con un enlace
space-current = Espacio: { $name }
household-create-title = Nuevo hogar
household-create-note = Un hogar comparte cosas entre quienes lo forman. Tú serás su propietario.
household-name = Nombre
household-name-error = Escribe un nombre de { $max } caracteres como máximo.
household-create = Crear hogar
household-creating = Creando el hogar…
household-link-title = Unirse a un hogar
household-link-label = Enlace de invitación
household-link-open = Abrir invitación
household-members = Miembros
household-members-loading = Cargando los miembros…
household-member-unnamed = Alguien sin nombre de usuario
household-member-you = Tú
household-role-owner = Propietario
household-role-member = Miembro
household-remove = Quitar
household-remove-label = Quitar a { $name }
household-removing = Quitando…
household-remove-title = ¿Quitar a { $name }?
household-remove-note = Perderá el acceso a { $name } de inmediato. Una nueva invitación le permite volver.
household-leave = Salir del hogar
household-leaving = Saliendo…
household-leave-title = ¿Salir de { $name }?
household-leave-note = Perderás el acceso de inmediato. Una nueva invitación te permite volver.
household-leave-last-note = Eres el único miembro, así que el hogar se eliminará. No se puede deshacer.
household-cancel = Cancelar
household-invites-note = Cada enlace permite unirse una vez a una persona con cuenta. Envíalo como quieras.
info-joined = Te has unido a { $name }.
info-no-longer-member = Ya no eres miembro de { $name }.

## A household invite that was opened

join-title = { $name } te invita a { $household }
join-title-unnamed = Tienes una invitación a { $household }
join-note = Acepta para compartir este hogar con sus miembros.
join-sign-in-open = Inicia sesión o crea una cuenta para responder.
join-sign-in-invite = Inicia sesión para responder. Si no tienes cuenta, pide una invitación a quien administra este servidor y vuelve a este enlace.
join-accept = Aceptar
join-decline = Rechazar
join-open-app = Abrir en la aplicación
join-joining = Uniéndote…
join-unchecked = No se pudo comprobar la invitación. Abre el enlace de nuevo para reintentarlo.

## Tareas
tasks-someone = Alguien
# $title es el título de la tarea.
tasks-complete = Marcar «{ $title }» como hecha
tasks-reopen = Marcar «{ $title }» como no hecha
tasks-sync-offline = Estás sin conexión. Los cambios se guardan en este dispositivo.
# $count es un número entero de cambios.
tasks-sync-offline-waiting = { $count ->
    [one] Estás sin conexión. { $count } cambio se enviará cuando vuelvas a tener conexión.
   *[other] Estás sin conexión. { $count } cambios se enviarán cuando vuelvas a tener conexión.
}
tasks-sync-waiting = { $count ->
    [one] Enviando { $count } cambio…
   *[other] Enviando { $count } cambios…
}
error-task-refused = El servidor no aceptó un cambio en una tarea, así que se descartó. { $reason }
error-task-title = Una tarea necesita un título de 1 a 200 caracteres.
error-task-note = Una nota puede tener hasta 2000 caracteres.
error-task-due = El día de vencimiento no es una fecha.
error-task-assignee = Solo un miembro del hogar puede recibir una tarea, y una tarea personal no tiene a quién asignarse.
tasks-add-heading = Nueva tarea
tasks-field-title = Título
tasks-field-note = Nota
tasks-field-due = Día de vencimiento
tasks-due-hint = Escribe el día así: 2026-12-24
tasks-field-assignee = Asignada a
tasks-assignee-nobody = Nadie
tasks-add = Añadir tarea
tasks-cancel = Cancelar
# $date es un día, escrito según la región.
tasks-due = Vence { $date }
# $name es el alias de una persona.
tasks-for = Para { $name }
tasks-overdue = Vencida
tasks-waiting = Aún sin enviar
tasks-empty-home-title = Aún no hay tareas aquí
tasks-empty-home-note = Añade la primera arriba. Funciona sin conexión.
tasks-empty-today-title = Nada vence hoy
tasks-empty-today-note = Aquí aparecen las tareas abiertas que vencen hoy o antes, de todos tus espacios.

## Contactos
contacts-heading = Contactos
contacts-search = Buscar contactos
contacts-add-heading = Nuevo contacto
contacts-edit-heading = Editar contacto
contacts-field-name = Nombre
contacts-field-role = Función
contacts-field-phone = Teléfono
contacts-field-email = Correo electrónico
contacts-field-note = Nota
contacts-add = Añadir contacto
contacts-save = Guardar
contacts-cancel = Cancelar
contacts-edit = Editar
contacts-delete = Eliminar
contacts-call-short = Llamar
contacts-write-short = Correo
# $name es el nombre del contacto.
contacts-call = Llamar a { $name }
contacts-write = Correo a { $name }
contacts-edit-named = Editar a { $name }
contacts-delete-named = Eliminar a { $name }
contacts-empty-title = Aún no hay contactos aquí
contacts-empty-note = Añade arriba los números de médicos, colegios y profesionales. Funciona sin conexión.
contacts-no-match-title = No se encontró ningún contacto
contacts-no-match-note = Nada coincide con tu búsqueda.
error-contact-refused = El servidor no aceptó un cambio en un contacto, así que se descartó. { $reason }
error-contact-name = Un contacto necesita un nombre de 1 a 200 caracteres.
error-contact-email = Eso no es una dirección de correo. Escríbela así: nombre@example.org.
error-contact-phone = Eso no es un número de teléfono. Usa cifras, con un + al principio si quieres.
error-contact-long = La función y el teléfono pueden tener hasta 200 caracteres y la nota hasta 2000.

## Inventario
inventory-heading = Inventario
inventory-search = Buscar en el inventario
inventory-add-heading = Nuevo objeto
inventory-edit-heading = Editar objeto
inventory-field-name = Nombre
inventory-field-place = Lugar
inventory-field-quantity = Cantidad
inventory-field-note = Nota
inventory-add = Añadir objeto
inventory-save = Guardar
inventory-cancel = Cancelar
inventory-edit = Editar
inventory-delete = Eliminar
# $name is the item's name.
inventory-edit-named = Editar { $name }
inventory-delete-named = Eliminar { $name }
inventory-empty-title = Aún no hay objetos aquí
inventory-empty-note = Añade arriba lo que tienes y dónde está, para encontrarlo después. Funciona sin conexión.
inventory-no-match-title = No se encontró ningún objeto
inventory-no-match-note = Nada coincide con tu búsqueda. Cada palabra que escribas debe aparecer en el nombre, el lugar o la nota.
error-item-refused = El servidor no aceptó un cambio en un objeto, así que se descartó. { $reason }
error-item-name = Un objeto necesita un nombre de 1 a 200 caracteres.
error-item-quantity = La cantidad debe ser un número entero de 1 a 1000000.
error-item-long = El lugar puede tener hasta 200 caracteres y la nota hasta 2000.

## Notas
error-note-refused = El servidor no aceptó un cambio en una nota, así que se descartó. { $reason }
error-note-empty = Una nota necesita un título o algo de texto.
error-note-title = El título de una nota puede tener hasta 200 caracteres.
error-note-text = Una nota puede tener hasta 20000 caracteres.
notes-add-heading = Nota nueva
notes-field-title = Título
notes-field-text = Texto
notes-add = Añadir nota
notes-save = Guardar
notes-cancel = Cancelar
notes-edit = Editar
notes-edit-heading = Editar nota
notes-delete = Eliminar
# $heading is the note's title or first line.
notes-edit-label = Editar la nota «{ $heading }»
# $heading is the note's title or first line.
notes-delete-label = Eliminar la nota «{ $heading }»
notes-search = Buscar notas
notes-waiting = Aún sin enviar
notes-empty-title = Aún no hay notas aquí
notes-empty-note = Añade la primera arriba. Funciona sin conexión.
notes-no-match-title = Ninguna nota coincide
notes-no-match-note = Prueba con otra palabra.
notes-heading = Notas

## Tareas recurrentes
routine-kind-chore = Tarea doméstica
routine-kind-maintenance = Mantenimiento
routine-kind-plant = Planta
routine-kind-pet = Mascota
routine-filter-all = Todas
routine-filter-chore = Tareas domésticas
routine-filter-maintenance = Mantenimiento
routine-filter-plant = Plantas
routine-filter-pet = Mascotas
routine-section-todo = Por hacer
routine-section-later = Más tarde
# $count is a whole number of days.
routine-every = { $count ->
    [one] Cada día
   *[other] Cada { $count } días
}
# $count is a whole number of days.
routine-late = { $count ->
    [one] { $count } día de retraso
   *[other] { $count } días de retraso
}
routine-due-today = Para hoy
# $count is a whole number of days, 2 or more.
routine-in = { $count ->
    [one] Para mañana
   *[other] Para dentro de { $count } días
}
# $date is a day, written for the locale.
routine-checked = Última vez: { $date }
routine-never = Nunca marcada
# $title is the task's title.
routine-check = Hecho: { $title }
routine-undo = Deshacer: { $title }
routine-edit = Editar: { $title }
routine-delete = Eliminar: { $title }
routine-delete-button = Eliminar
# $title is the task's title.
routine-delete-title = ¿Eliminar «{ $title }»?
routine-delete-note = La tarea recurrente se elimina para todos en este espacio. No se puede deshacer.
routine-save = Guardar
routine-cancel = Cancelar
routine-add-heading = Nueva tarea recurrente
routine-edit-heading = Editar tarea recurrente
routine-field-kind = Tipo
routine-field-every = Repetir cada (días)
routine-every-hint = Un número entero del 1 al 365
routine-add = Añadir tarea recurrente
routine-empty-todo-title = Nada por hacer
routine-empty-todo-note = Todo está al día por ahora.
routine-empty-later-title = Nada para más tarde
routine-empty-later-note = Las tareas marcadas esperan aquí hasta que vuelvan a tocar.
error-task-interval = Una tarea recurrente se repite cada 1 a 365 días.

## Calendario compartido
# $date es un día escrito con todas sus palabras, $count el número de entradas.
calendar-day-label = { $count ->
    [0] { $date }, sin entradas
    [one] { $date }, { $count } entrada
   *[other] { $date }, { $count } entradas
}
calendar-color-recipes = Rojo
calendar-color-cooking = Ámbar
calendar-color-money = Verde
calendar-color-home = Morado
error-entry-refused = El servidor no aceptó un cambio en una entrada del calendario, así que se descartó. { $reason }
error-entry-title = Una entrada necesita un título de 1 a 200 caracteres y un hogar al que pertenezcas.
error-entry-color = Elige uno de los colores ofrecidos.
error-entry-day = El día no es una fecha.
calendar-heading = Calendario
calendar-previous = Mes anterior
calendar-next = Mes siguiente
calendar-go-today = Ir a hoy
calendar-today = Hoy
calendar-tomorrow = Mañana
calendar-add-heading = Nueva entrada
calendar-edit-heading = Editar entrada
calendar-field-title = Título
calendar-field-color = Color
calendar-field-day = Día
calendar-field-space = Calendario
calendar-space-fixed = El calendario no se puede cambiar después.
calendar-add = Añadir entrada
calendar-save = Guardar
calendar-cancel = Cancelar
calendar-edit = Editar
calendar-delete = Eliminar
# $title es el título de la entrada.
calendar-edit-label = Editar «{ $title }»
calendar-delete-label = Eliminar «{ $title }»
# $name es el alias de una persona.
calendar-by = De { $name }
calendar-empty-day = No hay nada este día.
calendar-empty-today = Hoy no hay nada.
calendar-empty-tomorrow = Mañana no hay nada.
calendar-pick-day = Elige un día para ver sus entradas.

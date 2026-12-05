package com.schnurrpfeiferei.household

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.schnurrpfeiferei.household.design.IconPath
import com.schnurrpfeiferei.household.design.Radius
import com.schnurrpfeiferei.household.design.Size
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type
import java.io.ByteArrayOutputStream
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.householdcore.CalendarDate
import uniffi.householdcore.DateLength
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdSnapshot
import uniffi.householdcore.MascotMove
import uniffi.householdcore.OnboardingStep
import uniffi.householdcore.ProfileView
import uniffi.householdcore.RegionSetting
import uniffi.householdcore.SettingView

/** A little more than the largest picture, so that the core can refuse it. */
private const val MOST_BYTES = 5 * 1024 * 1024 + 1

/** The longest side a converted or shown picture needs. */
private const val LONGEST_SIDE = 1600

/** What is typed into the detail fields, until the saved details change. */
class Drafts(profile: ProfileView?) {
    var handle by mutableStateOf(profile?.handle.orEmpty())
    var firstName by mutableStateOf(profile?.firstName.orEmpty())
    var middleName by mutableStateOf(profile?.middleName.orEmpty())
    var surname by mutableStateOf(profile?.surname.orEmpty())
    var birthday by mutableStateOf(profile?.birthday.orEmpty())
}

@Composable
fun rememberDrafts(profile: ProfileView?): Drafts = remember(profile?.revision) { Drafts(profile) }

/** Sends the fields of a wizard step, or all of them from the profile page. */
private fun save(drafts: Drafts, step: OnboardingStep?) = HouseholdEvent.SaveProfile(
    handle = drafts.handle.takeIf { step == null || step == OnboardingStep.HANDLE },
    firstName = drafts.firstName.takeIf { step == null || step == OnboardingStep.NAME },
    middleName = drafts.middleName.takeIf { step == null || step == OnboardingStep.NAME },
    surname = drafts.surname.takeIf { step == null || step == OnboardingStep.NAME },
    birthday = drafts.birthday.takeIf { step == null || step == OnboardingStep.BIRTHDAY },
)

@Composable
private fun optional(key: String): String = t("profile-optional", "label" to t(key))

@Composable
private fun Detail(
    label: String,
    value: String,
    onChange: (String) -> Unit,
    error: String?,
    onDone: () -> Unit,
    keyboard: KeyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words),
) {
    KField(
        label,
        value,
        onChange,
        error = error,
        errorIcon = IconPath.warn,
        keyboardOptions = keyboard.copy(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { onDone() }),
    )
}

@Composable
private fun HandleField(profile: ProfileView, drafts: Drafts, onDone: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
        Detail(
            t("profile-handle"),
            drafts.handle,
            { drafts.handle = it },
            profile.errors.handle,
            onDone,
            KeyboardOptions(keyboardType = KeyboardType.Ascii, autoCorrectEnabled = false),
        )
        MetaText(t("profile-handle-hint"))
    }
}

@Composable
private fun NameFields(profile: ProfileView, drafts: Drafts, onDone: () -> Unit) {
    val errors = profile.errors
    Detail(t("profile-first-name"), drafts.firstName, { drafts.firstName = it }, errors.firstName, onDone)
    Detail(optional("profile-middle-name"), drafts.middleName, { drafts.middleName = it }, errors.middleName, onDone)
    Detail(optional("profile-surname"), drafts.surname, { drafts.surname = it }, errors.surname, onDone)
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BirthdayField(profile: ProfileView, drafts: Drafts) {
    var choosing by remember { mutableStateOf(false) }
    val texts = LocalTexts.current
    val date = remember(drafts.birthday) { runCatching { LocalDate.parse(drafts.birthday) }.getOrNull() }
    val shown = date?.let {
        texts.date(CalendarDate(it.year, it.monthValue.toUByte(), it.dayOfMonth.toUByte()), DateLength.LONG)
    }
    Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
        val label = optional("profile-birthday")
        KText(label, Type.label)
        KButton(
            shown ?: t("profile-choose-date"),
            { choosing = true },
            Modifier.fillMaxWidth().semantics { stateDescription = label },
            kind = ButtonKind.OUTLINE,
        )
        profile.errors.birthday?.let { ErrorText(it) }
    }
    if (choosing) {
        val start = date?.atStartOfDay()?.toInstant(ZoneOffset.UTC)?.toEpochMilli()
        val state = rememberDatePickerState(
            initialSelectedDateMillis = start,
            yearRange = 1900..LocalDate.now().year,
        )
        DatePickerDialog(
            onDismissRequest = { choosing = false },
            confirmButton = {
                KButton(t("profile-ok"), {
                    state.selectedDateMillis?.let {
                        drafts.birthday = Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()
                    }
                    choosing = false
                }, kind = ButtonKind.QUIET)
            },
            dismissButton = {
                KButton(t("profile-cancel"), { choosing = false }, kind = ButtonKind.QUIET)
            },
        ) {
            DatePicker(state)
        }
    }
}

@Composable
private fun ErrorText(error: String) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(Space.s2),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KIcon(IconPath.warn, Kiesel.palette.danger)
        KText(error, Type.label, color = Kiesel.palette.danger)
    }
}

/** Decodes a picture no larger than needed, turned the way it was taken. */
private fun decode(source: () -> Bitmap?): Bitmap? = runCatching(source).getOrNull()

private fun bitmap(context: Context, uri: Uri): Bitmap? = decode {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
        ImageDecoder.decodeBitmap(ImageDecoder.createSource(context.contentResolver, uri)) { decoder, info, _ ->
            val longest = maxOf(info.size.width, info.size.height)
            decoder.setTargetSampleSize(maxOf(1, longest / LONGEST_SIDE))
            decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
        }
    } else {
        context.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it) }
    }
}

/**
 * The bytes to upload: the chosen file if it is a kind the server takes, and
 * otherwise, such as for HEIF photos, a JPEG copy. `null` if it cannot be read.
 */
private fun upload(context: Context, uri: Uri): ByteArray? = runCatching {
    val type = context.contentResolver.getType(uri)
    if (type in listOf("image/jpeg", "image/png", "image/webp")) {
        context.contentResolver.openInputStream(uri)?.use { stream ->
            val file = ByteArrayOutputStream()
            val buffer = ByteArray(64 * 1024)
            while (file.size() < MOST_BYTES) {
                val read = stream.read(buffer, 0, minOf(buffer.size, MOST_BYTES - file.size()))
                if (read < 0) break
                file.write(buffer, 0, read)
            }
            file.toByteArray()
        }
    } else {
        bitmap(context, uri)?.let {
            val file = ByteArrayOutputStream()
            it.compress(Bitmap.CompressFormat.JPEG, 90, file)
            file.toByteArray()
        }
    }
}.getOrNull()

private fun shown(file: ByteArray): ImageBitmap? = decode {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
        val source = ImageDecoder.createSource(java.nio.ByteBuffer.wrap(file))
        ImageDecoder.decodeBitmap(source) { decoder, info, _ ->
            val longest = maxOf(info.size.width, info.size.height)
            decoder.setTargetSampleSize(maxOf(1, longest / LONGEST_SIDE))
        }
    } else {
        BitmapFactory.decodeByteArray(file, 0, file.size)
    }
}?.asImageBitmap()

/** The picture or the initials, and the buttons that change it. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun PictureBlock(profile: ProfileView, picture: () -> ByteArray?, send: (HouseholdEvent) -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var unreadable by remember { mutableStateOf(false) }
    val image = remember(profile.pictureRevision) {
        if (profile.pictureRevision == 0uL) null else picture()?.let(::shown)
    }
    val chooser = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri != null) {
            scope.launch {
                val file = withContext(Dispatchers.IO) { upload(context, uri) }
                unreadable = file == null
                if (file != null) send(HouseholdEvent.UploadPicture(file))
            }
        }
    }
    val palette = Kiesel.palette
    val name = if (image != null) {
        t("profile-your-photo")
    } else {
        t("profile-your-initials", "initials" to profile.initials)
    }
    Column(
        Modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(Space.s3),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            Modifier
                .size(128.dp)
                .clip(CircleShape)
                .background(palette.homeWash)
                .clearAndSetSemantics { contentDescription = name },
            contentAlignment = Alignment.Center,
        ) {
            if (image != null) {
                Image(image, contentDescription = null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
            } else {
                KText(profile.initials, Type.display.copy(fontSize = 48.sp), color = palette.home)
            }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s2, Alignment.CenterHorizontally)) {
            KButton(
                t(if (profile.hasPicture) "profile-replace" else "profile-upload"),
                {
                    unreadable = false
                    chooser.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                },
                kind = ButtonKind.OUTLINE,
                small = true,
                enabled = !profile.uploading,
            )
            if (profile.hasPicture && !profile.uploading) {
                KButton(
                    t("profile-remove-photo"),
                    { send(HouseholdEvent.RemovePicture) },
                    kind = ButtonKind.QUIET,
                    small = true,
                )
            }
        }
        MetaText(t("profile-picture-hint"))
        if (profile.uploading) MetaText(t("profile-uploading"))
        val error = profile.errors.picture ?: if (unreadable) t("error-file-unreadable") else null
        error?.let { ErrorText(it) }
    }
}

/** One language or region setting: its name, source and choices. */
@Composable
private fun Setting(setting: RegionSetting, key: String, view: SettingView, send: (HouseholdEvent) -> Unit) {
    val label = t(key)
    Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(Space.s2),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            KText(label, Type.label, Modifier.weight(1f))
            if (view.fromDevice) {
                MetaText(t("region-from-device"))
            } else {
                KButton(
                    t("region-use-device"),
                    { send(HouseholdEvent.SetRegion(setting, null)) },
                    kind = ButtonKind.QUIET,
                    small = true,
                )
            }
        }
        val choose = { value: String -> send(HouseholdEvent.SetRegion(setting, value)) }
        if (setting == RegionSetting.FIRST_WEEKDAY) {
            KColumnTrack(Modifier.fillMaxWidth().selectableGroup()) {
                for (option in view.options) {
                    KChoice(view.selected == option.value, { choose(option.value) }, Modifier.fillMaxWidth()) { color ->
                        KText(option.label, Type.label, Modifier.padding(horizontal = Space.s4), color)
                    }
                }
            }
        } else {
            var open by remember { mutableStateOf(false) }
            val current = view.options.firstOrNull { it.value == view.selected }?.label ?: view.selected
            Box {
                KButton(
                    current,
                    { open = true },
                    Modifier.fillMaxWidth().semantics { stateDescription = label },
                    kind = ButtonKind.OUTLINE,
                )
                DropdownMenu(open, { open = false }) {
                    for (option in view.options) {
                        DropdownMenuItem(
                            text = { KText(option.label, Type.body) },
                            onClick = {
                                open = false
                                choose(option.value)
                            },
                            trailingIcon = if (option.value == view.selected) {
                                { KIcon(IconPath.tick, Kiesel.palette.ink) }
                            } else {
                                null
                            },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun RegionBlock(profile: ProfileView, send: (HouseholdEvent) -> Unit) {
    val region = profile.region
    Setting(RegionSetting.LANGUAGE, "region-language", region.language, send)
    Setting(RegionSetting.FORMAT, "region-format", region.format, send)
    Setting(RegionSetting.CURRENCY, "region-currency", region.currency, send)
    Setting(RegionSetting.FIRST_WEEKDAY, "region-first-weekday", region.firstWeekday, send)
}

@Composable
fun ColumnScope.ProfilePage(
    snapshot: HouseholdSnapshot,
    picture: () -> ByteArray?,
    send: (HouseholdEvent) -> Unit,
) {
    val profile = snapshot.profile
    if (profile == null) {
        MetaText(t("profile-loading"))
        return
    }
    val drafts = rememberDrafts(profile)
    val submit = { send(save(drafts, null)) }
    KCard {
        KText(t("profile-picture"), Type.label)
        PictureBlock(profile, picture, send)
    }
    KCard {
        HandleField(profile, drafts, submit)
        NameFields(profile, drafts, submit)
        BirthdayField(profile, drafts)
        if (profile.birthday.isNotEmpty()) {
            KButton(
                t("profile-remove-birthday"),
                { send(HouseholdEvent.SaveProfile(null, null, null, null, "")) },
                kind = ButtonKind.QUIET,
                small = true,
            )
        }
        KButton(
            t(if (profile.saving) "profile-saving" else "profile-save"),
            submit,
            Modifier.fillMaxWidth(),
            enabled = !profile.saving,
        )
        snapshot.info?.let { MetaText(it) }
    }
    KCard {
        KText(t("profile-region"), Type.label)
        RegionBlock(profile, send)
        MetaText(t("profile-region-note"))
    }
    AccountCards(snapshot, send)
}

/** Shown while it is not yet known whether the wizard is due. */
@Composable
fun AwaitingScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    Box(modifier.padding(Size.gutter), contentAlignment = Alignment.Center) {
        KCard(Modifier.widthIn(max = 352.dp)) {
            KText(t("profile-loading"), Type.title)
            ErrorLine(snapshot.error, send)
            KButton(t("settings-sign-out"), { send(HouseholdEvent.Logout) }, kind = ButtonKind.QUIET)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun Wizard(
    snapshot: HouseholdSnapshot,
    picture: () -> ByteArray?,
    send: (HouseholdEvent) -> Unit,
    modifier: Modifier,
) {
    val onboarding = snapshot.onboarding ?: return
    val profile = snapshot.profile ?: return
    val step = onboarding.step
    val drafts = rememberDrafts(profile)
    val framed = step == OnboardingStep.WELCOME || step == OnboardingStep.DONE
    val busy = profile.saving || (step == OnboardingStep.PICTURE && profile.uploading)
    val submit = {
        when (step) {
            OnboardingStep.HANDLE, OnboardingStep.NAME, OnboardingStep.BIRTHDAY -> send(save(drafts, step))
            else -> send(HouseholdEvent.OnboardingNext)
        }
    }
    BackHandler(!framed) { send(HouseholdEvent.OnboardingBack) }
    BoxWithConstraints(modifier, contentAlignment = Alignment.TopCenter) {
        val height = maxHeight
        // Each step opens scrolled to its top.
        val scroll = key(step) { rememberScrollState() }
        Column(
            Modifier
                .widthIn(max = 480.dp)
                .fillMaxWidth()
                .verticalScroll(scroll)
                // The actions sit at the bottom while there is room.
                .heightIn(min = height)
                .padding(Size.gutter),
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(Space.s4)) {
                Row(
                    horizontalArrangement = Arrangement.spacedBy(Space.s3, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    if (onboarding.number > 0u) {
                        val label = t("onboarding-progress", "number" to onboarding.number.toInt(), "total" to onboarding.total.toInt())
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Space.s1)) {
                            MetaText(label)
                            KMeter(onboarding.number.toFloat() / onboarding.total.toFloat(), label, Kiesel.palette.inverse)
                        }
                    }
                    KButton(
                        t("settings-sign-out"),
                        { send(HouseholdEvent.Logout) },
                        kind = ButtonKind.QUIET,
                        small = true,
                    )
                }
                ErrorLine(snapshot.error, send)
                if (framed) {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .background(Kiesel.palette.sunken, RoundedCornerShape(Radius.large))
                            .padding(Space.s3),
                    ) {
                        key(step) {
                            Mascot(if (step == OnboardingStep.WELCOME) MascotMove.HELLO else MascotMove.DONE)
                        }
                    }
                }
                val title = when (step) {
                    OnboardingStep.WELCOME -> t("onboarding-welcome-title")
                    OnboardingStep.HANDLE -> t("onboarding-handle-title")
                    OnboardingStep.NAME -> t("onboarding-name-title")
                    OnboardingStep.REGION -> t("profile-region")
                    OnboardingStep.PICTURE -> t("onboarding-picture-title")
                    OnboardingStep.BIRTHDAY -> t("onboarding-birthday-title")
                    OnboardingStep.DONE -> t("onboarding-done-title")
                }
                val note = when (step) {
                    OnboardingStep.WELCOME -> t("onboarding-welcome-note")
                    OnboardingStep.HANDLE -> t("onboarding-handle-note")
                    OnboardingStep.REGION -> t("onboarding-region-note")
                    OnboardingStep.PICTURE -> t("onboarding-picture-note")
                    OnboardingStep.NAME, OnboardingStep.BIRTHDAY -> t("onboarding-private-note")
                    OnboardingStep.DONE -> t("onboarding-done-note", "handle" to profile.handle)
                }
                val align = if (framed) TextAlign.Center else TextAlign.Start
                KText(
                    title,
                    (if (framed) Type.displayPhone else Type.title).copy(textAlign = align),
                    Modifier.fillMaxWidth().semantics { heading() },
                )
                KText(note, Type.note.copy(textAlign = align), Modifier.fillMaxWidth(), Kiesel.palette.inkSoft)
                when (step) {
                    OnboardingStep.HANDLE -> HandleField(profile, drafts, submit)
                    OnboardingStep.NAME -> NameFields(profile, drafts, submit)
                    OnboardingStep.REGION -> RegionBlock(profile, send)
                    OnboardingStep.PICTURE -> PictureBlock(profile, picture, send)
                    OnboardingStep.BIRTHDAY -> BirthdayField(profile, drafts)
                    OnboardingStep.WELCOME, OnboardingStep.DONE -> Unit
                }
            }
            FlowRow(
                Modifier.fillMaxWidth().padding(top = Space.s4),
                horizontalArrangement = Arrangement.spacedBy(Space.s2, Alignment.End),
                verticalArrangement = Arrangement.spacedBy(Space.s2),
            ) {
                if (!framed) {
                    KButton(t("onboarding-back"), { send(HouseholdEvent.OnboardingBack) }, kind = ButtonKind.QUIET)
                }
                if (onboarding.canSkip) {
                    KButton(t("onboarding-skip"), { send(HouseholdEvent.OnboardingSkip) }, kind = ButtonKind.OUTLINE)
                }
                val label = when {
                    busy -> "profile-saving"
                    step == OnboardingStep.WELCOME -> "onboarding-start"
                    step == OnboardingStep.DONE -> "onboarding-enter"
                    else -> "onboarding-continue"
                }
                // The main button takes the rest of its line.
                KButton(t(label), submit, Modifier.weight(1f), enabled = !busy)
            }
        }
    }
}

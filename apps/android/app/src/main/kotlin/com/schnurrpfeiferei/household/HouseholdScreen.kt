package com.schnurrpfeiferei.household

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.ui.unit.dp
import androidx.activity.compose.BackHandler
import com.schnurrpfeiferei.household.design.IconPath
import com.schnurrpfeiferei.household.design.Radius
import com.schnurrpfeiferei.household.design.Size
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type
import uniffi.householdcore.Appearance
import uniffi.householdcore.Connection
import uniffi.householdcore.Destination
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdSnapshot
import uniffi.householdcore.JoinStep
import uniffi.householdcore.SpacesView

/** An area with its icon and the catalog key of its name. */
private data class Area(val to: Destination, val icon: String, val key: String)

private val areas = listOf(
    Area(Destination.TODAY, IconPath.today, "area-today"),
    Area(Destination.KITCHEN, IconPath.kitchen, "area-kitchen"),
    Area(Destination.MONEY, IconPath.money, "area-money"),
    Area(Destination.HOME, IconPath.home, "area-home"),
)

/** The catalog key of a screen's title. */
private fun title(destination: Destination) = when (destination) {
    Destination.TODAY -> "area-today"
    Destination.KITCHEN -> "area-kitchen"
    Destination.MONEY -> "area-money"
    Destination.HOME -> "area-home"
    Destination.SETTINGS -> "screen-settings"
    Destination.PROFILE -> "screen-profile"
    Destination.APPEARANCE -> "screen-appearance"
    Destination.HOUSEHOLD -> "screen-household"
    Destination.ABOUT -> "screen-about"
}

/** What the settings menu says about a category: the catalog key of its note. */
private fun settingsNote(destination: Destination): String? = when (destination) {
    Destination.PROFILE -> "settings-profile-note"
    Destination.APPEARANCE -> "settings-appearance-note"
    Destination.HOUSEHOLD -> "settings-households-note"
    Destination.ABOUT -> "settings-about-note"
    else -> null
}

@Composable
fun HouseholdScreen(
    snapshot: HouseholdSnapshot,
    picture: () -> ByteArray?,
    send: (HouseholdEvent) -> Unit,
) {
    val root = Modifier
        .fillMaxSize()
        .background(Kiesel.palette.paper)
        .safeDrawingPadding()
        .imePadding()
    val join = snapshot.join
    // An invite shows instead of the app, along with the sign-in form while
    // nobody is signed in.
    if (join != null && join.step != JoinStep.SIGN_IN) {
        JoinScreen(join, snapshot.error, send, root)
        return
    }
    when (snapshot.connection) {
        is Connection.LoggedOut, is Connection.SigningIn -> LoginScreen(snapshot, send, root)
        else -> when {
            snapshot.awaitingProfile -> AwaitingScreen(snapshot, send, root)
            snapshot.onboarding != null -> Wizard(snapshot, picture, send, root)
            else -> Shell(snapshot, picture, send, root)
        }
    }
}

@Composable
private fun LoginScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    var email by rememberSaveable(snapshot.lastEmail) { mutableStateOf(snapshot.lastEmail) }
    // The password is kept only while the form is on screen, never saved.
    var password by remember { mutableStateOf("") }
    var registering by rememberSaveable { mutableStateOf(false) }
    val signIn = {
        send(
            if (registering) HouseholdEvent.Register(email, password) else HouseholdEvent.Login(email, password),
        )
    }
    Box(
        modifier.verticalScroll(rememberScrollState()).padding(Size.gutter),
        contentAlignment = Alignment.Center,
    ) {
        KCard(Modifier.widthIn(max = 352.dp)) {
            KText(t("app-name"), Type.title)
            snapshot.join?.let { join ->
                Invitation(join)
                KButton(
                    join.dismissLabel,
                    { send(HouseholdEvent.DismissInvite) },
                    kind = ButtonKind.QUIET,
                    small = true,
                )
            }
            KField(
                t("login-email"),
                email,
                { email = it },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, imeAction = ImeAction.Next),
            )
            KField(
                t("login-password"),
                password,
                { password = it },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Go),
                keyboardActions = KeyboardActions(onGo = { signIn() }),
                secret = true,
            )
            if (registering) {
                MetaText(t("login-password-hint") + " " + t("login-first-account"))
            }
            val busy = snapshot.connection is Connection.SigningIn
            val label = when {
                busy && registering -> "login-creating"
                busy -> "login-signing-in"
                registering -> "login-register"
                else -> "login-sign-in"
            }
            KButton(t(label), signIn, Modifier.fillMaxWidth(), enabled = !busy)
            KButton(
                t(if (registering) "login-to-sign-in" else "login-to-register"),
                { registering = !registering },
                Modifier.fillMaxWidth(),
                kind = ButtonKind.QUIET,
            )
            ErrorLine(snapshot.error, send)
        }
    }
}

/**
 * On a phone the four areas float over the screen in an island, on anything
 * wider a sidebar sits beside it. A second island with the page's search and
 * add is for pages that have something to search or add; this app has none yet.
 */
@Composable
private fun Shell(
    snapshot: HouseholdSnapshot,
    picture: () -> ByteArray?,
    send: (HouseholdEvent) -> Unit,
    modifier: Modifier,
) {
    val destination = snapshot.destination
    val go: (Destination) -> Unit = { send(HouseholdEvent.Navigate(it)) }
    // The system's back gesture leaves a sub screen, then returns to Today.
    BackHandler(destination != Destination.TODAY) {
        go(
            when (destination) {
                in snapshot.settingsMenu -> Destination.SETTINGS
                else -> Destination.TODAY
            },
        )
    }
    BoxWithConstraints(modifier) {
        if (maxWidth < Size.tabletFrom) {
            Box(Modifier.fillMaxSize()) {
                Screen(snapshot, picture, send, phone = true, Modifier.fillMaxSize())
                AreaIsland(
                    destination,
                    go,
                    Modifier
                        .align(Alignment.BottomStart)
                        .navigationBarsPadding()
                        .padding(start = Space.s3, bottom = Space.s4),
                )
            }
        } else {
            Row(Modifier.fillMaxSize()) {
                Sidebar(destination, go)
                Screen(snapshot, picture, send, phone = false, Modifier.weight(1f))
            }
        }
    }
}

/** The four areas on a rounded shelf that floats over the bottom of the screen. */
@Composable
private fun AreaIsland(current: Destination, go: (Destination) -> Unit, modifier: Modifier) {
    val palette = Kiesel.palette
    val shape = RoundedCornerShape(Radius.pill)
    Row(
        modifier
            .shadow(6.dp, shape, ambientColor = palette.shadow, spotColor = palette.shadow)
            .clip(shape)
            .background(palette.surface)
            .border(1.dp, palette.line, shape)
            .padding(Space.s2)
            .selectableGroup(),
        horizontalArrangement = Arrangement.spacedBy(Space.s1),
    ) {
        for (area in areas) {
            val selected = area.to == current
            val name = t(area.key)
            Box(
                Modifier
                    .size(Size.control)
                    .clip(shape)
                    .background(if (selected) palette.inverse else Color.Transparent)
                    .selectable(selected, role = Role.Tab) { go(area.to) }
                    .semantics { contentDescription = name },
                contentAlignment = Alignment.Center,
            ) {
                KIcon(area.icon, if (selected) palette.onInverse else palette.inkSoft)
            }
        }
    }
}

@Composable
private fun Sidebar(current: Destination, go: (Destination) -> Unit) {
    val palette = Kiesel.palette
    Column(
        Modifier
            .width(Size.sidebar)
            .fillMaxHeight()
            .background(palette.sunken)
            .verticalScroll(rememberScrollState())
            .padding(horizontal = Space.s3, vertical = Space.s4)
            .selectableGroup(),
        verticalArrangement = Arrangement.spacedBy(Space.s1),
    ) {
        KText(t("app-name"), Type.item, Modifier.padding(start = Space.s3, bottom = Space.s4))
        for (area in areas) SidebarEntry(area, current, go)
    }
}

@Composable
private fun SidebarEntry(area: Area, current: Destination, go: (Destination) -> Unit) {
    val palette = Kiesel.palette
    val selected = area.to == current
    val color = if (selected) palette.ink else palette.inkSoft
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = Size.control)
            .clip(RoundedCornerShape(Radius.pill))
            .background(if (selected) palette.surface else Color.Transparent)
            .selectable(selected, role = Role.Tab) { go(area.to) }
            .padding(horizontal = Space.s3),
        horizontalArrangement = Arrangement.spacedBy(Space.s3),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KIcon(area.icon, color)
        KText(t(area.key), Type.label, color = color)
    }
}

@Composable
private fun Screen(
    snapshot: HouseholdSnapshot,
    picture: () -> ByteArray?,
    send: (HouseholdEvent) -> Unit,
    phone: Boolean,
    modifier: Modifier,
) {
    val destination = snapshot.destination
    // Each screen opens scrolled to its top.
    val scroll = key(destination) { rememberScrollState() }
    Box(modifier.fillMaxSize(), contentAlignment = Alignment.TopCenter) {
        Column(
            Modifier
                .widthIn(max = Size.column)
                .fillMaxSize()
                .verticalScroll(scroll)
                .padding(Size.gutter),
            verticalArrangement = Arrangement.spacedBy(Space.s4),
        ) {
            val spaces = snapshot.spaces
            Header(destination, snapshot.settingsMenu, phone, spaces, snapshot.homeSection, send) { send(HouseholdEvent.Navigate(it)) }
            ErrorLine(snapshot.error, send)
            spaces?.let { SpaceNotice(it, send) }
            when (destination) {
                Destination.TODAY -> Empty(t("today-empty-title"), t("today-empty-note"))
                Destination.KITCHEN -> Empty(t("kitchen-empty-title"), t("kitchen-empty-note"))
                Destination.MONEY -> Empty(t("money-empty-title"), t("money-empty-note"))
                Destination.HOME -> HomePage(snapshot, send)
                Destination.SETTINGS -> SettingsMenu(snapshot.settingsMenu) { send(HouseholdEvent.Navigate(it)) }
                Destination.PROFILE -> ProfilePage(snapshot, picture, send)
                Destination.APPEARANCE -> AppearancePage(snapshot.appearance, send)
                Destination.ABOUT -> AboutPage()
                Destination.HOUSEHOLD -> spaces?.let { HouseholdPage(it, send) }
            }
            // Clears the island that floats over the bottom.
            if (phone) Spacer(Modifier.height(Size.control + Space.s7))
        }
    }
}

@Composable
private fun Header(
    destination: Destination,
    settingsMenu: List<Destination>,
    phone: Boolean,
    spaces: SpacesView?,
    homeSection: uniffi.householdcore.HomeSection?,
    send: (HouseholdEvent) -> Unit,
    go: (Destination) -> Unit,
) {
    val area = areas.any { it.to == destination }
    val style = when {
        !area -> Type.title
        phone -> Type.displayPhone
        else -> Type.display
    }
    Row(
        horizontalArrangement = Arrangement.spacedBy(Space.s3),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // A Home page has a way back to the overview.
        if (destination == Destination.HOME && homeSection != null) {
            KIconButton(IconPath.back, t("action-back-to-home")) { send(HouseholdEvent.OpenHomeSection(null)) }
        }
        // A settings category has a way back to the menu.
        if (destination in settingsMenu) {
            KIconButton(IconPath.back, t("action-back-to-settings")) { go(Destination.SETTINGS) }
        }
        KText(
            t(if (homeSection != null && destination == Destination.HOME) "home-section-inventory" else title(destination)),
            style,
            Modifier
                .weight(1f)
                .semantics { heading() },
        )
        spaces?.let { SpaceSwitcher(it, send) }
        KIconButton(IconPath.settings, t("screen-settings")) { go(Destination.SETTINGS) }
    }
}

@Composable
private fun Empty(headline: String, detail: String) {
    KCard(flat = true) {
        KText(headline, Type.item)
        NoteText(detail)
    }
}

/** One button per settings category, with its note. */
@Composable
private fun ColumnScope.SettingsMenu(entries: List<Destination>, go: (Destination) -> Unit) {
    for (to in entries) {
        KCard {
            KButton(t(title(to)), { go(to) }, kind = ButtonKind.OUTLINE)
            settingsNote(to)?.let { MetaText(t(it)) }
        }
    }
}

/** How the app looks on this device. */
@Composable
private fun ColumnScope.AppearancePage(appearance: Appearance, send: (HouseholdEvent) -> Unit) {
    KCard {
        KText(t("settings-appearance"), Type.label)
        KTrack(Modifier.selectableGroup()) {
            for ((choice, key) in listOf(
                Appearance.SYSTEM to "appearance-system",
                Appearance.LIGHT to "appearance-light",
                Appearance.DARK to "appearance-dark",
            )) {
                KChoice(
                    selected = appearance == choice,
                    onClick = { send(HouseholdEvent.SetAppearance(choice)) },
                ) { color -> KText(t(key), Type.label, Modifier.padding(horizontal = Space.s4), color) }
            }
        }
        MetaText(t("settings-saved-on-device"))
    }
}

/** Change password and sign out, for the bottom of the profile page. */
@Composable
fun ColumnScope.AccountCards(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    var current by remember { mutableStateOf("") }
    var next by remember { mutableStateOf("") }
    // Clear the fields once the server accepted the new password.
    LaunchedEffect(snapshot.passwordInfo) {
        if (snapshot.passwordInfo != null) {
            current = ""
            next = ""
        }
    }
    KCard {
        KText(t("settings-password"), Type.label)
        KField(t("settings-current-password"), current, { current = it }, secret = true)
        KField(t("settings-new-password"), next, { next = it }, secret = true)
        MetaText(t("login-password-hint"))
        KButton(
            t(if (snapshot.changingPassword) "settings-changing-password" else "settings-change-password"),
            { send(HouseholdEvent.ChangePassword(current, next)) },
            Modifier.fillMaxWidth(),
            enabled = !snapshot.changingPassword,
        )
        snapshot.passwordInfo?.let { MetaText(it) }
    }
    KButton(t("settings-sign-out"), { send(HouseholdEvent.Logout) }, kind = ButtonKind.QUIET)
}

/** The font licences. */
@Composable
private fun ColumnScope.AboutPage() {
    var showLicences by rememberSaveable { mutableStateOf(false) }
    KCard {
        KButton(
            t(if (showLicences) "settings-hide-font-licences" else "settings-font-licences"),
            { showLicences = !showLicences },
            kind = ButtonKind.OUTLINE,
        )
    }
    if (showLicences) {
        val assets = LocalContext.current.assets
        for (file in listOf("newsreader-OFL.txt", "figtree-OFL.txt")) {
            MetaText(assets.open("licences/$file").bufferedReader().use { it.readText() })
        }
    }
}

@Composable
fun ErrorLine(error: String?, send: (HouseholdEvent) -> Unit) {
    if (error == null) return
    Row(
        horizontalArrangement = Arrangement.spacedBy(Space.s2),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KIcon(IconPath.warn, Kiesel.palette.danger)
        KText(error, Type.label, Modifier.weight(1f), Kiesel.palette.danger)
        KButton(t("action-dismiss"), { send(HouseholdEvent.DismissError) }, kind = ButtonKind.QUIET, small = true)
    }
}

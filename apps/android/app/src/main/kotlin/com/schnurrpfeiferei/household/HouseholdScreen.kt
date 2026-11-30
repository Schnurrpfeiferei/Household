package com.schnurrpfeiferei.household

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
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

private data class Area(val to: Destination, val icon: String, val name: String)

private val areas = listOf(
    Area(Destination.TODAY, IconPath.today, "Today"),
    Area(Destination.KITCHEN, IconPath.kitchen, "Kitchen"),
    Area(Destination.MONEY, IconPath.money, "Money"),
    Area(Destination.HOME, IconPath.home, "Home"),
)

private fun title(destination: Destination) = when (destination) {
    Destination.TODAY -> "Today"
    Destination.KITCHEN -> "Kitchen"
    Destination.MONEY -> "Money"
    Destination.HOME -> "Home"
    Destination.SETTINGS -> "Settings"
    Destination.COMPONENTS -> "Design components"
}

@Composable
fun HouseholdScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    val root = Modifier
        .fillMaxSize()
        .background(Kiesel.palette.paper)
        .safeDrawingPadding()
        .imePadding()
    when (snapshot.connection) {
        is Connection.LoggedOut, is Connection.SigningIn -> LoginScreen(snapshot, send, root)
        else -> Shell(snapshot, send, root)
    }
}

@Composable
private fun LoginScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    var username by rememberSaveable(snapshot.lastUsername) {
        mutableStateOf(snapshot.lastUsername)
    }
    val signIn = { send(HouseholdEvent.Login(username)) }
    Box(modifier.padding(Size.gutter), contentAlignment = Alignment.Center) {
        KCard(Modifier.widthIn(max = 352.dp)) {
            KText("Household", Type.title)
            KField(
                "User name",
                username,
                { username = it },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                keyboardActions = KeyboardActions(onGo = { signIn() }),
            )
            val busy = snapshot.connection is Connection.SigningIn
            KButton(
                if (busy) "Signing in…" else "Sign in",
                signIn,
                Modifier.fillMaxWidth(),
                enabled = !busy,
            )
            ErrorLine(snapshot.error, send)
        }
    }
}

/** Tabs below the screen on a phone, a sidebar beside it on anything wider. */
@Composable
private fun Shell(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    val destination = snapshot.destination
    val go: (Destination) -> Unit = { send(HouseholdEvent.Navigate(it)) }
    // The system's back gesture leaves a sub screen, then returns to Today.
    BackHandler(destination != Destination.TODAY) {
        go(
            when (destination) {
                Destination.COMPONENTS -> Destination.SETTINGS
                else -> Destination.TODAY
            },
        )
    }
    BoxWithConstraints(modifier) {
        if (maxWidth < Size.tabletFrom) {
            Column(Modifier.fillMaxSize()) {
                Screen(snapshot, send, phone = true, Modifier.weight(1f))
                TabBar(destination, go)
            }
        } else {
            Row(Modifier.fillMaxSize()) {
                Sidebar(snapshot, go)
                Screen(snapshot, send, phone = false, Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun TabBar(current: Destination, go: (Destination) -> Unit) {
    val palette = Kiesel.palette
    Row(
        Modifier
            .fillMaxWidth()
            .background(palette.surface)
            .padding(Space.s2)
            .selectableGroup(),
    ) {
        for (area in areas) {
            val selected = area.to == current
            Column(
                Modifier
                    .weight(1f)
                    .heightIn(min = Size.control)
                    .selectable(selected, role = Role.Tab) { go(area.to) },
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(Space.s1),
            ) {
                Box(
                    Modifier
                        .clip(RoundedCornerShape(Radius.pill))
                        .background(if (selected) palette.inverse else Color.Transparent)
                        .padding(horizontal = Space.s4, vertical = Space.s1),
                ) {
                    KIcon(area.icon, if (selected) palette.onInverse else palette.inkSoft)
                }
                KText(area.name, Type.meta, color = if (selected) palette.ink else palette.inkSoft)
            }
        }
    }
}

@Composable
private fun Sidebar(snapshot: HouseholdSnapshot, go: (Destination) -> Unit) {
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
        KText("Household", Type.item, Modifier.padding(start = Space.s3, bottom = Space.s4))
        for (area in areas) SidebarEntry(area, snapshot.destination, go)
        Spacer(Modifier.heightIn(min = Space.s5))
        SidebarEntry(Area(Destination.SETTINGS, IconPath.settings, "Settings"), snapshot.destination, go)
        Column(Modifier.padding(start = Space.s3, top = Space.s3)) {
            KText(snapshot.me?.name.orEmpty(), Type.label)
            MetaText(status(snapshot.connection))
        }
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
        KText(area.name, Type.label, color = color)
    }
}

@Composable
private fun Screen(
    snapshot: HouseholdSnapshot,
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
            Header(destination, phone) { send(HouseholdEvent.Navigate(it)) }
            ErrorLine(snapshot.error, send)
            when (destination) {
                Destination.TODAY -> Empty(
                    "Nothing for today yet",
                    "Things that are due will show up here. No feature adds any yet.",
                )
                Destination.KITCHEN -> Empty(
                    "The kitchen is empty",
                    "Recipes, meal plans and shopping are not built yet.",
                )
                Destination.MONEY -> Empty("No money matters yet", "Expenses, budgets and bills are not built yet.")
                Destination.HOME -> Empty("Nothing at home yet", "Tasks, the calendar and notes are not built yet.")
                Destination.SETTINGS -> Settings(snapshot.appearance, send)
                Destination.COMPONENTS -> Gallery()
            }
        }
    }
}

@Composable
private fun Header(destination: Destination, phone: Boolean, go: (Destination) -> Unit) {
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
        if (destination == Destination.COMPONENTS) {
            KIconButton(IconPath.back, "Back to settings") { go(Destination.SETTINGS) }
        }
        KText(
            title(destination),
            style,
            Modifier
                .weight(1f)
                .semantics { heading() },
        )
        if (phone) KIconButton(IconPath.settings, "Settings") { go(Destination.SETTINGS) }
    }
}

@Composable
private fun Empty(headline: String, detail: String) {
    KCard(flat = true) {
        KText(headline, Type.item)
        NoteText(detail)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ColumnScope.Settings(appearance: Appearance, send: (HouseholdEvent) -> Unit) {
    KCard {
        KText("Appearance", Type.label)
        KTrack(Modifier.selectableGroup()) {
            for ((choice, name) in listOf(
                Appearance.SYSTEM to "System",
                Appearance.LIGHT to "Light",
                Appearance.DARK to "Dark",
            )) {
                KChoice(
                    selected = appearance == choice,
                    onClick = { send(HouseholdEvent.SetAppearance(choice)) },
                ) { color -> KText(name, Type.label, Modifier.padding(horizontal = Space.s4), color) }
            }
        }
        MetaText("Saved on this device.")
    }
    var showLicences by rememberSaveable { mutableStateOf(false) }
    KCard {
        KText("More", Type.label)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            val go: (Destination) -> Unit = { send(HouseholdEvent.Navigate(it)) }
            KButton("Design components", { go(Destination.COMPONENTS) }, kind = ButtonKind.OUTLINE)
            KButton(
                if (showLicences) "Hide font licences" else "Font licences",
                { showLicences = !showLicences },
                kind = ButtonKind.OUTLINE,
            )
            KButton("Sign out", { send(HouseholdEvent.Logout) }, kind = ButtonKind.QUIET)
        }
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
        KButton("Dismiss", { send(HouseholdEvent.DismissError) }, kind = ButtonKind.QUIET, small = true)
    }
}

fun status(connection: Connection): String = when (connection) {
    is Connection.LoggedOut -> "Signed out"
    is Connection.SigningIn -> "Signing in…"
    is Connection.Connecting -> "Connecting…"
    is Connection.Online -> "Online"
    is Connection.Reconnecting -> "Reconnecting (attempt ${connection.attempt})…"
    is Connection.Offline -> "Offline"
    is Connection.UpdateRequired -> "Update required"
}

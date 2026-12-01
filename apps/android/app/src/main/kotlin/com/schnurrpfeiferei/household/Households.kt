package com.schnurrpfeiferei.household

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.selected
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.schnurrpfeiferei.household.design.IconPath
import com.schnurrpfeiferei.household.design.Radius
import com.schnurrpfeiferei.household.design.Size
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdView
import uniffi.householdcore.InvitesView
import uniffi.householdcore.JoinStep
import uniffi.householdcore.JoinView
import uniffi.householdcore.MascotMove
import uniffi.householdcore.SpaceChoice
import uniffi.householdcore.SpacesView

/** The mascot, who the invite is from and what to do about it. */
@Composable
fun Invitation(join: JoinView) {
    Box(
        Modifier
            .fillMaxWidth()
            .background(Kiesel.palette.sunken, RoundedCornerShape(Radius.large))
            .padding(Space.s3),
    ) {
        Mascot(MascotMove.HELLO)
    }
    KText(join.title, Type.title, Modifier.semantics { heading() })
    NoteText(join.note)
}

/** An opened household invite on a screen of its own. */
@Composable
fun JoinScreen(join: JoinView, error: String?, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    Box(modifier.verticalScroll(rememberScrollState()).padding(Size.gutter), contentAlignment = Alignment.Center) {
        KCard(Modifier.widthIn(max = 352.dp)) {
            Invitation(join)
            if (join.step == JoinStep.OFFER || join.step == JoinStep.JOINING) {
                val joining = join.step == JoinStep.JOINING
                KButton(
                    t(if (joining) "join-joining" else "join-accept"),
                    { send(HouseholdEvent.AcceptInvite) },
                    Modifier.fillMaxWidth(),
                    enabled = !joining,
                )
            }
            KButton(
                join.dismissLabel,
                { send(HouseholdEvent.DismissInvite) },
                Modifier.fillMaxWidth(),
                kind = ButtonKind.QUIET,
            )
            ErrorLine(error, send)
        }
    }
}

/** The latest news about a membership. */
@Composable
fun SpaceNotice(spaces: SpacesView, send: (HouseholdEvent) -> Unit) {
    val notice = spaces.notice ?: return
    Row(
        horizontalArrangement = Arrangement.spacedBy(Space.s3),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        KText(notice, Type.label, Modifier.weight(1f))
        KButton(t("action-dismiss"), { send(HouseholdEvent.DismissError) }, kind = ButtonKind.QUIET, small = true)
    }
}

/** A person as a coloured circle with their initials. */
@Composable
private fun Avatar(initials: String, ink: Color, wash: Color, overlap: Boolean) {
    Box(
        Modifier
            .padding(start = if (overlap) (-8).dp else 0.dp)
            .size(32.dp)
            .clip(CircleShape)
            .background(wash)
            .border(2.dp, Kiesel.palette.surface, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        KText(initials, Type.meta, color = ink)
    }
}

/** The people of a space as overlapping circles. Decoration: whatever holds
 * them is named after the space. */
@Composable
private fun Avatars(space: SpaceChoice, modifier: Modifier = Modifier) {
    val palette = Kiesel.palette
    val tones = listOf(
        palette.recipes to palette.recipesWash,
        palette.cooking to palette.cookingWash,
        palette.money to palette.moneyWash,
        palette.home to palette.homeWash,
    )
    Row(modifier.clearAndSetSemantics {}, verticalAlignment = Alignment.CenterVertically) {
        space.avatars.forEachIndexed { index, avatar ->
            val (ink, wash) = tones[avatar.tone.toInt() % tones.size]
            Avatar(avatar.initials, ink, wash, overlap = index > 0)
        }
        if (space.more > 0u) {
            Avatar("+${space.more}", palette.inkSoft, palette.sunken, overlap = space.avatars.isNotEmpty())
        }
    }
}

/** The current space as avatars; a tap opens the menu of every space. */
@Composable
fun SpaceSwitcher(spaces: SpacesView, send: (HouseholdEvent) -> Unit) {
    val palette = Kiesel.palette
    var open by remember { mutableStateOf(false) }
    val shape = RoundedCornerShape(percent = 50)
    val name = t("space-current", "name" to spaces.current)
    Box {
        Box(
            Modifier
                .heightIn(min = Size.control)
                .shadow(6.dp, shape, ambientColor = palette.shadow, spotColor = palette.shadow)
                .background(palette.surface, shape)
                .pressable(shape) { open = true }
                .semantics { contentDescription = name }
                .padding(horizontal = Space.s3),
            contentAlignment = Alignment.Center,
        ) {
            spaces.spaces.firstOrNull { it.selected }?.let { Avatars(it) }
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }, containerColor = palette.surface) {
            for (space in spaces.spaces) {
                DropdownMenuItem(
                    text = {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            KText(space.name, Type.body, Modifier.weight(1f, fill = false).padding(end = Space.s3))
                            Avatars(space)
                        }
                    },
                    onClick = {
                        open = false
                        send(HouseholdEvent.SelectSpace(space.id))
                    },
                    modifier = Modifier.semantics { selected = space.selected },
                )
            }
            HorizontalDivider(color = palette.line)
            DropdownMenuItem(
                text = {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s3)) {
                        KIcon(IconPath.plus, palette.inkSoft, size = 16.dp)
                        KText(t("space-new"), Type.body, color = palette.inkSoft)
                    }
                },
                onClick = {
                    open = false
                    send(HouseholdEvent.Navigate(uniffi.householdcore.Destination.HOUSEHOLD))
                },
            )
        }
    }
}

@Composable
fun HouseholdPage(spaces: SpacesView, send: (HouseholdEvent) -> Unit) {
    spaces.household?.let { household ->
        Members(household, send)
        Confirm(household, send)
        household.invites?.let { Invites(it, household.shareLink, send) }
    }
    // Emptied when the core says so.
    var name by rememberSaveable(spaces.formRevision.toLong()) { mutableStateOf("") }
    var link by rememberSaveable(spaces.formRevision.toLong()) { mutableStateOf("") }
    val create = { send(HouseholdEvent.CreateHousehold(name)) }
    KCard {
        KText(t("household-create-title"), Type.label)
        MetaText(t("household-create-note"))
        KField(
            t("household-name"),
            name,
            { name = it },
            error = spaces.nameError,
            errorIcon = IconPath.warn,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { create() }),
        )
        KButton(
            t(if (spaces.creating) "household-creating" else "household-create"),
            create,
            Modifier.fillMaxWidth(),
            enabled = !spaces.creating,
        )
    }
    val open = { send(HouseholdEvent.OpenInviteLink(link)) }
    KCard {
        KText(t("household-link-title"), Type.label)
        KField(
            t("household-link-label"),
            link,
            { link = it },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Go),
            keyboardActions = KeyboardActions(onGo = { open() }),
        )
        KButton(t("household-link-open"), open, Modifier.fillMaxWidth(), kind = ButtonKind.OUTLINE)
    }
}

@Composable
private fun Members(household: HouseholdView, send: (HouseholdEvent) -> Unit) {
    KCard {
        KText(household.name, Type.item, Modifier.semantics { heading() })
        MetaText(household.role)
        KText(t("household-members"), Type.label)
        val members = household.members
        if (members == null) MetaText(t("household-members-loading"))
        for (member in members.orEmpty()) {
            HorizontalDivider(color = Kiesel.palette.line)
            Row(
                horizontalArrangement = Arrangement.spacedBy(Space.s3),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    val you = if (member.you) " (" + t("household-member-you") + ")" else ""
                    KText(member.name + you, Type.label)
                    MetaText(member.role)
                }
                if (member.canRemove) {
                    val busy = household.removing == member.id
                    KButton(
                        t(if (busy) "household-removing" else "household-remove"),
                        { send(HouseholdEvent.RemoveMember(member.id)) },
                        Modifier.semantics { contentDescription = member.removeLabel },
                        kind = ButtonKind.QUIET,
                        small = true,
                        enabled = household.removing == null,
                    )
                }
            }
        }
        household.leaveNote?.let { MetaText(it) }
        if (household.canLeave) {
            val leaving = members.orEmpty().any { it.you && it.id == household.removing }
            KButton(
                t(if (leaving) "household-leaving" else "household-leave"),
                { send(HouseholdEvent.LeaveHousehold) },
                Modifier.fillMaxWidth(),
                kind = ButtonKind.QUIET,
                enabled = household.removing == null,
            )
        }
    }
}

/** The question before leaving or removing someone. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Confirm(household: HouseholdView, send: (HouseholdEvent) -> Unit) {
    val confirm = household.confirm ?: return
    KCard {
        KText(confirm.title, Type.item, Modifier.semantics { heading() })
        NoteText(confirm.note)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            KButton(confirm.action, { send(HouseholdEvent.ConfirmHousehold) })
            KButton(t("household-cancel"), { send(HouseholdEvent.DismissConfirm) }, kind = ButtonKind.QUIET)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Invites(invites: InvitesView, link: String?, send: (HouseholdEvent) -> Unit) {
    var chosen by rememberSaveable { mutableStateOf<Int?>(null) }
    val days = chosen ?: invites.validity.firstOrNull { it.isDefault }?.days?.toInt() ?: 1
    // Which link was copied, so that a new one is not said to be.
    var copied by remember { mutableStateOf<String?>(null) }
    val context = LocalContext.current
    KCard {
        KText(t("admin-invites"), Type.label)
        MetaText(t("household-invites-note"))
        KText(t("admin-invite-validity"), Type.label)
        KColumnTrack(Modifier.fillMaxWidth().selectableGroup()) {
            for (choice in invites.validity) {
                val value = choice.days.toInt()
                KChoice(days == value, { chosen = value }, Modifier.fillMaxWidth()) {
                    KText(choice.label, Type.label, Modifier.padding(horizontal = Space.s4), it)
                }
            }
        }
        KButton(
            t(if (invites.creating) "admin-invite-creating" else "admin-invite-create"),
            { send(HouseholdEvent.CreateHouseholdInvite(days.toUInt())) },
            Modifier.fillMaxWidth(),
            enabled = !invites.creating,
        )
        if (link != null) {
            KText(t("admin-invite-new"), Type.label)
            SelectionContainer { KText(link, Type.body) }
            MetaText(t("admin-invite-new-note"))
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(Space.s3),
                verticalArrangement = Arrangement.spacedBy(Space.s3),
            ) {
                KButton(
                    t("admin-invite-copy"),
                    {
                        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        clipboard.setPrimaryClip(ClipData.newPlainText(null, link))
                        copied = link
                    },
                    kind = ButtonKind.OUTLINE,
                    small = true,
                )
                KButton(
                    t("action-dismiss"),
                    { send(HouseholdEvent.DismissHouseholdInviteLink) },
                    kind = ButtonKind.QUIET,
                    small = true,
                )
            }
            if (copied == link) MetaText(t("admin-invite-copied"))
        }
        KText(t("admin-invites-open"), Type.label)
        val list = invites.list
        if (list == null) {
            MetaText(t("admin-invites-loading"))
        } else if (list.isEmpty()) {
            MetaText(t("admin-invites-none"))
        }
        for (invite in list.orEmpty()) {
            HorizontalDivider(color = Kiesel.palette.line)
            Column {
                MetaText(invite.created)
                MetaText(invite.expires)
            }
            val busy = invites.cancelling == invite.id
            KButton(
                t(if (busy) "admin-invite-cancelling" else "admin-invite-cancel"),
                { send(HouseholdEvent.CancelHouseholdInvite(invite.id)) },
                Modifier.semantics { contentDescription = invite.cancelLabel },
                kind = ButtonKind.QUIET,
                small = true,
                enabled = invites.cancelling == null,
            )
        }
    }
}

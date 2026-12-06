package com.schnurrpfeiferei.household

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.window.Dialog
import com.schnurrpfeiferei.household.design.IconPath
import com.schnurrpfeiferei.household.design.Space
import com.schnurrpfeiferei.household.design.Type
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdSnapshot
import uniffi.householdcore.InventoryRow

/** What the Home page for the inventory is doing besides listing. */
private sealed interface ItemForm {
    data object Closed : ItemForm
    data object Adding : ItemForm
    data class Editing(val id: String) : ItemForm
}

/**
 * The home inventory: search, add, edit and delete. The core decides what is
 * shown and works the same without a connection; this draws rows and forwards
 * input.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColumnScope.InventoryPage(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    val inventory = snapshot.inventory ?: return
    var form by remember { mutableStateOf<ItemForm>(ItemForm.Closed) }
    // The form was sent, and `saved` was this when it was.
    var awaiting by remember { mutableStateOf<UInt?>(null) }
    var query by remember { mutableStateOf(snapshot.itemQuery) }

    // Accepted: the dialog closes. Refused: it stays, and the core's message
    // says what is wrong.
    LaunchedEffect(inventory.saved) {
        if (awaiting != null && awaiting != inventory.saved) {
            awaiting = null
            form = ItemForm.Closed
        }
    }
    // The item being edited was deleted elsewhere.
    val editing = (form as? ItemForm.Editing)?.id
    LaunchedEffect(editing, inventory.rows) {
        if (editing != null && inventory.rows.none { it.id == editing }) form = ItemForm.Closed
    }

    KText(t("inventory-heading"), Type.label)
    KButton(t("inventory-add"), { form = ItemForm.Adding })
    KField(
        label = t("inventory-search"),
        value = query,
        onChange = {
            query = it
            send(HouseholdEvent.SetInventorySearch(it))
        },
    )
    if (inventory.rows.isEmpty()) {
        val none = inventory.total == 0u
        KCard(flat = true) {
            KText(t(if (none) "inventory-empty-title" else "inventory-no-match-title"), Type.item)
            NoteText(t(if (none) "inventory-empty-note" else "inventory-no-match-note"))
        }
    } else {
        KCard {
            for (row in inventory.rows) {
                ItemRow(row, onEdit = { form = ItemForm.Editing(row.id) }, onDelete = {
                    send(HouseholdEvent.DeleteItem(row.id))
                })
            }
        }
    }

    val open = form
    if (open != ItemForm.Closed) {
        val row = (open as? ItemForm.Editing)?.let { e -> inventory.rows.firstOrNull { it.id == e.id } }
        Dialog(onDismissRequest = {
            awaiting = null
            form = ItemForm.Closed
        }) {
            KCard {
                ItemFormBody(
                    row = row,
                    snapshot = snapshot,
                    send = send,
                    onSend = { awaiting = inventory.saved },
                    onCancel = {
                        awaiting = null
                        form = ItemForm.Closed
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ItemRow(row: InventoryRow, onEdit: () -> Unit, onDelete: () -> Unit) {
    Column(Modifier, verticalArrangement = Arrangement.spacedBy(Space.s1)) {
        KText(if (row.quantity > 1u) "${row.name} · ×${row.quantity}" else row.name, Type.item)
        row.place?.let { NoteText(it) }
        row.note?.let { NoteText(it) }
        if (row.waiting) MetaText(t("tasks-waiting"))
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s2)) {
            // The name of each control starts with its visible word and says
            // which item it is for.
            KButton(
                t("inventory-edit"),
                onEdit,
                Modifier.semantics { contentDescription = row.editLabel },
                kind = ButtonKind.QUIET,
                small = true,
            )
            KButton(
                t("inventory-delete"),
                onDelete,
                Modifier.semantics { contentDescription = row.deleteLabel },
                kind = ButtonKind.QUIET,
                small = true,
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ItemFormBody(
    row: InventoryRow?,
    snapshot: HouseholdSnapshot,
    send: (HouseholdEvent) -> Unit,
    onSend: () -> Unit,
    onCancel: () -> Unit,
) {
    var name by remember { mutableStateOf(row?.name ?: "") }
    var place by remember { mutableStateOf(row?.place ?: "") }
    // A new item is one, unless said otherwise.
    var quantity by remember { mutableStateOf(row?.quantity?.toString() ?: "1") }
    var note by remember { mutableStateOf(row?.note ?: "") }
    val editing = row != null
    val optional = { text: String -> text.takeIf { it.isNotBlank() } }
    KText(t(if (editing) "inventory-edit-heading" else "inventory-add-heading"), Type.item)
    KField(t("inventory-field-name"), name, { name = it })
    KField(t("inventory-field-place"), place, { place = it })
    KField(
        t("inventory-field-quantity"),
        quantity,
        { quantity = it },
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
    )
    KField(t("inventory-field-note"), note, { note = it })
    ErrorLine(snapshot.error, send)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s2)) {
        KButton(t(if (editing) "inventory-save" else "inventory-add"), {
            // Anything that is not a whole number goes as 0, which the core
            // refuses with its message, instead of a guess being saved.
            val count = quantity.trim().toUIntOrNull() ?: 0u
            onSend()
            send(
                if (row == null) {
                    HouseholdEvent.AddItem(name, optional(place), count, optional(note))
                } else {
                    HouseholdEvent.EditItem(row.id, name, optional(place), count, optional(note))
                },
            )
        })
        KButton(t("inventory-cancel"), onCancel, kind = ButtonKind.OUTLINE)
    }
}

/**
 * The Home area: the pages this app has, then the page that is open. Sections
 * without a page here are not offered.
 */
@Composable
fun ColumnScope.HomePage(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    when (snapshot.homeSection) {
        uniffi.householdcore.HomeSection.INVENTORY -> InventoryPage(snapshot, send)
        else -> {
            for (entry in snapshot.homeOverview) {
                if (entry.section != uniffi.householdcore.HomeSection.INVENTORY) continue
                KCard {
                    KButton(
                        t("home-section-inventory"),
                        { send(HouseholdEvent.OpenHomeSection(entry.section)) },
                        kind = ButtonKind.OUTLINE,
                    )
                    entry.count?.let { MetaText(it.toString()) }
                }
            }
        }
    }
}

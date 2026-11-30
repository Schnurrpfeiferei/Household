package com.schnurrpfeiferei.household

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdSnapshot
import uniffi.householdcore.Connection
import uniffi.householdcore.Delivery
import uniffi.householdcore.MessageRow

@Composable
fun HouseholdScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    val modifier = Modifier
        .fillMaxSize()
        .safeDrawingPadding()
        .imePadding()
        .padding(12.dp)
    when (snapshot.connection) {
        is Connection.LoggedOut, is Connection.SigningIn -> LoginScreen(snapshot, send, modifier)
        else -> Conversation(snapshot, send, modifier)
    }
}

@Composable
private fun LoginScreen(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    var username by rememberSaveable(snapshot.lastUsername) {
        mutableStateOf(snapshot.lastUsername)
    }
    val signIn = { send(HouseholdEvent.Login(username)) }
    Column(
        modifier,
        verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text("Household", style = MaterialTheme.typography.headlineMedium)
        OutlinedTextField(
            value = username,
            onValueChange = { username = it },
            label = { Text("User name") },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
            keyboardActions = KeyboardActions(onGo = { signIn() }),
        )
        Button(onClick = signIn, enabled = snapshot.connection !is Connection.SigningIn) {
            Text("Sign in")
        }
        ErrorLine(snapshot.error, send)
    }
}

@Composable
private fun Conversation(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(status(snapshot.connection), style = MaterialTheme.typography.labelMedium)
            TextButton(onClick = { send(HouseholdEvent.Logout) }) { Text("Sign out") }
        }
        LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            items(snapshot.channels, key = { it.id.toLong() }) { channel ->
                val unread = if (channel.unread > 0u) " (${channel.unread})" else ""
                FilterChip(
                    selected = channel.selected,
                    onClick = { send(HouseholdEvent.SelectChannel(channel.id)) },
                    label = { Text("# ${channel.name}$unread") },
                )
            }
        }
        Timeline(snapshot, send, Modifier.weight(1f).fillMaxWidth())
        if (snapshot.hasNewer) {
            TextButton(onClick = { send(HouseholdEvent.SetWindow(0u, 50u)) }) {
                Text("Jump to newest")
            }
        }
        ErrorLine(snapshot.error, send)
        Composer(snapshot, send)
    }
}

@Composable
private fun Timeline(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit, modifier: Modifier) {
    val list = rememberLazyListState()
    // Follow the conversation when a newer message appears, but not when an
    // older page is prepended.
    val newest = snapshot.messages.lastOrNull()?.key
    LaunchedEffect(snapshot.selectedChannel, newest) {
        val last = list.layoutInfo.totalItemsCount - 1
        if (last >= 0) list.animateScrollToItem(last)
    }
    LazyColumn(modifier, state = list) {
        if (snapshot.hasOlder) {
            item(key = "older") {
                TextButton(onClick = { send(HouseholdEvent.LoadOlder) }, enabled = !snapshot.loading) {
                    Text(if (snapshot.loading) "Loading…" else "Load older")
                }
            }
        }
        items(snapshot.messages, key = { it.key }) { Message(it, send) }
    }
}

@Composable
private fun Message(row: MessageRow, send: (HouseholdEvent) -> Unit) {
    Column(Modifier.padding(vertical = 4.dp)) {
        Text(
            row.author,
            style = MaterialTheme.typography.labelLarge,
            color = if (row.mine) {
                MaterialTheme.colorScheme.primary
            } else {
                MaterialTheme.colorScheme.onSurface
            },
        )
        Text(row.text)
        when (row.status) {
            Delivery.SENT -> {}
            Delivery.SENDING -> Text("Sending…", style = MaterialTheme.typography.labelSmall)
            Delivery.FAILED -> Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Not sent", color = MaterialTheme.colorScheme.error)
                TextButton(onClick = { send(HouseholdEvent.RetryMessage(row.key)) }) { Text("Retry") }
                TextButton(onClick = { send(HouseholdEvent.DiscardMessage(row.key)) }) {
                    Text("Discard")
                }
            }
        }
    }
}

@Composable
private fun Composer(snapshot: HouseholdSnapshot, send: (HouseholdEvent) -> Unit) {
    // Replaced only when the core replaces the draft, so echoes of typing
    // never move the cursor.
    var text by remember(snapshot.draftRevision) { mutableStateOf(snapshot.draft) }
    val submit = {
        snapshot.selectedChannel?.let { send(HouseholdEvent.SendMessage(it, text)) }
        Unit
    }
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        OutlinedTextField(
            value = text,
            onValueChange = {
                text = it
                send(HouseholdEvent.SetDraft(it))
            },
            modifier = Modifier.weight(1f),
            placeholder = { Text("Message") },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
            keyboardActions = KeyboardActions(onSend = { submit() }),
        )
        Button(onClick = submit) { Text("Send") }
    }
}

@Composable
private fun ErrorLine(error: String?, send: (HouseholdEvent) -> Unit) {
    if (error == null) return
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(error, Modifier.weight(1f), color = MaterialTheme.colorScheme.error)
        TextButton(onClick = { send(HouseholdEvent.DismissError) }) { Text("Dismiss") }
    }
}

private fun status(connection: Connection): String = when (connection) {
    is Connection.LoggedOut -> "Signed out"
    is Connection.SigningIn -> "Signing in…"
    is Connection.Connecting -> "Connecting…"
    is Connection.Online -> "Online"
    is Connection.Reconnecting -> "Reconnecting (attempt ${connection.attempt})…"
    is Connection.Offline -> "Offline"
    is Connection.UpdateRequired -> "Update required"
}

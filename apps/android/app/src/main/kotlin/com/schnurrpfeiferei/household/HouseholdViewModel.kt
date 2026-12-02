package com.schnurrpfeiferei.household

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.ProcessLifecycleOwner
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.householdcore.HouseholdEvent
import uniffi.householdcore.HouseholdObserver
import uniffi.householdcore.HouseholdSnapshot
import uniffi.householdcore.MobileApp

/**
 * Owns the Rust core and exposes its snapshots as a [StateFlow]. Survives
 * configuration changes, so rotating the screen keeps the connection.
 */
class HouseholdViewModel(application: Application) : AndroidViewModel(application) {
    private val core = MobileApp(
        BuildConfig.HOUSEHOLD_SERVER,
        application.filesDir.absolutePath,
        KeystoreSecureStore(application),
    )

    private val state: MutableStateFlow<HouseholdSnapshot> = MutableStateFlow(core.snapshot())

    /** Collected on the main thread by Compose. */
    val snapshot: StateFlow<HouseholdSnapshot> = state.asStateFlow()

    // The app stops asking the server in the background, so check on return.
    private val lifecycle = object : DefaultLifecycleObserver {
        override fun onStart(owner: LifecycleOwner) {
            // The distance from UTC may have changed while away.
            send(deviceRegion())
            send(HouseholdEvent.Foreground)
        }

        override fun onStop(owner: LifecycleOwner) = send(HouseholdEvent.Background)
    }

    init {
        // Before the first snapshot, so that it is already in the right language.
        send(HouseholdEvent.DeviceLanguages(deviceLanguages()))
        send(deviceRegion())
        core.subscribe(object : HouseholdObserver {
            // Called on a core thread. StateFlow is safe to set from any.
            override fun changed(snapshot: HouseholdSnapshot) {
                state.value = snapshot
            }
        })
        send(HouseholdEvent.Start)
        ProcessLifecycleOwner.get().lifecycle.addObserver(lifecycle)
    }

    fun send(event: HouseholdEvent) = core.dispatch(event)

    /** The profile picture file, if the core holds one. */
    fun picture(): ByteArray? = core.picture()

    override fun onCleared() {
        ProcessLifecycleOwner.get().lifecycle.removeObserver(lifecycle)
        core.close()
    }
}

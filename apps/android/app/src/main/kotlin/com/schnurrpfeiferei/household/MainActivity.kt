package com.schnurrpfeiferei.household

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.viewModels
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.lifecycle.compose.collectAsStateWithLifecycle

import uniffi.householdcore.HouseholdEvent

class MainActivity : ComponentActivity() {
    private val model: HouseholdViewModel by viewModels()

    // A link that arrives while the app is open.
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        openLink(intent)
    }

    private fun openLink(intent: Intent) {
        intent.dataString?.let { model.send(HouseholdEvent.OpenInviteLink(it)) }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Not again after a rotation: the invite may have been answered.
        if (savedInstanceState == null) openLink(intent)
        enableEdgeToEdge()
        // Only debug builds declare the permission: their server is local.
        if (BuildConfig.DEBUG && Build.VERSION.SDK_INT >= Build.VERSION_CODES.CINNAMON_BUN &&
            checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.ACCESS_LOCAL_NETWORK), 0)
        }
        setContent {
            val snapshot by model.snapshot.collectAsStateWithLifecycle()
            // A change of the device's languages recreates the activity.
            val locales = LocalConfiguration.current.locales
            LaunchedEffect(locales) {
                model.send(HouseholdEvent.DeviceLanguages(deviceLanguages(locales)))
                model.send(deviceRegion())
            }
            val dark = isDark(snapshot.appearance)
            // The system bars' icons must contrast with the chosen colours.
            LaunchedEffect(dark) {
                val style = if (dark) {
                    SystemBarStyle.dark(Color.TRANSPARENT)
                } else {
                    SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
                }
                enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
            }
            KieselTheme(dark) {
                ProvideTexts(snapshot.language, snapshot.formatLocale) {
                    HouseholdScreen(snapshot, model::picture, model::send)
                }
            }
        }
    }
}

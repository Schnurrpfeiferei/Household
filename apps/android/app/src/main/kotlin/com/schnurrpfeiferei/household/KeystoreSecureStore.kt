package com.schnurrpfeiferei.household

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import uniffi.householdcore.SecureStore
import uniffi.householdcore.SecureStoreException

private const val KEY_ALIAS = "household-session"
private const val KEYSTORE = "AndroidKeyStore"
private const val TRANSFORMATION = "AES/GCM/NoPadding"
private const val IV_BYTES = 12
private const val TAG_BITS = 128

/** Values encrypted with an Android Keystore key, kept in private preferences. */
class KeystoreSecureStore(context: Context) : SecureStore {
    private val preferences = context.getSharedPreferences("secrets", Context.MODE_PRIVATE)

    override fun get(key: String): String? = guard {
        val stored = preferences.getString(key, null) ?: return@guard null
        val bytes = Base64.decode(stored, Base64.NO_WRAP)
        val cipher = Cipher.getInstance(TRANSFORMATION)
        val iv = GCMParameterSpec(TAG_BITS, bytes, 0, IV_BYTES)
        cipher.init(Cipher.DECRYPT_MODE, secretKey(), iv)
        String(cipher.doFinal(bytes, IV_BYTES, bytes.size - IV_BYTES), Charsets.UTF_8)
    }

    override fun set(key: String, value: String): Unit = guard {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, secretKey())
        val bytes = cipher.iv + cipher.doFinal(value.toByteArray(Charsets.UTF_8))
        preferences.edit().putString(key, Base64.encodeToString(bytes, Base64.NO_WRAP)).apply()
    }

    override fun remove(key: String): Unit = guard {
        preferences.edit().remove(key).apply()
    }

    private fun secretKey(): SecretKey {
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (store.getKey(KEY_ALIAS, null) as? SecretKey)?.let { return it }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
        val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        generator.init(
            KeyGenParameterSpec.Builder(KEY_ALIAS, purposes)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .build(),
        )
        return generator.generateKey()
    }

    /** Reports failures in the form the Rust side expects. */
    private fun <T> guard(block: () -> T): T = try {
        block()
    } catch (error: Exception) {
        throw SecureStoreException.Failed(error.toString())
    }
}

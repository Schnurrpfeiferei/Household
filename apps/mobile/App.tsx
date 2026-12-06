import './src/i18n';

import { StatusBar } from 'expo-status-bar';
import * as SecureStore from 'expo-secure-store';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  ActivityIndicator,
  Pressable,
  SafeAreaView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';

import { api, ApiError, type ErrorCode, type User } from './src/api/client';

const TOKEN_KEY = 'session-token';

/** The text key for each error the sign-in form can get from the server. */
const errorKeys: Partial<Record<ErrorCode, string>> = {
  invalid_credentials: 'error-sign-in-refused',
  registration_closed: 'error-registration-closed',
  email_taken: 'error-email-taken',
  invalid_email: 'error-invalid-email',
  weak_password: 'error-weak-password',
  version_mismatch: 'error-update-required',
  unauthorized: 'error-session-expired',
};

type Signed = { token: string; user: User; isAdmin: boolean };

export default function App() {
  const { t } = useTranslation();
  const [signed, setSigned] = useState<Signed | null>(null);
  const [loading, setLoading] = useState(true);

  // Resume the saved session, if the server still accepts its token.
  useEffect(() => {
    (async () => {
      try {
        const token = await SecureStore.getItemAsync(TOKEN_KEY);
        if (token) {
          const session = await api.session(token);
          setSigned({ token, user: session.user, isAdmin: session.is_admin });
        }
      } catch (error) {
        // An expired token is dropped; an unreachable server keeps it for later.
        if (error instanceof ApiError && error.status === 401) {
          await SecureStore.deleteItemAsync(TOKEN_KEY);
        }
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  const signOut = useCallback(async () => {
    if (signed) await api.logout(signed.token).catch(() => undefined);
    await SecureStore.deleteItemAsync(TOKEN_KEY);
    setSigned(null);
  }, [signed]);

  return (
    <SafeAreaView style={styles.screen}>
      <StatusBar style="auto" />
      {loading ? (
        <ActivityIndicator accessibilityLabel={t('status-connecting')} />
      ) : signed ? (
        <View style={styles.form}>
          <Text accessibilityRole="header" style={styles.title}>
            {t('app-name')}
          </Text>
          <Text>{signed.user.name}</Text>
          <Button label={t('settings-sign-out')} onPress={signOut} />
        </View>
      ) : (
        <SignIn
          onSigned={async (token, user, isAdmin) => {
            await SecureStore.setItemAsync(TOKEN_KEY, token);
            setSigned({ token, user, isAdmin });
          }}
        />
      )}
    </SafeAreaView>
  );
}

function SignIn({
  onSigned,
}: {
  onSigned: (token: string, user: User, isAdmin: boolean) => Promise<void>;
}) {
  const { t } = useTranslation();
  const [creating, setCreating] = useState(false);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = async () => {
    setBusy(true);
    setError(null);
    try {
      const done = creating
        ? await api.register(email.trim(), password)
        : await api.login(email.trim(), password);
      await onSigned(done.token, done.user, done.is_admin);
    } catch (e) {
      const key = e instanceof ApiError ? errorKeys[e.code] : undefined;
      setError(
        key
          ? t(key)
          : t('error-sign-in-failed', { reason: e instanceof Error ? e.message : '' }),
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <View style={styles.form}>
      <Text accessibilityRole="header" style={styles.title}>
        {t('app-name')}
      </Text>
      <TextInput
        style={styles.input}
        accessibilityLabel={t('login-email')}
        placeholder={t('login-email')}
        autoCapitalize="none"
        autoComplete="email"
        keyboardType="email-address"
        value={email}
        onChangeText={setEmail}
      />
      <TextInput
        style={styles.input}
        accessibilityLabel={t('login-password')}
        placeholder={t('login-password')}
        autoCapitalize="none"
        autoComplete={creating ? 'new-password' : 'current-password'}
        secureTextEntry
        value={password}
        onChangeText={setPassword}
      />
      {creating ? <Text style={styles.hint}>{t('login-password-hint')}</Text> : null}
      {error ? (
        <Text accessibilityRole="alert" style={styles.error}>
          {error}
        </Text>
      ) : null}
      <Button
        label={
          busy
            ? creating
              ? t('login-creating')
              : t('login-signing-in')
            : creating
              ? t('login-register')
              : t('login-sign-in')
        }
        disabled={busy || !email || !password}
        onPress={submit}
      />
      <Pressable accessibilityRole="button" onPress={() => setCreating(!creating)}>
        <Text style={styles.link}>
          {creating ? t('login-to-sign-in') : t('login-to-register')}
        </Text>
      </Pressable>
    </View>
  );
}

function Button({
  label,
  onPress,
  disabled,
}: {
  label: string;
  onPress: () => void;
  disabled?: boolean;
}) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ disabled: !!disabled }}
      disabled={disabled}
      onPress={onPress}
      style={[styles.button, disabled && styles.buttonDisabled]}
    >
      <Text style={styles.buttonText}>{label}</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, justifyContent: 'center', backgroundColor: '#ffffff' },
  form: { padding: 24, gap: 12 },
  title: { fontSize: 28, fontWeight: '600' },
  input: { borderWidth: 1, borderColor: '#767676', borderRadius: 8, padding: 12, fontSize: 16 },
  hint: { color: '#595959' },
  error: { color: '#b00020' },
  link: { color: '#0b57d0', paddingVertical: 8 },
  button: { backgroundColor: '#0b57d0', borderRadius: 8, padding: 14, alignItems: 'center' },
  buttonDisabled: { opacity: 0.5 },
  buttonText: { color: '#ffffff', fontSize: 16, fontWeight: '600' },
});

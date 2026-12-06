import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ScrollView, View } from 'react-native';

import { api, request, type LoginResponse } from './api/client';
import { describe } from './api/errors';
import { Button, ErrorText, Field, Heading, Pressable, Text, colors, space, styles } from './ui/kit';

/** Signing in, and creating an account (open to anyone, or through an invite link). */
export function SignIn({
  invite,
  onSigned,
}: {
  /** The token of an invite link that was opened, if any. */
  invite: string | null;
  onSigned: (done: LoginResponse) => Promise<void>;
}) {
  const { t } = useTranslation();
  const [creating, setCreating] = useState(invite !== null);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [link, setLink] = useState<'checking' | 'open' | 'refused'>(invite ? 'checking' : 'open');

  // A link that does not work is said so before anyone fills in a form.
  useEffect(() => {
    if (!invite) return;
    request('POST', '/api/invite', { token: invite }).then(
      () => setLink('open'),
      (e) => {
        setLink('refused');
        setError(describe(e, t, 'error-check-invite'));
      },
    );
  }, [invite, t]);

  const submit = async () => {
    setBusy(true);
    setError(null);
    try {
      const done = creating
        ? await api.register(email.trim(), password, invite ?? undefined)
        : await api.login(email.trim(), password);
      await onSigned(done);
    } catch (e) {
      setError(describe(e, t, 'error-sign-in-failed'));
    } finally {
      setBusy(false);
    }
  };

  return (
    <ScrollView contentContainerStyle={{ flexGrow: 1, justifyContent: 'center', padding: space.s4 }} keyboardShouldPersistTaps="handled">
    <View style={[styles.sheet, { width: '100%', maxWidth: 352, alignSelf: 'center', gap: space.s3 }]}>
      <Heading>{t('app-name')}</Heading>
      {invite ? (
        <>
          <Heading small>{t('invite-title')}</Heading>
          <Text>{link === 'checking' ? t('invite-checking') : link === 'open' ? t('invite-welcome') : t('invite-ask-again')}</Text>
        </>
      ) : null}
      {link === 'refused' ? (
        error ? <ErrorText>{error}</ErrorText> : null
      ) : (
        <>
          <Field label={t('login-email')} autoCapitalize="none" autoComplete="email" keyboardType="email-address" value={email} onChangeText={setEmail} />
          <Field
            label={t('login-password')}
            hint={creating ? t('login-password-hint') : undefined}
            autoCapitalize="none"
            autoComplete={creating ? 'new-password' : 'current-password'}
            secureTextEntry
            value={password}
            onChangeText={setPassword}
          />
          {creating && !invite ? <Text style={styles.meta}>{t('login-first-account')}</Text> : null}
          {error ? <ErrorText>{error}</ErrorText> : null}
          <View style={styles.row}>
            <Button
              primary
              disabled={busy || !email || !password}
              label={busy ? t(creating ? 'login-creating' : 'login-signing-in') : t(creating ? 'login-register' : 'login-sign-in')}
              onPress={() => void submit()}
            />
          </View>
          {invite ? null : (
            <Pressable accessibilityRole="button" onPress={() => setCreating(!creating)}>
              <Text style={[styles.label, { paddingVertical: space.s2, textDecorationLine: 'underline' }]}>
                {t(creating ? 'login-to-sign-in' : 'login-to-register')}
              </Text>
            </Pressable>
          )}
        </>
      )}
    </View>
    </ScrollView>
  );
}

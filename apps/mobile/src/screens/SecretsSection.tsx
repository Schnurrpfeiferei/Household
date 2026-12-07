import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api, type SecretsResponse, type SecretStatus } from '../api/client';
import { describe } from '../api/errors';
import { Button, Card, ErrorText, Field, Text, space, styles } from '../ui/kit';

/**
 * The secrets the admin may replace, such as an AI provider's key. They are
 * write-only: the server says whether one is set and never what it is, so the
 * field starts empty and what is typed is sent once and forgotten. A secret
 * added to the server's list needs only its `secret-name-<name>` texts.
 */
export function SecretsSection({ skip = [] }: { skip?: string[] }) {
  const { t } = useTranslation();
  const [state, setState] = useState<SecretsResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setState(await api.secrets());
      setError(null);
    } catch (e) {
      setError(describe(e, t, 'error-load-secrets'));
    }
  }, [t]);
  useEffect(() => void load(), [load]);

  const change = async (name: string, send: () => Promise<{ status: SecretStatus }>) => {
    try {
      const result = await send();
      setState(
        (current) =>
          current && {
            ...current,
            secrets: current.secrets.map((s) => (s.name === name ? { ...s, status: result.status } : s)),
          },
      );
      setError(null);
      return true;
    } catch (e) {
      setError(describe(e, t, 'error-save-secret'));
      return false;
    }
  };

  const visible = state?.secrets.filter((secret) => !skip.some((prefix) => secret.name.startsWith(prefix))) ?? [];
  // A secret that another section shows (the AI keys) is not listed twice, and
  // with none left there is nothing to show.
  if (state !== null && visible.length === 0) return null;

  return (
    <Card>
      <Text style={styles.label}>{t('admin-secrets')}</Text>
      <Text style={styles.muted}>{t('admin-secrets-note')}</Text>
      {error ? <ErrorText>{error}</ErrorText> : null}
      {state === null ? (
        <Text>{t('admin-secrets-loading')}</Text>
      ) : (
        <>
          {state.key_configured ? null : <ErrorText>{t('admin-secrets-no-key')}</ErrorText>}
          {visible.map((secret) => (
            <SecretField
              key={secret.name}
              name={secret.name}
              status={secret.status}
              canSave={state.key_configured}
              onSave={(value) => change(secret.name, () => api.replaceSecret(secret.name, value))}
              onClear={() => change(secret.name, () => api.clearSecret(secret.name))}
            />
          ))}
        </>
      )}
    </Card>
  );
}

export function SecretField({
  name,
  status,
  canSave,
  onSave,
  onClear,
}: {
  name: string;
  status: SecretStatus;
  canSave: boolean;
  onSave: (value: string) => Promise<boolean>;
  onClear: () => Promise<boolean>;
}) {
  const { t } = useTranslation();
  const [value, setValue] = useState('');
  const label = t(`secret-name-${name}`);

  return (
    <View style={{ gap: space.s2 }}>
      <Field
        label={label}
        hint={t(`admin-secret-status-${status}`)}
        value={value}
        onChangeText={setValue}
        secureTextEntry
        autoCapitalize="none"
        autoCorrect={false}
        autoComplete="off"
        placeholder={t('admin-secret-placeholder')}
        editable={canSave}
      />
      <View style={styles.row}>
        <Button
          primary
          label={t(status === 'set' ? 'admin-secret-replace' : 'admin-secret-save')}
          a11y={t(status === 'set' ? 'admin-secret-replace-label' : 'admin-secret-save-label', { name: label })}
          disabled={!canSave || value.length === 0}
          onPress={async () => {
            if (await onSave(value)) setValue('');
          }}
        />
        {status === 'not_set' ? null : (
          <Button
            label={t('admin-secret-clear')}
            a11y={t('admin-secret-clear-label', { name: label })}
            onPress={async () => {
              if (await onClear()) setValue('');
            }}
          />
        )}
      </View>
    </View>
  );
}

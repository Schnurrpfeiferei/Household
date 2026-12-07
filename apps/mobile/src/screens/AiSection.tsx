import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api, type AiJob, type AiJobState, type AiSettingsResponse, type SecretStatus } from '../api/client';
import { describe } from '../api/errors';
import { choose, complete, JOBS, needsKey, sameSettings, toDraft, toSettings, type AiDraft } from '../features/aiSettings';
import { Button, Card, Choice, ErrorText, Field, Text, colors, space, styles } from '../ui/kit';
import { SecretField } from './SecretsSection';

/**
 * The AI the server uses for imports, for the admin only. Every job has its
 * own provider, address, model and key. A provider only fills in defaults; no
 * value is fixed. The key is write-only, like any secret setting.
 */
export function AiSection() {
  const { t } = useTranslation();
  const [state, setState] = useState<AiSettingsResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setState(await api.aiSettings());
      setError(null);
    } catch (e) {
      setError(describe(e, t, 'error-load-ai'));
    }
  }, [t]);
  useEffect(() => void load(), [load]);

  const replace = (job: AiJobState) =>
    setState((current) => current && { ...current, jobs: current.jobs.map((j) => (j.job === job.job ? job : j)) });

  return (
    <Card>
      <Text style={styles.label}>{t('admin-ai')}</Text>
      <Text style={styles.muted}>{t('admin-ai-note')}</Text>
      {error ? <ErrorText>{error}</ErrorText> : null}
      {state === null ? (
        <Text>{t('admin-ai-loading')}</Text>
      ) : (
        <>
          {state.key_configured ? null : <ErrorText>{t('admin-secrets-no-key')}</ErrorText>}
          {JOBS.map((job) => {
            const current = state.jobs.find((j) => j.job === job);
            return current ? (
              <JobForm key={job} state={state} current={current} onSaved={replace} onKeyChanged={load} />
            ) : null;
          })}
        </>
      )}
    </Card>
  );
}

function JobForm({
  state,
  current,
  onSaved,
  onKeyChanged,
}: {
  state: AiSettingsResponse;
  current: AiJobState;
  onSaved: (job: AiJobState) => void;
  onKeyChanged: () => Promise<void>;
}) {
  const { t } = useTranslation();
  const job: AiJob = current.job;
  const saved = toDraft(current.settings);
  const [draft, setDraft] = useState<AiDraft>(saved);
  const [error, setError] = useState<string | null>(null);
  const preset = state.presets.find((p) => p.provider === draft.provider);
  const keyName = `ai_key_${job}`;
  const keyStatus: SecretStatus = current.key;

  const save = async () => {
    try {
      onSaved(await api.updateAi(job, toSettings(draft)));
      setError(null);
    } catch (e) {
      setError(describe(e, t, 'error-save-ai'));
    }
  };
  const changeKey = async (send: () => Promise<unknown>) => {
    try {
      await send();
      setError(null);
      await onKeyChanged();
      return true;
    } catch (e) {
      setError(describe(e, t, 'error-save-secret'));
      return false;
    }
  };

  return (
    <View style={{ gap: space.s3, borderTopWidth: 1, borderTopColor: colors.line, paddingTop: space.s2 }}>
      <Text accessibilityRole="header" style={styles.subheading}>
        {t(`admin-ai-job-${job}`)}
      </Text>
      <Text style={styles.muted}>{t(`admin-ai-job-${job}-note`)}</Text>
      {error ? <ErrorText>{error}</ErrorText> : null}
      <Choice
        label={t('admin-ai-provider')}
        value={draft.provider}
        options={[
          { value: 'none' as const, label: t('ai-provider-none') },
          ...state.presets.map((p) => ({ value: p.provider, label: t(`ai-provider-${p.provider}`) })),
        ]}
        onChange={(provider) => setDraft(choose(draft, provider, state.presets))}
      />
      {draft.provider === 'none' ? null : (
        <>
          <Field
            label={t('admin-ai-base-url')}
            hint={t('admin-ai-base-url-hint')}
            value={draft.baseUrl}
            onChangeText={(baseUrl) => setDraft({ ...draft, baseUrl })}
            placeholder={preset?.base_url ?? 'http://localhost:4000/v1'}
            autoCapitalize="none"
            autoCorrect={false}
            keyboardType="url"
          />
          <Field
            label={t('admin-ai-model')}
            hint={t('admin-ai-model-hint')}
            value={draft.model}
            onChangeText={(model) => setDraft({ ...draft, model })}
            placeholder={preset?.model ?? ''}
            autoCapitalize="none"
            autoCorrect={false}
          />
          <SecretField
            name={keyName}
            status={keyStatus}
            canSave={state.key_configured}
            onSave={(value) => changeKey(() => api.replaceSecret(keyName, value))}
            onClear={() => changeKey(() => api.clearSecret(keyName))}
          />
          {needsKey(draft.provider, state.presets) && keyStatus !== 'set' ? (
            <Text style={styles.muted}>{t('admin-ai-needs-key')}</Text>
          ) : null}
        </>
      )}
      <View style={styles.row}>
        <Button
          primary
          label={t('admin-ai-save')}
          a11y={t('admin-ai-save-label', { job: t(`admin-ai-job-${job}`) })}
          disabled={sameSettings(draft, saved) || !complete(draft, state.presets)}
          onPress={() => void save()}
        />
      </View>
      <Text style={styles.muted}>{t(current.ready ? 'admin-ai-ready' : 'admin-ai-not-ready')}</Text>
    </View>
  );
}

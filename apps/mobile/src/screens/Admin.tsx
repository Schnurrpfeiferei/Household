import * as Clipboard from 'expo-clipboard';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api, baseUrl, type Invite, type ServerSettings } from '../api/client';
import { describe } from '../api/errors';
import { accountLink } from '../links';
import { AiSection } from './AiSection';
import { SecretsSection } from './SecretsSection';
import { Button, Card, Choice, ErrorText, Text, colors, space, styles } from '../ui/kit';

const DAYS = [1, 7, 30];

/** The server's own settings, for its admin: who may register, and invite links. */
export function AdminPage() {
  const { t, i18n } = useTranslation();
  const [settings, setSettings] = useState<ServerSettings | null>(null);
  const [invites, setInvites] = useState<Invite[] | null>(null);
  const [days, setDays] = useState(7);
  const [fresh, setFresh] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setSettings(await api.settings());
      setInvites((await api.invites()).invites);
    } catch (e) {
      setError(describe(e, t, 'error-load-settings'));
    }
  }, [t]);
  useEffect(() => void load(), [load]);

  const date = (ms: number) => new Intl.DateTimeFormat(i18n.language, { dateStyle: 'medium' }).format(ms);

  return (
    <View style={{ gap: space.s4 }}>
      {error ? <ErrorText>{error}</ErrorText> : null}

      <Card>
      <Text style={styles.label}>{t('admin-registration')}</Text>
      <Text style={styles.muted}>{t('admin-registration-note')}</Text>
      {settings ? (
        <>
          <Choice
            value={settings.registration}
            options={[
              { value: 'open', label: t('admin-registration-open') },
              { value: 'invite', label: t('admin-registration-invite') },
            ]}
            onChange={async (registration) => {
              try {
                setSettings(await api.updateSettings({ registration }));
                setError(null);
              } catch (e) {
                setError(describe(e, t, 'error-save-settings'));
              }
            }}
          />
          <Text style={styles.muted}>
            {t(settings.registration === 'open' ? 'admin-registration-open-note' : 'admin-registration-invite-note')}
          </Text>
        </>
      ) : (
        <Text>{t('admin-registration-loading')}</Text>
      )}
      </Card>

      <AiSection />

      <SecretsSection skip={['ai_key_']} />

      <Card>
      <Text style={styles.label}>{t('admin-invites')}</Text>
      <Text style={styles.muted}>{t('admin-invites-note')}</Text>
      <Choice
        label={t('admin-invite-validity')}
        value={days}
        options={DAYS.map((d) => ({ value: d, label: t('admin-invite-days', { count: d }) }))}
        onChange={setDays}
      />
      <View style={styles.row}>
        <Button
          primary
          label={t('admin-invite-create')}
          onPress={async () => {
            try {
              const created = await api.createInvite(days);
              setFresh(accountLink(baseUrl, created.token));
              setError(null);
              await load();
            } catch (e) {
              setError(describe(e, t, 'error-create-invite'));
            }
          }}
        />
      </View>
      {fresh ? (
        <View style={{ gap: 4 }}>
          <Text style={styles.label}>{t('admin-invite-new')}</Text>
          <Text style={styles.muted}>{t('admin-invite-new-note')}</Text>
          <Text selectable>{fresh}</Text>
          <View style={styles.row}>
            <Button
              label={t('admin-invite-copy')}
              onPress={() => void Clipboard.setStringAsync(fresh).then(() => setError(null))}
            />
          </View>
        </View>
      ) : null}

      </Card>
      <Card>
      <Text style={styles.label}>{t('admin-invites-open')}</Text>
      {invites === null ? (
        <Text>{t('admin-invites-loading')}</Text>
      ) : invites.length === 0 ? (
        <Text style={styles.muted}>{t('admin-invites-none')}</Text>
      ) : (
        invites.map((invite) => (
          <View key={invite.id} style={{ gap: space.s2, borderTopWidth: 1, borderTopColor: colors.line, paddingTop: space.s3 }}>
            <Text>{t('admin-invite-created', { date: date(invite.created_at_ms) })}</Text>
            <Text>{t('admin-invite-expires', { date: date(invite.expires_at_ms) })}</Text>
            <View style={styles.row}>
              <Button
                label={t('admin-invite-cancel')}
                a11y={t('admin-invite-cancel-label', { date: date(invite.created_at_ms) })}
                onPress={async () => {
                  try {
                    await api.cancelInvite(invite.id);
                    await load();
                  } catch (e) {
                    setError(describe(e, t, 'error-cancel-invite'));
                  }
                }}
              />
            </View>
          </View>
        ))
      )}
      </Card>
    </View>
  );
}

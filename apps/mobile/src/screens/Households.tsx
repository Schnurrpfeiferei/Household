import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Alert, View } from 'react-native';
import * as Clipboard from 'expo-clipboard';

import { api, baseUrl, type HouseholdDetails } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { householdLink, householdToken } from '../links';
import { MAX_HOUSEHOLD_NAME_CHARS } from '../region';
import { Button, ErrorText, Field, Heading, Text, styles } from '../ui/kit';

export function HouseholdsPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const [name, setName] = useState('');
  const [link, setLink] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [open, setOpen] = useState<number | null>(null);
  const [offer, setOffer] = useState<string | null>(null);

  const create = async () => {
    const trimmed = name.trim();
    if (!trimmed || [...trimmed].length > MAX_HOUSEHOLD_NAME_CHARS || /[\u0000-\u001f]/.test(trimmed)) {
      return setError(t('household-name-error', { max: MAX_HOUSEHOLD_NAME_CHARS }));
    }
    try {
      await api.createHousehold(trimmed);
      setName('');
      setError(null);
      await hub.refresh();
    } catch (e) {
      setError(describe(e, t, 'error-create-household'));
    }
  };

  if (offer) {
    return <JoinOffer token={offer} onDone={() => setOffer(null)} />;
  }

  return (
    <View style={{ gap: 12 }}>
      <Heading>{t('screen-household')}</Heading>
      {hub.households.map((h) => (
        <View key={h.id} style={styles.card}>
          <Button
            label={`${h.name} · ${t(h.role === 'owner' ? 'household-role-owner' : 'household-role-member')}`}
            onPress={() => setOpen(open === h.id ? null : h.id)}
          />
          {open === h.id ? <HouseholdDetail id={h.id} onLeft={() => setOpen(null)} /> : null}
        </View>
      ))}

      <Heading small>{t('household-create-title')}</Heading>
      <Text style={styles.muted}>{t('household-create-note')}</Text>
      <Field label={t('household-name')} value={name} onChangeText={setName} />
      {error ? <ErrorText>{error}</ErrorText> : null}
      <View style={styles.row}>
        <Button primary label={t('household-create')} onPress={() => void create()} />
      </View>

      <Heading small>{t('household-link-title')}</Heading>
      <Field label={t('household-link-label')} autoCapitalize="none" value={link} onChangeText={setLink} />
      <View style={styles.row}>
        <Button
          label={t('household-link-open')}
          onPress={() => {
            const token = householdToken(link);
            if (token) {
              setOffer(token);
              setLink('');
            } else setError(t('error-not-an-invite-link'));
          }}
        />
      </View>
    </View>
  );
}

function HouseholdDetail({ id, onLeft }: { id: number; onLeft: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [details, setDetails] = useState<HouseholdDetails | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [fresh, setFresh] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setDetails(await api.household(id));
    } catch (e) {
      setError(describe(e, t, 'error-load-households'));
    }
  }, [id, t]);
  useEffect(() => void load(), [load]);

  if (!details) return error ? <ErrorText>{error}</ErrorText> : <Text>{t('household-members-loading')}</Text>;
  const owner = details.household.role === 'owner';

  const remove = (userId: number, name: string, self: boolean) => {
    const last = self && details.members.length === 1;
    Alert.alert(
      t(self ? 'household-leave-title' : 'household-remove-title', { name: self ? details.household.name : name }),
      self
        ? t(last ? 'household-leave-last-note' : 'household-leave-note')
        : t('household-remove-note', { name: details.household.name }),
      [
        { text: t('household-cancel'), style: 'cancel' },
        {
          text: t(self ? 'household-leave' : 'household-remove'),
          style: 'destructive',
          onPress: async () => {
            try {
              await api.removeMember(id, userId);
              if (self) {
                onLeft();
                await hub.refresh();
              } else await load();
            } catch (e) {
              setError(describe(e, t, 'error-remove-member'));
            }
          },
        },
      ],
    );
  };

  return (
    <View style={{ gap: 8 }}>
      <Heading small>{t('household-members')}</Heading>
      {details.members.map((m) => {
        const self = m.id === hub.user.id;
        const label = m.name || t('household-member-unnamed');
        return (
          <View key={m.id} style={styles.row}>
            <Text style={styles.grow}>
              {label}
              {self ? ` (${t('household-member-you')})` : ''} · {t(m.role === 'owner' ? 'household-role-owner' : 'household-role-member')}
            </Text>
            {owner && !self ? (
              <Button label={t('household-remove')} a11y={t('household-remove-label', { name: label })} onPress={() => remove(m.id, label, false)} />
            ) : null}
          </View>
        );
      })}
      <View style={styles.row}>
        <Button label={t('household-leave')} onPress={() => remove(hub.user.id, hub.user.name, true)} />
      </View>

      {owner ? (
        <>
          <Text style={styles.muted}>{t('household-invites-note')}</Text>
          <View style={styles.row}>
            <Button
              label={t('admin-invite-create')}
              onPress={async () => {
                try {
                  const created = await api.createHouseholdInvite(id);
                  setFresh(householdLink(baseUrl, created.token));
                  await load();
                } catch (e) {
                  setError(describe(e, t, 'error-create-invite'));
                }
              }}
            />
          </View>
          {fresh ? (
            <View style={{ gap: 4 }}>
              <Text style={styles.muted}>{t('admin-invite-new-note')}</Text>
              <Text selectable>{fresh}</Text>
              <View style={styles.row}>
                <Button label={t('admin-invite-copy')} onPress={() => void Clipboard.setStringAsync(fresh)} />
              </View>
            </View>
          ) : null}
          {details.invites.map((invite) => (
            <View key={invite.id} style={styles.row}>
              <Text style={styles.grow}>
                {t('admin-invite-expires', { date: new Date(invite.expires_at_ms).toLocaleDateString() })}
              </Text>
              <Button
                label={t('admin-invite-cancel')}
                a11y={t('admin-invite-cancel-label', { date: new Date(invite.created_at_ms).toLocaleDateString() })}
                onPress={async () => {
                  try {
                    await api.cancelHouseholdInvite(id, invite.id);
                    await load();
                  } catch (e) {
                    setError(describe(e, t, 'error-cancel-invite'));
                  }
                }}
              />
            </View>
          ))}
        </>
      ) : null}
      {error ? <ErrorText>{error}</ErrorText> : null}
    </View>
  );
}

/** An invite link that was opened: who invites to what, and a choice to accept. */
export function JoinOffer({ token, onDone }: { token: string; onDone: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [state, setState] = useState<
    { step: 'checking' } | { step: 'offer'; household: string; by: string } | { step: 'joining' } | { step: 'failed'; text: string }
  >({ step: 'checking' });

  useEffect(() => {
    api.previewHouseholdInvite(token).then(
      (p) => setState({ step: 'offer', household: p.household, by: p.invited_by }),
      (e) => setState({ step: 'failed', text: describe(e, t, 'error-check-invite') }),
    );
  }, [token, t]);

  const accept = async () => {
    setState({ step: 'joining' });
    try {
      const joined = await api.acceptHouseholdInvite(token);
      await hub.refresh();
      Alert.alert(t('info-joined', { name: joined.name }));
      onDone();
    } catch (e) {
      setState({ step: 'failed', text: describe(e, t, 'error-accept-invite') });
    }
  };

  return (
    <View style={{ gap: 12 }}>
      {state.step === 'checking' ? <Text>{t('invite-checking')}</Text> : null}
      {state.step === 'joining' ? <Text>{t('join-joining')}</Text> : null}
      {state.step === 'offer' ? (
        <>
          <Heading>
            {state.by
              ? t('join-title', { name: state.by, household: state.household })
              : t('join-title-unnamed', { household: state.household })}
          </Heading>
          <Text>{t('join-note')}</Text>
          <View style={styles.row}>
            <Button primary label={t('join-accept')} onPress={() => void accept()} />
            <Button label={t('join-decline')} onPress={onDone} />
          </View>
        </>
      ) : null}
      {state.step === 'failed' ? (
        <>
          <ErrorText>{state.text}</ErrorText>
          <View style={styles.row}>
            <Button label={t('join-decline')} onPress={onDone} />
          </View>
        </>
      ) : null}
    </View>
  );
}

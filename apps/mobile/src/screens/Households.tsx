import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';
import * as Clipboard from 'expo-clipboard';

import { api, baseUrl, type HouseholdDetails } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { householdLink, householdToken } from '../links';
import { MAX_HOUSEHOLD_NAME_CHARS } from '../region';
import { Button, Card, ErrorText, Field, Heading, Text, colors, space, styles } from '../ui/kit';
import { Confirm } from '../ui/parts';

export function HouseholdsPage() {
  const { t } = useTranslation();
  const hub = useHub();
  const [name, setName] = useState('');
  const [link, setLink] = useState('');
  const [error, setError] = useState<string | null>(null);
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
    <View style={{ gap: space.s4 }}>
      {hub.households.map((h) => (
        <HouseholdDetail key={h.id} id={h.id} onLeft={() => undefined} />
      ))}

      <Card>
        <Text style={styles.label}>{t('household-create-title')}</Text>
        <Text style={styles.meta}>{t('household-create-note')}</Text>
        <Field label={t('household-name')} value={name} onChangeText={setName} />
        {error ? <ErrorText>{error}</ErrorText> : null}
        <View style={styles.row}>
          <Button primary label={t('household-create')} onPress={() => void create()} />
        </View>
      </Card>

      <Card>
        <Text style={styles.label}>{t('household-link-title')}</Text>
        <Field label={t('household-link-label')} autoCapitalize="none" value={link} onChangeText={setLink} />
        <View style={styles.row}>
          <Button
            outline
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
      </Card>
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

  const [asking, setAsking] = useState<{ userId: number; name: string; self: boolean } | null>(null);

  if (!details) return error ? <ErrorText>{error}</ErrorText> : <Text style={styles.meta}>{t('household-members-loading')}</Text>;
  const owner = details.household.role === 'owner';
  const last = asking?.self === true && details.members.length === 1;

  const confirmed = async () => {
    if (!asking) return;
    const { userId, self } = asking;
    setAsking(null);
    try {
      await api.removeMember(id, userId);
      if (self) {
        onLeft();
        await hub.refresh();
      } else await load();
    } catch (e) {
      setError(describe(e, t, 'error-remove-member'));
    }
  };

  return (
    <View style={{ gap: space.s4 }}>
      <Confirm
        visible={asking !== null}
        title={asking ? t(asking.self ? 'household-leave-title' : 'household-remove-title', { name: asking.self ? details.household.name : asking.name }) : ''}
        note={
          asking
            ? asking.self
              ? t(last ? 'household-leave-last-note' : 'household-leave-note')
              : t('household-remove-note', { name: details.household.name })
            : ''
        }
        confirm={t(asking?.self ? 'household-leave' : 'household-remove')}
        cancel={t('household-cancel')}
        onConfirm={() => void confirmed()}
        onClose={() => setAsking(null)}
      />
      <Card>
        <View>
          <Text style={styles.subheading}>{details.household.name}</Text>
          <Text style={styles.meta}>{t(owner ? 'household-role-owner' : 'household-role-member')}</Text>
        </View>
        <Text style={styles.label}>{t('household-members')}</Text>
        {details.members.map((m) => {
          const self = m.id === hub.user.id;
          const label = m.name || t('household-member-unnamed');
          return (
            <View key={m.id} style={[styles.row, { justifyContent: 'space-between', borderTopWidth: 1, borderTopColor: colors.line, paddingTop: space.s3 }]}>
              <View style={{ flexShrink: 1 }}>
                <Text>{`${label}${self ? ` (${t('household-member-you')})` : ''}`}</Text>
                <Text style={styles.meta}>{t(m.role === 'owner' ? 'household-role-owner' : 'household-role-member')}</Text>
              </View>
              {owner && !self ? (
                <Button small label={t('household-remove')} a11y={t('household-remove-label', { name: label })} onPress={() => setAsking({ userId: m.id, name: label, self: false })} />
              ) : null}
            </View>
          );
        })}
        <View style={styles.row}>
          <Button label={t('household-leave')} onPress={() => setAsking({ userId: hub.user.id, name: hub.user.name, self: true })} />
        </View>
      </Card>

      {owner ? (
        <Card>
          <Text style={styles.label}>{t('admin-invites')}</Text>
          <Text style={styles.meta}>{t('household-invites-note')}</Text>
          <View style={styles.row}>
            <Button
              primary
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
            <View style={{ gap: space.s2 }}>
              <Text style={styles.label}>{t('admin-invite-new')}</Text>
              <Text selectable style={styles.input}>{fresh}</Text>
              <Text style={styles.meta}>{t('admin-invite-new-note')}</Text>
              <View style={styles.row}>
                <Button outline small label={t('admin-invite-copy')} onPress={() => void Clipboard.setStringAsync(fresh)} />
                <Button small label={t('action-dismiss')} onPress={() => setFresh(null)} />
              </View>
            </View>
          ) : null}
          {details.invites.length > 0 ? <Text style={styles.label}>{t('admin-invites-open')}</Text> : null}
          {details.invites.map((invite) => (
            <View key={invite.id} style={[styles.row, { justifyContent: 'space-between', borderTopWidth: 1, borderTopColor: colors.line, paddingTop: space.s3 }]}>
              <Text style={{ flexShrink: 1 }}>{t('admin-invite-expires', { date: new Date(invite.expires_at_ms).toLocaleDateString() })}</Text>
              <Button
                small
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
        </Card>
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
      void joined;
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

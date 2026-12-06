import * as ImagePicker from 'expo-image-picker';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Image, Pressable, View } from 'react-native';

import { api, type Profile } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { MAX_PICTURE_BYTES, initials, pictureMime } from '../region';
import { Button, Choice, ErrorText, Field, Heading, Text, colors, styles, type Scheme } from '../ui/kit';
import { AdminPage } from './Admin';
import { RegionForm } from './RegionForm';
import { HouseholdsPage } from './Households';

export type SettingsPage = 'profile' | 'server' | null;

export type Appearance = 'system' | Scheme;

type Page = 'profile' | 'appearance' | 'households' | 'server' | 'about' | null;

export function SettingsScreen({
  isAdmin,
  appearance,
  onAppearance,
  onSignOut,
  onLanguage,
  start = null,
}: {
  /** The page to open first; the screen is remounted to change it. */
  start?: SettingsPage;
  isAdmin: boolean;
  appearance: Appearance;
  onAppearance: (value: Appearance) => void;
  onSignOut: () => void;
  onLanguage: (code: string | null) => void;
}) {
  const { t } = useTranslation();
  const [page, setPage] = useState<Page>(start);

  if (page === null) {
    const items: { page: Exclude<Page, null>; title: string; note: string }[] = [
      { page: 'profile', title: t('screen-profile'), note: t('settings-profile-note') },
      { page: 'households', title: t('screen-household'), note: t('settings-households-note') },
      { page: 'appearance', title: t('screen-appearance'), note: t('settings-appearance-note') },
      ...(isAdmin ? [{ page: 'server' as const, title: t('screen-admin'), note: t('settings-server-note') }] : []),
      { page: 'about', title: t('screen-about'), note: t('settings-about-note') },
    ];
    return (
      <View style={{ gap: 12 }}>
        <Heading>{t('screen-settings')}</Heading>
        {items.map((item) => (
          <Pressable
            key={item.page}
            accessibilityRole="button"
            accessibilityLabel={item.title}
            onPress={() => setPage(item.page)}
            style={styles.card}
          >
            <Text style={styles.name}>{item.title}</Text>
            <Text style={styles.muted}>{item.note}</Text>
          </Pressable>
        ))}
        <Button label={t('settings-sign-out')} onPress={onSignOut} />
      </View>
    );
  }

  return (
    <View style={{ gap: 12 }}>
      <View style={styles.row}>
        <Button label={`‹ ${t('screen-settings')}`} a11y={t('action-back-to-settings')} onPress={() => setPage(null)} />
      </View>
      {page === 'profile' ? <ProfilePage onLanguage={onLanguage} /> : null}
      {page === 'households' ? <HouseholdsPage /> : null}
      {page === 'server' ? <AdminPage /> : null}
      {page === 'appearance' ? (
        <View style={{ gap: 12 }}>
          <Heading>{t('settings-appearance')}</Heading>
          <Choice
            value={appearance}
            options={[
              { value: 'system', label: t('appearance-system') },
              { value: 'light', label: t('appearance-light') },
              { value: 'dark', label: t('appearance-dark') },
            ]}
            onChange={onAppearance}
          />
          <Text style={styles.muted}>{t('settings-saved-on-device')}</Text>
        </View>
      ) : null}
      {page === 'about' ? (
        <View style={{ gap: 12 }}>
          <Heading>{t('screen-about')}</Heading>
          <Text>{t('app-name')}</Text>
        </View>
      ) : null}
    </View>
  );
}

function ProfilePage({ onLanguage }: { onLanguage: (code: string | null) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const profile = hub.profile;
  const [form, setForm] = useState({
    handle: profile.handle ?? '',
    first_name: profile.first_name ?? '',
    middle_name: profile.middle_name ?? '',
    surname: profile.surname ?? '',
    birthday: profile.birthday ?? '',
  });
  const [message, setMessage] = useState<{ error: boolean; text: string } | null>(null);
  const [picture, setPicture] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!profile.picture) return setPicture(null);
    api.picture().then((p) => setPicture(p.data), () => setPicture(null));
  }, [profile.picture]);

  const apply = (next: Profile) => {
    hub.profile = next;
    hub.changed();
  };

  const saveDetails = async () => {
    setBusy(true);
    try {
      apply(await api.updateProfile({ ...form }));
      setMessage({ error: false, text: t('info-profile-saved') });
    } catch (e) {
      setMessage({ error: true, text: describe(e, t, 'error-save-profile') });
    } finally {
      setBusy(false);
    }
  };

  const pick = async () => {
    const result = await ImagePicker.launchImageLibraryAsync({ mediaTypes: ['images'], base64: true, quality: 0.8 });
    const asset = result.assets?.[0];
    if (result.canceled || !asset) return;
    if (!asset.base64) return setMessage({ error: true, text: t('error-file-unreadable') });
    if ((asset.base64.length * 3) / 4 > MAX_PICTURE_BYTES) {
      return setMessage({ error: true, text: t('error-picture-too-large') });
    }
    try {
      apply(await api.setPicture(asset.base64));
      setMessage(null);
    } catch (e) {
      setMessage({ error: true, text: describe(e, t, 'error-save-profile') });
    }
  };

  const set = (patch: Partial<typeof form>) => setForm({ ...form, ...patch });

  return (
    <View style={{ gap: 12 }}>
      <Heading>{t('screen-profile')}</Heading>

      <Heading small>{t('profile-picture')}</Heading>
      {picture ? (
        <Image
          accessibilityLabel={t('profile-your-photo')}
          source={{ uri: `data:${pictureMime(picture)};base64,${picture}` }}
          style={{ width: 96, height: 96, borderRadius: 48 }}
        />
      ) : (
        <Text accessibilityLabel={t('profile-your-initials', { initials: initials(form.first_name, form.surname, form.handle) })} style={styles.name}>
          {initials(form.first_name, form.surname, form.handle)}
        </Text>
      )}
      <View style={styles.row}>
        <Button label={t(profile.picture ? 'profile-replace' : 'profile-upload')} onPress={() => void pick()} />
        {profile.picture ? (
          <Button
            label={t('profile-remove-photo')}
            onPress={() => api.removePicture().then(apply, (e) => setMessage({ error: true, text: describe(e, t, 'error-save-profile') }))}
          />
        ) : null}
      </View>
      <Text style={styles.muted}>{t('profile-picture-hint')}</Text>

      <Field label={t('profile-handle')} hint={t('profile-handle-hint')} autoCapitalize="none" value={form.handle} onChangeText={(handle) => set({ handle })} />
      <Field label={t('profile-first-name')} value={form.first_name} onChangeText={(first_name) => set({ first_name })} />
      <Field label={t('profile-optional', { label: t('profile-middle-name') })} value={form.middle_name} onChangeText={(middle_name) => set({ middle_name })} />
      <Field label={t('profile-optional', { label: t('profile-surname') })} value={form.surname} onChangeText={(surname) => set({ surname })} />
      <Field
        label={t('profile-optional', { label: t('profile-birthday') })}
        hint={t('profile-birthday-hint', { example: '1990-04-23' })}
        autoCapitalize="none"
        value={form.birthday}
        onChangeText={(birthday) => set({ birthday })}
      />
      {message ? message.error ? <ErrorText>{message.text}</ErrorText> : <Text accessibilityRole="alert">{message.text}</Text> : null}
      <View style={styles.row}>
        <Button primary disabled={busy} label={t(busy ? 'profile-saving' : 'profile-save')} onPress={() => void saveDetails()} />
      </View>

      <RegionForm onLanguage={onLanguage} onError={(text) => setMessage({ error: true, text })} />

      <PasswordForm />
    </View>
  );
}

function PasswordForm() {
  const { t } = useTranslation();
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<{ error: boolean; text: string } | null>(null);

  const change = async () => {
    setBusy(true);
    try {
      await api.changePassword(current, next);
      setCurrent('');
      setNext('');
      setMessage({ error: false, text: t('info-password-changed') });
    } catch (e) {
      const refused = (e as { code?: string }).code === 'invalid_credentials';
      setMessage({ error: true, text: refused ? t('error-password-refused') : describe(e, t, 'error-save-profile') });
    } finally {
      setBusy(false);
    }
  };

  return (
    <View style={{ gap: 12 }}>
      <Heading small>{t('settings-password')}</Heading>
      <Field label={t('settings-current-password')} secureTextEntry autoCapitalize="none" value={current} onChangeText={setCurrent} />
      <Field label={t('settings-new-password')} hint={t('login-password-hint')} secureTextEntry autoCapitalize="none" value={next} onChangeText={setNext} />
      {message ? message.error ? <ErrorText>{message.text}</ErrorText> : <Text accessibilityRole="alert">{message.text}</Text> : null}
      <View style={styles.row}>
        <Button disabled={busy || !current || !next} label={t(busy ? 'settings-changing-password' : 'settings-change-password')} onPress={() => void change()} />
      </View>
    </View>
  );
}

void colors;

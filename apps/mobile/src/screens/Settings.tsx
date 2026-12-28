import * as ImagePicker from 'expo-image-picker';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Image, View } from 'react-native';

import { api, type Profile } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { HOUSEHOLD_FOCUS } from '../nav';
import { allowReminders, loadReminderSetting, saveReminderSetting } from '../platform/reminders';
import { MAX_PICTURE_BYTES, initials, pictureMime } from '../region';
import { Button, Card, Choice, ErrorText, Field, Text, colors, space, styles, type Scheme } from '../ui/kit';
import { RegionForm } from './RegionForm';
import { HouseholdsPage } from './Households';
import { Gallery } from './Gallery';
import { WorldPrototype } from '../world/Prototype';
import { ListRow } from '../ui/design';
import { RowsCard } from '../ui/parts';
import { useWorldMode } from '../world/mode';

export type Appearance = 'system' | Scheme;

export type SettingsPage = 'profile' | 'appearance' | 'households' | 'about' | 'gallery' | 'world';

/** The settings: a menu of categories, and the page of the chosen one (the shell draws the title and back button). */
export function SettingsScreen({
  page,
  onPage,
  appearance,
  onAppearance,
  onLanguage,
  onSignOut,
}: {
  page: SettingsPage | null;
  onPage: (page: SettingsPage) => void;
  appearance: Appearance;
  onAppearance: (value: Appearance) => void;
  onLanguage: (code: string | null) => void;
  onSignOut: () => void;
}) {
  const { t } = useTranslation();

  if (page === null) {
    const items: { page: SettingsPage; icon: 'profile' | 'household' | 'idea' | 'note'; title: string; note: string }[] = [
      { page: 'profile', icon: 'profile', title: t('screen-profile'), note: t('settings-profile-note') },
      { page: 'households', icon: 'household', title: t('screen-household'), note: t('settings-households-note') },
      { page: 'appearance', icon: 'idea', title: t('screen-appearance'), note: t('settings-appearance-note') },
      { page: 'about', icon: 'note', title: t('screen-about'), note: t('settings-about-note') },
    ];
    // One card of rows with chevrons, like the lists of Money and the menu (#308).
    return (
      <View accessibilityLabel={t('screen-settings')}>
        <RowsCard>
          {items.map((item) => (
            <ListRow key={item.page} icon={item.icon} title={item.title} meta={item.note} onPress={() => onPage(item.page)} />
          ))}
        </RowsCard>
      </View>
    );
  }

  return (
    <View style={{ gap: space.s4 }}>
      {page === 'profile' ? <ProfilePage onLanguage={onLanguage} onSignOut={onSignOut} /> : null}
      {page === 'households' ? <HouseholdsPage /> : null}
      {page === 'appearance' ? (
        <Card>
          <Text style={styles.label}>{t('settings-appearance')}</Text>
          <Choice
            value={appearance}
            options={[
              { value: 'system', label: t('appearance-system') },
              { value: 'light', label: t('appearance-light') },
              { value: 'dark', label: t('appearance-dark') },
            ]}
            onChange={onAppearance}
          />
          <Text style={styles.meta}>{t('settings-saved-on-device')}</Text>
        </Card>
      ) : null}
      {page === 'appearance' ? <ReminderCard /> : null}
      {page === 'appearance' && !HOUSEHOLD_FOCUS ? <WorldModeCard /> : null}
      {page === 'about' ? (
        <Card>
          <Text style={styles.label}>{t('settings-font-licences')}</Text>
          <Text style={styles.meta}>
            {t('settings-fonts')} {t('licence-newsreader')}, {t('licence-figtree')}
          </Text>
        </Card>
      ) : null}
      {page === 'about' && __DEV__ ? (
        <RowsCard>
          <ListRow icon="more" title={t('settings-gallery')} onPress={() => onPage('gallery')} />
          <ListRow icon="world" title={t('settings-world')} onPress={() => onPage('world')} />
        </RowsCard>
      ) : null}
      {page === 'gallery' && __DEV__ ? <Gallery /> : null}
      {page === 'world' && __DEV__ ? <WorldPrototype /> : null}
    </View>
  );
}

/** The evening reminder: off until the person turns it on, which is when the system asks for permission. */
function ReminderCard() {
  const { t } = useTranslation();
  const [on, setOn] = useState(false);
  const [denied, setDenied] = useState(false);
  useEffect(() => {
    void loadReminderSetting().then(setOn);
  }, []);
  const choose = async (next: 'on' | 'off') => {
    const wanted = next === 'on';
    if (wanted && !(await allowReminders())) return setDenied(true);
    setDenied(false);
    setOn(wanted);
    await saveReminderSetting(wanted);
  };
  return (
    <Card>
      <Text style={styles.label}>{t('notify-evening-title')}</Text>
      <Choice
        value={on ? 'on' : 'off'}
        options={[
          { value: 'off', label: t('settings-off') },
          { value: 'on', label: t('settings-on') },
        ]}
        onChange={(v) => void choose(v)}
      />
      <Text style={styles.meta}>{t(denied ? 'notify-evening-denied' : 'notify-evening-note')}</Text>
    </Card>
  );
}

/** How the world is drawn (#253): the world itself has no switch. */
function WorldModeCard() {
  const { t } = useTranslation();
  const [mode, setMode] = useWorldMode();
  return (
    <Card>
      <Text style={styles.label}>{t('world-mode')}</Text>
      <Choice
        value={mode}
        options={[
          { value: 'full', label: t('world-mode-full') },
          { value: 'saver', label: t('world-mode-saver') },
          { value: 'calm', label: t('world-mode-calm') },
        ]}
        onChange={setMode}
      />
      <Text style={styles.meta}>{t('world-mode-note')}</Text>
    </Card>
  );
}

function ProfilePage({ onLanguage, onSignOut }: { onLanguage: (code: string | null) => void; onSignOut: () => void }) {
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

  const note = message ? (
    message.error ? <ErrorText>{message.text}</ErrorText> : <Text accessibilityRole="alert" style={styles.meta}>{message.text}</Text>
  ) : null;
  const letters = initials(form.first_name, form.surname, form.handle);

  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <View style={{ alignItems: 'center', gap: space.s3 }}>
          <Text style={styles.label}>{t('profile-picture')}</Text>
          <View
            style={{
              width: 128,
              height: 128,
              borderRadius: 64,
              overflow: 'hidden',
              backgroundColor: colors['home-wash'],
              alignItems: 'center',
              justifyContent: 'center',
            }}
          >
            {picture ? (
              <Image
                accessibilityLabel={t('profile-your-photo')}
                source={{ uri: `data:${pictureMime(picture)};base64,${picture}` }}
                style={{ width: 128, height: 128 }}
              />
            ) : (
              <Text accessibilityLabel={t('profile-your-initials', { initials: letters })} style={[styles.display, { color: colors.home, fontSize: 48, lineHeight: 52 }]}>
                {letters}
              </Text>
            )}
          </View>
          <View style={[styles.row, { justifyContent: 'center' }]}>
            <Button outline small label={t(profile.picture ? 'profile-replace' : 'profile-upload')} onPress={() => void pick()} />
            {profile.picture ? (
              <Button
                small
                label={t('profile-remove-photo')}
                onPress={() => api.removePicture().then(apply, (e) => setMessage({ error: true, text: describe(e, t, 'error-save-profile') }))}
              />
            ) : null}
          </View>
          <Text style={[styles.meta, { textAlign: 'center' }]}>{t('profile-picture-hint')}</Text>
        </View>
      </Card>

      <Card>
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
        <View style={styles.row}>
          <Button primary disabled={busy} label={t(busy ? 'profile-saving' : 'profile-save')} onPress={() => void saveDetails()} />
        </View>
        {note}
      </Card>

      <Card>
        <RegionForm onLanguage={onLanguage} onError={(text) => setMessage({ error: true, text })} />
      </Card>

      <PasswordForm />
      <View style={styles.row}>
        <Button label={t('settings-sign-out')} onPress={onSignOut} />
      </View>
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
    <Card>
      <Text style={styles.label}>{t('settings-password')}</Text>
      <Field label={t('settings-current-password')} secureTextEntry autoCapitalize="none" value={current} onChangeText={setCurrent} />
      <Field label={t('settings-new-password')} hint={t('login-password-hint')} secureTextEntry autoCapitalize="none" value={next} onChangeText={setNext} />
      <View style={styles.row}>
        <Button primary disabled={busy || !current || !next} label={t(busy ? 'settings-changing-password' : 'settings-change-password')} onPress={() => void change()} />
      </View>
      {message ? message.error ? <ErrorText>{message.text}</ErrorText> : <Text accessibilityRole="alert" style={styles.meta}>{message.text}</Text> : null}
    </Card>
  );
}

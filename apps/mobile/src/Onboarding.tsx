// The questions after the first sign-in: handle, name, avatar, region, picture
// and birthday. Only the handle and the first name are needed.

import * as ImagePicker from 'expo-image-picker';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api } from './api/client';
import { describe } from './api/errors';
import { useHub } from './data/hub';
import { MAX_PICTURE_BYTES, normalizeHandle } from './region';
import { AvatarEditor } from './screens/AvatarEditor';
import { RegionForm } from './screens/RegionForm';
import { Button, ErrorText, Field, Heading, Text, colors, space, styles } from './ui/kit';
import { AvatarPicture } from './avatar3d/pictures';

type Step = 'welcome' | 'handle' | 'name' | 'avatar' | 'region' | 'picture' | 'birthday' | 'done';

const COUNTED: Step[] = ['handle', 'name', 'avatar', 'region', 'picture', 'birthday'];
const ORDER: Step[] = ['welcome', ...COUNTED, 'done'];
const SKIPPABLE: Step[] = ['avatar', 'region', 'picture', 'birthday'];

export function Onboarding({ onLanguage }: { onLanguage: (code: string | null) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [step, setStep] = useState<Step>('welcome');
  const [handle, setHandle] = useState(hub.profile.handle ?? '');
  const [first, setFirst] = useState(hub.profile.first_name ?? '');
  const [middle, setMiddle] = useState(hub.profile.middle_name ?? '');
  const [surname, setSurname] = useState(hub.profile.surname ?? '');
  const [birthday, setBirthday] = useState(hub.profile.birthday ?? '');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  // The avatar is drawn from the first screen on, with the default look until the server answers.
  useEffect(() => {
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  const avatar = <AvatarPicture look={hub.avatar.data?.look} worn={hub.avatar.data?.worn} size={120} />;

  const go = (to: Step) => {
    setError(null);
    setStep(to);
  };
  const next = () => go(ORDER[ORDER.indexOf(step) + 1]);
  const back = () => go(ORDER[ORDER.indexOf(step) - 1]);

  /** Saves what a step asked for, then goes on. */
  const save = async (update: Parameters<typeof api.updateProfile>[0]) => {
    setBusy(true);
    try {
      hub.profile = await api.updateProfile(update);
      hub.changed();
      next();
    } catch (e) {
      setError(describe(e, t, 'error-save-profile'));
    } finally {
      setBusy(false);
    }
  };

  const pick = async () => {
    const result = await ImagePicker.launchImageLibraryAsync({ mediaTypes: ['images'], base64: true, quality: 0.8 });
    const asset = result.assets?.[0];
    if (result.canceled || !asset) return;
    if (!asset.base64) return setError(t('error-file-unreadable'));
    if ((asset.base64.length * 3) / 4 > MAX_PICTURE_BYTES) return setError(t('error-picture-too-large'));
    try {
      hub.profile = await api.setPicture(asset.base64);
      hub.changed();
      next();
    } catch (e) {
      setError(describe(e, t, 'error-save-profile'));
    }
  };

  const number = COUNTED.indexOf(step) + 1;

  return (
    <View style={{ gap: 12 }}>
      {number > 0 ? (
        <View style={{ gap: space.s1 }}>
          <Text style={styles.meta}>{t('onboarding-progress', { number, total: COUNTED.length })}</Text>
          <View
            accessibilityRole="progressbar"
            accessibilityValue={{ min: 0, max: COUNTED.length, now: number }}
            style={{ height: 10, borderRadius: 999, backgroundColor: colors.sunken, borderWidth: 1, borderColor: colors.line, overflow: 'hidden' }}
          >
            <View style={{ height: '100%', width: `${(number / COUNTED.length) * 100}%`, backgroundColor: colors.inverse }} />
          </View>
        </View>
      ) : null}

      {step === 'welcome' ? (
        <>
          <View style={{ alignSelf: 'stretch', alignItems: 'center', padding: space.s3, borderRadius: 52, backgroundColor: colors.sunken }}>{avatar}</View>
          <Text accessibilityRole="header" style={[styles.display, { textAlign: 'center' }]}>{t('onboarding-welcome-title')}</Text>
          <Text style={[styles.note, { textAlign: 'center' }]}>{t('onboarding-welcome-note')}</Text>
          <View style={[styles.row, { justifyContent: 'center' }]}>
            <Button primary label={t('onboarding-start')} onPress={next} />
          </View>
        </>
      ) : null}

      {step === 'handle' ? (
        <>
          <Heading>{t('onboarding-handle-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-handle-note')}</Text>
          <Field label={t('profile-handle')} hint={t('profile-handle-hint')} autoCapitalize="none" value={handle} onChangeText={setHandle} />
        </>
      ) : null}

      {step === 'name' ? (
        <>
          <Heading>{t('onboarding-name-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-private-note')}</Text>
          <Field label={t('profile-first-name')} value={first} onChangeText={setFirst} />
          <Field label={t('profile-optional', { label: t('profile-middle-name') })} value={middle} onChangeText={setMiddle} />
          <Field label={t('profile-optional', { label: t('profile-surname') })} value={surname} onChangeText={setSurname} />
        </>
      ) : null}

      {step === 'avatar' ? (
        <>
          <Heading>{t('onboarding-avatar-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-avatar-note')}</Text>
          <AvatarEditor lookOnly />
        </>
      ) : null}

      {step === 'region' ? (
        <>
          <Text style={styles.note}>{t('onboarding-region-note')}</Text>
          <RegionForm onLanguage={onLanguage} onError={setError} />
        </>
      ) : null}

      {step === 'picture' ? (
        <>
          <Heading>{t('onboarding-picture-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-picture-note')}</Text>
          <View style={styles.row}>
            <Button label={t('profile-upload')} onPress={() => void pick()} />
          </View>
          <Text style={styles.note}>{t('profile-picture-hint')}</Text>
        </>
      ) : null}

      {step === 'birthday' ? (
        <>
          <Heading>{t('onboarding-birthday-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-private-note')}</Text>
          <Field
            label={t('profile-birthday')}
            hint={t('profile-birthday-hint', { example: '1990-04-23' })}
            autoCapitalize="none"
            value={birthday}
            onChangeText={setBirthday}
          />
        </>
      ) : null}

      {step === 'done' ? (
        <>
          <View style={{ alignSelf: 'stretch', alignItems: 'center', padding: space.s3, borderRadius: 52, backgroundColor: colors.sunken }}>{avatar}</View>
          <Text accessibilityRole="header" style={[styles.display, { textAlign: 'center' }]}>{t('onboarding-done-title')}</Text>
          <Text>{t('onboarding-done-note', { handle: hub.profile.handle ?? '' })}</Text>
          <View style={[styles.row, { justifyContent: 'center' }]}>
            <Button primary label={t('onboarding-enter')} onPress={() => { hub.onboarding = false; hub.changed(); }} />
          </View>
        </>
      ) : null}

      {error ? <ErrorText>{error}</ErrorText> : null}

      {step !== 'welcome' && step !== 'done' ? (
        <View style={styles.row}>
          <Button
            primary
            disabled={busy}
            label={t('onboarding-continue')}
            onPress={() => {
              if (step === 'handle') {
                const normalized = normalizeHandle(handle);
                if (!normalized) return setError(t('error-handle-rules'));
                void save({ handle: normalized });
              } else if (step === 'name') {
                if (!first.trim()) return setError(t('error-first-name-missing'));
                void save({ first_name: first, middle_name: middle, surname });
              } else if (step === 'birthday') {
                void save({ birthday });
              } else next();
            }}
          />
          <Button label={t('onboarding-back')} onPress={back} />
          {SKIPPABLE.includes(step) ? <Button outline label={t('onboarding-skip')} onPress={next} /> : null}
        </View>
      ) : null}
    </View>
  );
}

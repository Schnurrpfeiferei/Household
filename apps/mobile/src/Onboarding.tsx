// The start after the first sign-in (#158): language, a name and handle, the avatar with a look at the world, and a
// household to make or join. Only the name and handle are needed; everything else can be skipped and changed later
// in Settings. Four screens, one question each, buttons fixed at the bottom and steps that slide (#195); Today
// follows straight after.

import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Animated, Pressable, ScrollView, View } from 'react-native';

import { api } from './api/client';
import { describe } from './api/errors';
import { useHub } from './data/hub';
import { inviteOf, suggestHandle } from './features/onboarding';
import { LANGUAGES, normalizeHandle } from './region';
import { HOUSEHOLD_FOCUS } from './nav';
import { AvatarEditor } from './screens/AvatarEditor';
import { AvatarPicture } from './avatar3d/pictures';
import { ChipFilter } from './ui/design';
import { Button, ErrorText, Field, Heading, Text, colors, radius, size, space, styles } from './ui/kit';
import { ease, motion, useReducedMotion } from './ui/motion';
import { CreatureArt } from './ui/CreatureArt';

// The household comes before the avatar: the app is for the people of one home, and the avatar is optional.
export const STEPS = ['welcome', 'you', 'household', 'avatar'] as const;
type Step = (typeof STEPS)[number];

export function Onboarding({ onLanguage, joinToken }: { onLanguage: (code: string | null) => void; joinToken?: string | null }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [step, setStep] = useState<Step>('welcome');
  const [language, setLanguage] = useState(hub.profile.language || i18n.language.slice(0, 2));
  const [first, setFirst] = useState(hub.profile.first_name ?? '');
  const [handle, setHandle] = useState(hub.profile.handle ?? '');
  const [handleTouched, setHandleTouched] = useState(!!hub.profile.handle);
  const [household, setHousehold] = useState<{ mode: 'make' | 'join'; name: string; code: string }>({ mode: 'make', name: '', code: '' });
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  // The avatar is drawn from the first screen on, with the default look until the server answers.
  useEffect(() => {
    void hub.avatar.load().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  const avatar = <AvatarPicture look={hub.avatar.data?.look} worn={hub.avatar.data?.worn} size={120} />;

  // Steps slide: forward from the right, back from the left (#195).
  const reduced = useReducedMotion();
  const slide = useRef(new Animated.Value(1)).current;
  const dir = useRef(1);
  const bar = useRef(new Animated.Value(1)).current;
  const go = (to: Step) => {
    setError(null);
    dir.current = STEPS.indexOf(to) >= STEPS.indexOf(step) ? 1 : -1;
    setStep(to);
  };
  // Runs once the new step is drawn, so the animation drives the step's own view.
  const initial = useRef(true);
  useEffect(() => {
    if (initial.current || reduced) {
      initial.current = false;
      return;
    }
    slide.setValue(0);
    Animated.timing(slide, { toValue: 1, duration: motion.sheet + 60, easing: ease, useNativeDriver: true }).start();
  }, [step]); // eslint-disable-line react-hooks/exhaustive-deps
  // Someone who came with an invite link joins that household right after, so the household step is left out.
  const steps: readonly Step[] = joinToken ? STEPS.filter((x) => x !== 'household') : STEPS;
  const last: Step = 'avatar';
  const finish = () => {
    hub.onboarding = false;
    hub.changed();
  };
  const next = () => (step === last ? finish() : go(steps[steps.indexOf(step) + 1]));
  const back = () => go(steps[Math.max(0, steps.indexOf(step) - 1)]);

  const run = async (work: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await work();
      next();
    } catch (e) {
      setError(describe(e, t, 'error-save-profile'));
    } finally {
      setBusy(false);
    }
  };

  const chooseLanguage = (code: string) => {
    setLanguage(code);
    onLanguage(code);
  };

  const onContinue = () => {
    if (step === 'welcome')
      return void run(async () => {
        if (language !== hub.profile.language) {
          hub.profile = await api.updateProfile({ language });
          hub.changed();
        }
      });
    if (step === 'you') {
      if (!first.trim()) return setError(t('error-first-name-missing'));
      const normalized = normalizeHandle(handle);
      if (!normalized) return setError(t('error-handle-rules'));
      return void run(async () => {
        hub.profile = await api.updateProfile({ handle: normalized, first_name: first });
        hub.changed();
      });
    }
    if (step === 'household') {
      if (household.mode === 'make') {
        if (!household.name.trim()) return next();
        return void run(async () => {
          await api.createHousehold(household.name.trim());
          await hub.refresh();
        });
      }
      const token = inviteOf(household.code);
      if (!token) return setError(t('onboarding-household-code-bad'));
      return void run(async () => {
        await api.acceptHouseholdInvite(token);
        await hub.refresh();
      });
    }
    next();
  };

  const number = steps.indexOf(step) + 1;
  const total = steps.length;
  const skippable = step === 'avatar' || step === 'household';

  const progress = (number / total) * 100;
  useEffect(() => {
    Animated.timing(bar, { toValue: progress, duration: reduced ? 0 : motion.sheet, easing: ease, useNativeDriver: false }).start();
  }, [progress, reduced, bar]);
  const offset = slide.interpolate({ inputRange: [0, 1], outputRange: [dir.current * 40, 0] });
  // On the household step, Continue already goes on without a household, so Skip is only offered beside a filled form.
  const showSkip = skippable && !(step === 'household' && household.mode === 'make' && !household.name.trim());

  return (
    <View style={{ flex: 1, width: '100%', maxWidth: 520, alignSelf: 'center' }}>
      <View style={{ gap: space.s2, paddingHorizontal: size.gutter, paddingTop: size.gutter, paddingBottom: space.s2 }}>
        <View style={{ flexDirection: 'row', alignItems: 'center', minHeight: 24 }}>
          <Text style={[styles.meta, { flex: 1 }]}>{t('onboarding-progress', { number, total })}</Text>
          {showSkip ? (
            <Pressable accessibilityRole="button" onPress={next} hitSlop={12}>
              <Text style={[styles.label, { color: colors['ink-soft'], textDecorationLine: 'underline' }]}>{t('onboarding-skip')}</Text>
            </Pressable>
          ) : null}
        </View>
        <View
          accessibilityRole="progressbar"
          accessibilityValue={{ min: 0, max: total, now: number }}
          style={{ height: 8, borderRadius: radius.pill, backgroundColor: colors.sunken, overflow: 'hidden' }}
        >
          <Animated.View style={{ height: '100%', borderRadius: radius.pill, width: bar.interpolate({ inputRange: [0, 100], outputRange: ['0%', '100%'] }), backgroundColor: colors.inverse }} />
        </View>
      </View>

      <ScrollView style={{ flex: 1 }} contentContainerStyle={{ padding: size.gutter, paddingTop: space.s4, paddingBottom: space.s6 }} keyboardShouldPersistTaps="handled">
        <Animated.View style={{ gap: space.s4, opacity: slide.interpolate({ inputRange: [0, 1], outputRange: [0, 1] }), transform: [{ translateX: offset }] }}>
      {step === 'welcome' ? (
        <>
          <View style={{ alignSelf: 'stretch', alignItems: 'center', padding: space.s3, borderRadius: 52, backgroundColor: colors.sunken }}>{avatar}</View>
          <Text accessibilityRole="header" style={[styles.display, { textAlign: 'center' }]}>
            {t('onboarding-welcome-title')}
          </Text>
          <Text style={[styles.note, { textAlign: 'center' }]}>{t('onboarding-welcome-short')}</Text>
          <ChipFilter label={t('region-language')} value={language} options={LANGUAGES.map((l) => ({ value: l.code as string, label: l.name }))} onChange={chooseLanguage} />
        </>
      ) : null}

      {step === 'you' ? (
        <>
          <Heading>{t('onboarding-you-title')}</Heading>
          <Field
            label={t('profile-first-name')}
            value={first}
            autoFocus
            onChangeText={(v) => {
              setFirst(v);
              if (!handleTouched) setHandle(suggestHandle(v));
            }}
          />
          <Text style={styles.note}>{t('onboarding-private-note')}</Text>
          <Field
            label={t('profile-handle')}
            hint={t('onboarding-handle-note')}
            autoCapitalize="none"
            value={handle}
            onChangeText={(v) => {
              setHandle(v);
              setHandleTouched(true);
            }}
          />
        </>
      ) : null}

      {step === 'avatar' ? (
        <>
          <Heading>{t('onboarding-avatar-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-avatar-note')}</Text>
          {HOUSEHOLD_FOCUS ? null : (
            <View style={[styles.row, { alignItems: 'center', padding: space.s3, borderRadius: 24, backgroundColor: colors['world-wash'] }]}>
              <CreatureArt species="sprout" rarity="common" size={72} />
              <Text style={[styles.note, { flex: 1 }]}>{t('onboarding-world-note')}</Text>
            </View>
          )}
          <AvatarEditor lookOnly />
        </>
      ) : null}

      {step === 'household' ? (
        <>
          <Heading>{t('onboarding-household-title')}</Heading>
          <Text style={styles.note}>{t('onboarding-household-note')}</Text>
          <ChipFilter
            label={t('onboarding-household-title')}
            value={household.mode}
            options={[
              { value: 'make', label: t('onboarding-household-make') },
              { value: 'join', label: t('onboarding-household-join') },
            ]}
            onChange={(mode) => setHousehold({ ...household, mode })}
          />
          {household.mode === 'make' ? (
            <Field label={t('onboarding-household-name')} value={household.name} onChangeText={(name) => setHousehold({ ...household, name })} />
          ) : (
            <Field label={t('onboarding-household-code')} autoCapitalize="none" autoCorrect={false} value={household.code} onChangeText={(code) => setHousehold({ ...household, code })} />
          )}
        </>
      ) : null}

          {error ? <ErrorText>{error}</ErrorText> : null}
        </Animated.View>
      </ScrollView>

      <View style={{ flexDirection: 'row', gap: space.s2, paddingHorizontal: size.gutter, paddingTop: space.s3, paddingBottom: space.s5, borderTopWidth: 1, borderTopColor: colors.line, backgroundColor: colors.paper }}>
        {step !== 'welcome' ? <Button label={t('onboarding-back')} onPress={back} /> : null}
        <View style={{ flex: 1 }}>
          <Button
            primary
            disabled={busy}
            label={step === 'welcome' ? t('onboarding-start') : step === last ? t('onboarding-finish') : t('onboarding-continue')}
            onPress={onContinue}
          />
        </View>
      </View>
    </View>
  );
}

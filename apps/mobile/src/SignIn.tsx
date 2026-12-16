import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Animated, ScrollView, View } from 'react-native';

import { api, request, type LoginResponse } from './api/client';
import { describe } from './api/errors';
import { Button, ErrorText, Field, Heading, Icon, Pressable, Text, colors, radius, size, space, styles } from './ui/kit';
import { Appear } from './ui/design';
import { ease, motion, useReducedMotion } from './ui/motion';

/** The four areas of the app, floating around its name on the first screen (#194). */
const HERO: { icon: 'recipes' | 'coin' | 'tasks' | 'world'; tone: 'recipes' | 'money' | 'home' | 'world'; x: number; y: number; r: number }[] = [
  { icon: 'recipes', tone: 'recipes', x: -92, y: -18, r: -8 },
  { icon: 'coin', tone: 'money', x: -34, y: 22, r: 6 },
  { icon: 'tasks', tone: 'home', x: 30, y: -24, r: -4 },
  { icon: 'world', tone: 'world', x: 88, y: 16, r: 8 },
];

function Hero() {
  const reduced = useReducedMotion();
  const float = useRef(new Animated.Value(0)).current;
  useEffect(() => {
    if (reduced) return;
    const loop = Animated.loop(
      Animated.sequence([
        Animated.timing(float, { toValue: 1, duration: 2400, easing: ease, useNativeDriver: true }),
        Animated.timing(float, { toValue: 0, duration: 2400, easing: ease, useNativeDriver: true }),
      ]),
    );
    loop.start();
    return () => loop.stop();
  }, [reduced, float]);
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants" style={{ height: 120, alignItems: 'center', justifyContent: 'center' }}>
      {HERO.map((h, i) => (
        <Animated.View
          key={h.icon}
          style={{
            position: 'absolute',
            width: 60,
            height: 60,
            borderRadius: 22,
            backgroundColor: colors[`${h.tone}-wash` as 'home-wash'],
            alignItems: 'center',
            justifyContent: 'center',
            boxShadow: colors.shadow,
            transform: [
              { translateX: h.x },
              { translateY: float.interpolate({ inputRange: [0, 1], outputRange: [h.y, h.y + (i % 2 ? 6 : -6)] }) },
              { rotate: `${h.r}deg` },
            ],
          }}
        >
          <Icon name={h.icon} size={28} color={colors[h.tone]} />
        </Animated.View>
      ))}
    </View>
  );
}

/** Sign in or create an account: two segments, the chosen one filled; the fill slides. */
function ModeSwitch({ creating, onChange, label }: { creating: boolean; onChange: (creating: boolean) => void; label: string }) {
  const { t } = useTranslation();
  const reduced = useReducedMotion();
  const at = useRef(new Animated.Value(creating ? 1 : 0)).current;
  const [width, setWidth] = useState(0);
  useEffect(() => {
    Animated.timing(at, { toValue: creating ? 1 : 0, duration: reduced ? 0 : motion.tab, easing: ease, useNativeDriver: true }).start();
  }, [creating, reduced, at]);
  const half = (width - space.s1 * 2) / 2;
  const segment = (on: boolean, text: string) => (
    <Pressable accessibilityRole="tab" accessibilityState={{ selected: creating === on }} onPress={() => onChange(on)} style={{ flex: 1, minHeight: size.touch - 4, alignItems: 'center', justifyContent: 'center' }}>
      <Text style={[styles.label, { color: creating === on ? colors['on-inverse'] : colors['ink-soft'] }]}>{text}</Text>
    </Pressable>
  );
  return (
    <View accessibilityRole="tablist" accessibilityLabel={label} onLayout={(e) => setWidth(e.nativeEvent.layout.width)} style={{ flexDirection: 'row', padding: space.s1, borderRadius: radius.pill, backgroundColor: colors.sunken }}>
      {width > 0 ? (
        <Animated.View
          style={{ position: 'absolute', top: space.s1, bottom: space.s1, left: space.s1, width: half, borderRadius: radius.pill, backgroundColor: colors.inverse, transform: [{ translateX: at.interpolate({ inputRange: [0, 1], outputRange: [0, half] }) }] }}
        />
      ) : null}
      {segment(false, t('login-sign-in'))}
      {segment(true, t('login-register'))}
    </View>
  );
}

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
    <ScrollView contentContainerStyle={{ flexGrow: 1, justifyContent: 'center', padding: space.s5, paddingVertical: space.s7 }} keyboardShouldPersistTaps="handled">
      <View style={{ width: '100%', maxWidth: 400, alignSelf: 'center', gap: space.s5 }}>
        <Hero />
        <Appear>
          <View style={{ alignItems: 'center', gap: space.s2 }}>
            <Text accessibilityRole="header" style={[styles.display, { textAlign: 'center' }]}>
              {t('app-name')}
            </Text>
            <Text style={[styles.note, { textAlign: 'center', fontSize: 17, lineHeight: 24, maxWidth: 320 }]}>{t('login-pitch')}</Text>
          </View>
        </Appear>
        <Appear>
          <View style={[styles.sheet, { gap: space.s4 }]}>
            {invite ? (
              <>
                <Heading small>{t('invite-title')}</Heading>
                <Text>{link === 'checking' ? t('invite-checking') : link === 'open' ? t('invite-welcome') : t('invite-ask-again')}</Text>
              </>
            ) : (
              <ModeSwitch creating={creating} onChange={(c) => { setCreating(c); setError(null); }} label={t('login-mode')} />
            )}
            {link === 'refused' ? (
              error ? <ErrorText>{error}</ErrorText> : null
            ) : (
              <>
                {invite ? null : <Heading small>{t(creating ? 'login-welcome-new' : 'login-welcome-back')}</Heading>}
                <Field label={t('login-email')} autoCapitalize="none" autoComplete="email" keyboardType="email-address" value={email} onChangeText={setEmail} />
                <Field
                  label={t('login-password')}
                  hint={creating ? t('login-password-hint') : undefined}
                  autoCapitalize="none"
                  autoComplete={creating ? 'new-password' : 'current-password'}
                  secureTextEntry
                  value={password}
                  onChangeText={setPassword}
                  onSubmitEditing={() => email && password && !busy && void submit()}
                />
                {creating && !invite ? <Text style={styles.meta}>{t('login-first-account')}</Text> : null}
                {error ? <ErrorText>{error}</ErrorText> : null}
                <Button
                  primary
                  disabled={busy || !email || !password}
                  label={busy ? t(creating ? 'login-creating' : 'login-signing-in') : t(creating ? 'login-register' : 'login-sign-in')}
                  onPress={() => void submit()}
                />
              </>
            )}
          </View>
        </Appear>
      </View>
    </ScrollView>
  );
}

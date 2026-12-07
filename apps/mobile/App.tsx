import './src/i18n';

import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Linking from 'expo-linking';
import { useFonts } from 'expo-font';
import { StatusBar } from 'expo-status-bar';
import { useCallback, useEffect, useState } from 'react';
import { ActivityIndicator, SafeAreaView, useColorScheme } from 'react-native';

import { forgetToken, readToken, saveToken } from './src/api/tokenStore';
import { api, ApiError, setToken, type LoginResponse, type User } from './src/api/client';
import { HubProvider } from './src/data/hub';
import { Home } from './src/Home';
import i18n, { deviceLanguage } from './src/i18n';
import { accountToken, householdToken } from './src/links';
import type { Appearance } from './src/screens/Settings';
import { useShareToApp } from './src/platform/share';
import { SignIn } from './src/SignIn';
import { applyScheme, colors, fontFiles } from './src/ui/kit';

const TOKEN_KEY = 'session-token';
const APPEARANCE_KEY = 'appearance';
const LANGUAGE_KEY = 'language';

type Signed = { user: User; isAdmin: boolean };

export default function App() {
  const [fontsReady] = useFonts(fontFiles);
  const system = useColorScheme();
  const [appearance, setAppearance] = useState<Appearance>('system');
  const [signed, setSigned] = useState<Signed | null>(null);
  const [loading, setLoading] = useState(true);
  const [join, setJoin] = useState<string | null>(null);
  const [invite, setInvite] = useState<string | null>(null);

  // A link shared from another app waits for the recipe import.
  useShareToApp();

  const scheme = appearance === 'system' ? (system === 'dark' ? 'dark' : 'light') : appearance;
  applyScheme(scheme);

  // The device keeps its own copies of the language and look, so the app starts in them.
  useEffect(() => {
    (async () => {
      const [look, language] = await Promise.all([AsyncStorage.getItem(APPEARANCE_KEY), AsyncStorage.getItem(LANGUAGE_KEY)]);
      if (look === 'light' || look === 'dark' || look === 'system') setAppearance(look);
      if (language) void i18n.changeLanguage(language);

      // Resume the saved session, if the server still accepts its token.
      try {
        const token = await readToken(TOKEN_KEY);
        if (token) {
          setToken(token);
          const session = await api.session();
          setSigned({ user: session.user, isAdmin: session.is_admin });
        }
      } catch (error) {
        // An expired token is dropped; an unreachable server keeps it for later.
        if (error instanceof ApiError && error.status === 401) {
          setToken(null);
          await forgetToken(TOKEN_KEY);
        }
      } finally {
        setLoading(false);
      }
    })();
  }, []);

  // Invite links: a household invite for someone signed in, an account invite for someone new.
  useEffect(() => {
    const open = (url: string | null) => {
      if (!url) return;
      const household = householdToken(url);
      if (household) setJoin(household);
      const account = accountToken(url);
      if (account) setInvite(account);
    };
    void Linking.getInitialURL().then(open);
    const subscription = Linking.addEventListener('url', ({ url }) => open(url));
    return () => subscription.remove();
  }, []);

  const signIn = useCallback(async (done: LoginResponse) => {
    setToken(done.token);
    // Not being able to keep the token only means signing in again next time.
    try {
      await saveToken(TOKEN_KEY, done.token);
    } catch {
      // Without it the person signs in again next time.
    }
    setInvite(null);
    setSigned({ user: done.user, isAdmin: done.is_admin });
  }, []);

  const signOut = useCallback(async () => {
    await api.logout().catch(() => undefined);
    try {
      await forgetToken(TOKEN_KEY);
    } catch {
      // Nothing was kept.
    }
    setToken(null);
    setSigned(null);
  }, []);

  const changeAppearance = useCallback((value: Appearance) => {
    setAppearance(value);
    void AsyncStorage.setItem(APPEARANCE_KEY, value);
  }, []);

  const changeLanguage = useCallback((code: string | null) => {
    void i18n.changeLanguage(code ?? deviceLanguage());
    void AsyncStorage.setItem(LANGUAGE_KEY, code ?? '');
  }, []);

  return (
    <SafeAreaView key={scheme} style={{ flex: 1, backgroundColor: colors.background }}>
      <StatusBar style={scheme === 'dark' ? 'light' : 'dark'} />
      {loading || !fontsReady ? (
        <ActivityIndicator style={{ flex: 1 }} />
      ) : signed ? (
        <HubProvider user={signed.user}>
          <Home
            isAdmin={signed.isAdmin}
            joinToken={join}
            onJoinDone={() => setJoin(null)}
            appearance={appearance}
            onAppearance={changeAppearance}
            onSignOut={signOut}
            onLanguage={changeLanguage}
          />
        </HubProvider>
      ) : (
        <SignIn invite={invite} onSigned={signIn} />
      )}
    </SafeAreaView>
  );
}

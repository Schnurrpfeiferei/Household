// Cooking mode: one step at a time in large text, the ingredients on demand,
// timers from the times in the text, and the screen kept on.

import { randomUUID } from 'expo-crypto';
import { activateKeepAwakeAsync, deactivateKeepAwake } from 'expo-keep-awake';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Modal, Pressable, ScrollView, Vibration, View } from 'react-native';

import { RECOGNITION_LOCALE, matchCommand, timerToStop, type Command } from '../features/voice';
import { hush, readVoicePreference, say, saveVoicePreference, useListening } from '../platform/speech';
import { clock, cookSteps, finished, highlight, ingredientNames, remaining, startTimer, type Timer } from '../features/cooking';
import { useHub } from '../data/hub';
import type { Recipe } from '../features/recipes';
import { Button, Text, colors, radius, space as gap, styles } from '../ui/kit';

const KEEP_AWAKE = 'cooking';

export function Cooking({ recipe, onClose }: { recipe: Recipe; onClose: () => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const steps = useMemo(() => cookSteps(recipe), [recipe]);
  const names = useMemo(() => ingredientNames(recipe), [recipe]);
  const [at, setAt] = useState(0);
  const [showIngredients, setShowIngredients] = useState(false);
  const [timers, setTimers] = useState<Timer[]>([]);
  const [now, setNow] = useState(Date.now());
  const [awake, setAwake] = useState(true);
  const [voice, setVoice] = useState(false);
  useEffect(() => {
    void readVoicePreference().then(setVoice);
    return hush;
  }, []);

  // The screen stays on while cooking mode is open; where the platform cannot, the person is told.
  useEffect(() => {
    let cancelled = false;
    activateKeepAwakeAsync(KEEP_AWAKE).catch(() => !cancelled && setAwake(false));
    return () => {
      cancelled = true;
      void deactivateKeepAwake(KEEP_AWAKE).catch(() => undefined);
    };
  }, []);

  // One clock for all timers; each timer holds its end moment, so a pause in the
  // background does not make it wrong.
  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 500);
    const back = () => setNow(Date.now());
    if (typeof document !== 'undefined') document.addEventListener('visibilitychange', back);
    return () => {
      clearInterval(id);
      if (typeof document !== 'undefined') document.removeEventListener('visibilitychange', back);
    };
  }, []);

  // A timer that finishes rings once.
  const [rung, setRung] = useState<string[]>([]);
  useEffect(() => {
    const done = timers.filter((x) => finished(x, now) && !rung.includes(x.id));
    if (!done.length) return;
    setRung((r) => [...r, ...done.map((x) => x.id)]);
    Vibration.vibrate([0, 500, 300, 500, 300, 500]);
  }, [now, timers, rung]);

  const begin = useCallback(
    (seconds: number) => {
      const step = steps[at];
      setTimers((all) => [...all, startTimer(randomUUID(), t('cooking-timer-label', { n: step?.number ?? 0 }), seconds, Date.now())]);
    },
    [steps, at, t],
  );

  const step = steps[at];
  const last = at >= steps.length - 1;
  const pieces = step ? highlight(step.text, names) : [];

  // Spoken commands act on the latest state, whatever was heard last.
  const latest = useRef({ at, steps, timers, pieces, begin });
  latest.current = { at, steps, timers, pieces, begin };
  const language = i18n.language;
  const heard = useCallback(
    (phrase: string) => {
      const command: Command | null = matchCommand(phrase, language);
      const now = Date.now();
      const { at: here, steps: all, timers: running, pieces: ps, begin: go } = latest.current;
      if (command === 'next') setAt(Math.min(all.length - 1, here + 1));
      else if (command === 'back') setAt(Math.max(0, here - 1));
      else if (command === 'repeat' && all[here]) say(all[here].text, RECOGNITION_LOCALE[language] ?? 'en-US');
      else if (command === 'start-timer') {
        const time = ps.find((p) => p.kind === 'time' && p.seconds);
        if (time?.seconds) go(time.seconds);
      } else if (command === 'stop-timer') {
        const stop = timerToStop(running, now);
        if (stop) setTimers((x) => x.filter((y) => y.id !== stop.id));
      }
    },
    [language],
  );
  const listening = useListening(voice, RECOGNITION_LOCALE[language] ?? 'en-US', heard);
  const switchVoice = () => {
    const next = !voice;
    setVoice(next);
    void saveVoicePreference(next);
    if (!next) hush();
  };

  return (
    <Modal visible animationType="slide" onRequestClose={onClose} accessibilityViewIsModal>
      <View style={{ flex: 1, backgroundColor: colors.background, padding: gap.s4, gap: gap.s4 }}>
        <View style={[styles.row, { justifyContent: 'space-between' }]}>
          <Text accessibilityRole="header" style={styles.heading}>{recipe.title}</Text>
          <Button small outline label={t('cooking-close')} onPress={onClose} />
        </View>
        <View style={styles.row}>
          <Button small outline label={voice ? t('cooking-voice-on') : t('cooking-voice-off')} a11y={t('cooking-voice-switch')} onPress={switchVoice} />
        </View>
        {voice ? (
          <Text accessibilityRole="alert" style={styles.note}>
            {t(`cooking-voice-${listening === 'off' ? 'starting' : listening}`)}
          </Text>
        ) : null}
        {!awake ? <Text accessibilityRole="alert" style={styles.note}>{t('cooking-awake-failed')}</Text> : null}
        {!step ? (
          <Text style={styles.note}>{t('cooking-no-steps')}</Text>
        ) : (
          <ScrollView contentContainerStyle={{ gap: gap.s4 }}>
            <Text accessibilityLiveRegion="polite" style={styles.meta}>
              {t('cooking-progress', { n: at + 1, total: steps.length })}
              {step.section ? ` · ${step.section}` : ''}
            </Text>
            <Text style={{ fontSize: 28, lineHeight: 40 }}>
              {pieces.map((p, i) => (
                <Text
                  key={i}
                  style={{
                    fontSize: 28,
                    lineHeight: 40,
                    fontWeight: p.kind === 'plain' ? undefined : '700',
                    textDecorationLine: p.kind === 'time' ? 'underline' : undefined,
                    color: p.kind === 'plain' ? colors.text : p.kind === 'time' ? colors.text : colors.muted,
                  }}
                >
                  {p.text}
                </Text>
              ))}
            </Text>
            {pieces.filter((p) => p.kind === 'time').length ? (
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                {pieces
                  .filter((p) => p.kind === 'time' && p.seconds)
                  .map((p, i) => (
                    <Button key={i} outline label={t('cooking-timer-start', { time: clock(p.seconds ?? 0) })} a11y={t('cooking-timer-start-named', { text: p.text.trim(), time: clock(p.seconds ?? 0) })} onPress={() => begin(p.seconds ?? 0)} />
                  ))}
              </View>
            ) : null}
            <Button small outline label={showIngredients ? t('cooking-ingredients-hide') : t('cooking-ingredients-show')} onPress={() => setShowIngredients((x) => !x)} />
            {showIngredients ? (
              <View style={{ gap: gap.s2 }}>
                {recipe.ingredient_groups.flatMap((g, gi) =>
                  g.ingredients.map((i, ii) => (
                    <Text key={`${gi}-${ii}`}>{[i.amount || null, i.unit ? t(`unit-${i.unit}`) : null, i.name].filter(Boolean).join(' ')}</Text>
                  )),
                )}
              </View>
            ) : null}
          </ScrollView>
        )}
        {timers.length ? (
          <View style={{ gap: gap.s2 }}>
            <Text accessibilityRole="header" style={styles.label}>{t('cooking-timers')}</Text>
            {timers.map((x) => {
              const left = remaining(x, now);
              const done = left === 0;
              return (
                <View
                  key={x.id}
                  accessibilityLiveRegion={done ? 'assertive' : 'none'}
                  style={[styles.row, { justifyContent: 'space-between', padding: gap.s3, borderRadius: radius.small, borderWidth: done ? 3 : 1, borderColor: done ? colors.danger : colors.border }]}
                >
                  <Text style={{ fontWeight: '700' }}>{done ? t('cooking-timer-done', { label: x.label }) : `${x.label} · ${clock(left)}`}</Text>
                  <Button small outline label={done ? t('cooking-timer-dismiss') : t('cooking-timer-remove')} a11y={t(done ? 'cooking-timer-dismiss-named' : 'cooking-timer-remove-named', { label: x.label })} onPress={() => setTimers((all) => all.filter((y) => y.id !== x.id))} />
                </View>
              );
            })}
          </View>
        ) : null}
        <View style={{ flexDirection: 'row', gap: gap.s3 }}>
          <Pressable
            accessibilityRole="button"
            accessibilityState={{ disabled: at === 0 }}
            disabled={at === 0}
            onPress={() => setAt(at - 1)}
            style={({ pressed }) => ({ flex: 1, minHeight: 80, borderRadius: radius.large, borderWidth: 2, borderColor: colors.control, alignItems: 'center', justifyContent: 'center', opacity: at === 0 ? 0.4 : 1, transform: [{ scale: pressed ? 0.97 : 1 }] })}
          >
            <Text style={{ fontSize: 22, fontWeight: '700' }}>{t('cooking-previous')}</Text>
          </Pressable>
          <Pressable
            accessibilityRole="button"
            onPress={() => {
              if (!last) return setAt(at + 1);
              // Cooked to the end: that counts for cooking quests (#252).
              void hub.rewards.cooked(recipe.id).then(() => hub.changed());
              onClose();
            }}
            style={({ pressed }) => ({ flex: 2, minHeight: 80, borderRadius: radius.large, backgroundColor: colors.inverse, alignItems: 'center', justifyContent: 'center', transform: [{ scale: pressed ? 0.97 : 1 }] })}
          >
            <Text style={{ fontSize: 22, fontWeight: '700', color: colors['on-inverse'] }}>{last ? t('cooking-finish') : t('cooking-next')}</Text>
          </Pressable>
        </View>
      </View>
    </Modal>
  );
}

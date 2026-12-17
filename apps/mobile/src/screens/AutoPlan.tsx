// The auto planner: three steps (goals, skips, result) that fill the empty
// slots of the shown plan. The planning itself is in features/autoplan.ts.

import { randomUUID } from 'expo-crypto';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { MAX_WEEKS, autoPlan, candidatesOf, planDays, slotKey, wholeNumber, type Goals, type Skips } from '../features/autoplan';
import { MAX_SERVINGS, SLOTS } from '../features/meals';
import { formatDay } from '../features/text';
import { rowId, sameSpace, type Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { Dialog } from '../ui/parts';

const DIETS = ['vegetarian', 'vegan', 'gluten_free', 'dairy_free', 'nut_free'];

interface Draft {
  step: 1 | 2 | 3;
  calories: string;
  diet: string;
  minutes: string;
  weeks: string;
  servings: string;
  mode: 'keep' | 'replace';
  skips: Skips;
}

export function AutoPlanDialog({ space, planRow, start, onClose }: { space: Space; planRow: string; start: string; onClose: (done: string | null, shop?: boolean) => void }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [draft, setDraft] = useState<Draft>({ step: 1, calories: '', diet: '', minutes: '', weeks: '1', servings: '2', mode: 'keep', skips: { days: [], meals: [], servings: {} } });
  const [error, setError] = useState<string | null>(null);

  const goals = (): Goals | null => {
    const calories = wholeNumber(draft.calories, 500, 10_000);
    const minutes = wholeNumber(draft.minutes, 1, 10_000);
    const weeks = wholeNumber(draft.weeks, 1, MAX_WEEKS);
    const servings = wholeNumber(draft.servings, 1, MAX_SERVINGS);
    if (calories === undefined || minutes === undefined || weeks == null || servings == null) return null;
    return { calories, maxMinutes: minutes, weeks, servings, diet: draft.diet || null, mode: draft.mode };
  };
  const g = goals();
  const candidates = useMemo(
    () =>
      candidatesOf(
        hub.recipes
          .entries()
          .filter((e) => sameSpace(e.data.space, space))
          .map((e) => ({ id: rowId(e.target), recipe: e.data })),
      ),
    [hub.recipes, space],
  );
  const rows = hub.meals.rows(planRow, false);
  const result = draft.step === 3 && g ? autoPlan(candidates, rows, start, g, draft.skips) : null;
  const days = g ? planDays(start, g.weeks) : [];

  const next = () => {
    if (!g) return setError(t('autoplan-error-goals'));
    setError(null);
    setDraft({ ...draft, step: (draft.step + 1) as 2 | 3 });
  };
  const toggle = (list: string[], value: string) => (list.includes(value) ? list.filter((v) => v !== value) : [...list, value]);

  const apply = () => {
    if (!result) return;
    const placed = hub.meals.applyAuto(space, planRow, result, randomUUID);
    hub.save();
    onClose(t('autoplan-done', { count: placed, left: result.unfilled.length }));
  };

  /** One tap: fill the week with the goals as they are, then put it on the shopping list. */
  const fillAndShop = () => {
    if (!g) return setError(t('autoplan-error-goals'));
    const quick = autoPlan(candidates, rows, start, g, draft.skips);
    if (quick.place.length === 0 && quick.clear.length === 0) return setError(t('autoplan-nothing'));
    const placed = hub.meals.applyAuto(space, planRow, quick, randomUUID);
    hub.save();
    onClose(t('autoplan-done', { count: placed, left: quick.unfilled.length }), true);
  };

  return (
    <Dialog
      visible
      title={t('autoplan-title', { step: draft.step })}
      error={error}
      onClose={() => onClose(null)}
      footer={
        // Back on the left, the step's main action on the right; the sheet's close button cancels (#308).
        <View style={{ flexDirection: 'row', gap: gap.s2 }}>
          {draft.step > 1 ? (
            <View style={{ flex: 1 }}>
              <Button outline label={t('autoplan-back')} onPress={() => setDraft({ ...draft, step: (draft.step - 1) as 1 | 2 })} />
            </View>
          ) : null}
          <View style={{ flex: 2 }}>
            {draft.step < 3 ? (
              <Button outline={draft.step === 1} primary={draft.step !== 1} label={t('autoplan-next')} onPress={next} />
            ) : (
              <Button primary disabled={!result || (result.place.length === 0 && result.clear.length === 0)} label={t('autoplan-apply')} onPress={apply} />
            )}
          </View>
        </View>
      }
    >
      {draft.step === 1 ? (
        <>
          <Button primary label={t('autoplan-fill-and-shop')} onPress={fillAndShop} />
          <Text style={styles.note}>{t('autoplan-goals-note')}</Text>
          <Field label={t('autoplan-calories')} value={draft.calories} keyboardType="number-pad" onChangeText={(calories) => setDraft({ ...draft, calories })} />
          <Choice label={t('autoplan-diet')} value={draft.diet} options={[{ value: '', label: t('autoplan-any') }, ...DIETS.map((d) => ({ value: d, label: t(`tag-${d}`) }))]} onChange={(diet) => setDraft({ ...draft, diet })} />
          <Field label={t('autoplan-minutes')} value={draft.minutes} keyboardType="number-pad" onChangeText={(minutes) => setDraft({ ...draft, minutes })} />
          <Choice label={t('autoplan-weeks')} value={draft.weeks} options={Array.from({ length: MAX_WEEKS }, (_, i) => ({ value: String(i + 1), label: String(i + 1) }))} onChange={(weeks) => setDraft({ ...draft, weeks })} />
          <Field label={t('autoplan-servings')} value={draft.servings} keyboardType="number-pad" onChangeText={(servings) => setDraft({ ...draft, servings })} />
          <Choice label={t('autoplan-mode')} value={draft.mode} options={[{ value: 'keep', label: t('autoplan-keep') }, { value: 'replace', label: t('autoplan-replace') }]} onChange={(mode) => setDraft({ ...draft, mode: mode as 'keep' | 'replace' })} />
        </>
      ) : null}
      {draft.step === 2 ? (
        <>
          <Text style={styles.note}>{t('autoplan-skips-note')}</Text>
          {days.map((day) => (
            <View key={day} style={{ gap: gap.s2 }}>
              <Text style={styles.label}>{formatDay(day, i18n.language)}</Text>
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                <Button small outline={!draft.skips.days.includes(day)} label={draft.skips.days.includes(day) ? t('autoplan-day-skipped') : t('autoplan-skip-day')} a11y={t('autoplan-skip-day-named', { day: formatDay(day, i18n.language) })} onPress={() => setDraft({ ...draft, skips: { ...draft.skips, days: toggle(draft.skips.days, day) } })} />
                {SLOTS.map((slot) => (
                  <Button key={slot} small outline={!draft.skips.meals.includes(slotKey(day, slot))} label={t(`plan-slot-${slot}`)} a11y={t('autoplan-skip-meal-named', { day: formatDay(day, i18n.language), slot: t(`plan-slot-${slot}`) })} onPress={() => setDraft({ ...draft, skips: { ...draft.skips, meals: toggle(draft.skips.meals, slotKey(day, slot)) } })} />
                ))}
              </View>
              <Field
                label={t('autoplan-day-servings')}
                value={String(draft.skips.servings[day] ?? draft.servings)}
                keyboardType="number-pad"
                onChangeText={(text) => {
                  const n = wholeNumber(text, 1, MAX_SERVINGS);
                  const servings = { ...draft.skips.servings };
                  if (typeof n === 'number') servings[day] = n;
                  setDraft({ ...draft, skips: { ...draft.skips, servings } });
                }}
              />
            </View>
          ))}
        </>
      ) : null}
      {draft.step === 3 && result ? (
        <>
          <Text accessibilityLiveRegion="polite" style={styles.name}>{t('autoplan-result', { count: result.place.length, empty: result.unfilled.length })}</Text>
          {result.clear.length > 0 ? <Text style={styles.note}>{t('autoplan-clears', { count: result.clear.length })}</Text> : null}
          {result.skipped.map((s) => (
            <Text key={s.recipe} style={styles.meta}>{t(`autoplan-skipped-${s.reason}`, { title: s.title })}</Text>
          ))}
          {result.unfilled.map((u) => (
            <Text key={`${u.day}${u.slot}`} style={styles.meta}>
              {t(`autoplan-empty-${u.reason}`, { day: formatDay(u.day, i18n.language), slot: t(`plan-slot-${u.slot}`) })}
            </Text>
          ))}
        </>
      ) : null}
    </Dialog>
  );
}

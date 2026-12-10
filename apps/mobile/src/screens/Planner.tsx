// The meal planner: a week of slots filled with recipes, and a range of days
// that can go on a shopping list.

import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request } from '../api/client';
import { useHub } from '../data/hub';
import { SLOTS, addRange, dayCalories, inRange, rangeOf, weekDays, weekStart, type MealRow, type RangeKind, type Refusal } from '../features/meals';
import { formatDay, plusDays, today } from '../features/text';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';
import { AutoPlanDialog } from './AutoPlan';

const refusalKeys: Record<Refusal, string> = {
  name: 'error-plan-name',
  day: 'error-plan-day',
  slot: 'error-plan-slot',
  servings: 'error-plan-servings',
  recipe: 'error-plan-recipe',
  plan: 'error-plan-plan',
  prep: 'error-plan-prep',
};

interface MealDraft {
  row: string | null;
  day: string;
  slot: string;
  recipe: string;
  servings: string;
  /** Set when planning leftovers: the row of the cooking meal. */
  of: string | null;
  /** The recipe cannot change: the meal is part of a meal prep. */
  locked: boolean;
}

export function PlannerScreen({ space, initialRecipe }: { space: Space; initialRecipe?: string }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const { mealPlans: plans, meals } = hub;
  const [chosen, setChosen] = useState<string | null>(null);
  const [week, setWeek] = useState(weekStart(today()));
  const [meal, setMeal] = useState<MealDraft | null>(null);
  const [plan, setPlan] = useState<{ row: string | null; name: string } | null>(null);
  const [asking, setAsking] = useState(false);
  const [auto, setAuto] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const [shopping, setShopping] = useState<{ kind: RangeKind; from: string; to: string; list: string } | null>(null);

  const all = plans.inSpace(space);
  const current = all.find((p) => p.id === chosen) ?? all[0] ?? null;
  const recipes = meals.recipesFor(space);
  const rows = current ? meals.rows(current.id, hub.offline) : [];

  // A space always has a plan to put meals in; the first one is made here.
  useEffect(() => {
    if (all.length === 0 && plans.add(space, t('plan-default-name'), randomUUID()) === null) hub.save();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [all.length, space.kind === 'household' ? space.id : 0]);

  // Opened from a recipe's Plan button: the meal form opens with that recipe for today.
  const [offered, setOffered] = useState(false);
  useEffect(() => {
    if (offered || !initialRecipe || !current || !recipes.some((r) => r.id === initialRecipe)) return;
    setOffered(true);
    setMeal({ row: null, day: today(), slot: 'midday', recipe: initialRecipe, servings: '2', of: null, locked: false });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [initialRecipe, current?.id, recipes.length]);

  const lists = hub.shoppingLists.inSpace(space);
  const openShopping = () => {
    setReport(null);
    setError(null);
    setShopping({ kind: 'week', from: today(), to: plusDays(today(), 2), list: lists[0]?.id ?? '' });
  };

  useDock({
    onAdd: () => (current ? openMeal(today(), 'midday') : setPlan({ row: null, name: '' })),
    addLabel: current ? t('plan-add-meal') : t('plan-add-plan'),
    actions: current
      ? [
          { key: 'auto', label: t('plan-auto'), icon: 'idea', primary: true, onPress: () => { setReport(null); setAuto(true); } },
          { key: 'shop', label: t('plan-to-shopping'), icon: 'cart', onPress: openShopping },
        ]
      : undefined,
  });

  /** Puts this week on the shopping list after an auto plan: a list is made if there is none, and the new meals are sent first. */
  const shopWeek = async (done: string) => {
    setReport(done);
    if (!current) return;
    if (lists.length === 0) hub.shoppingLists.add(space, t('add-default-list'), randomUUID());
    await hub.syncAll();
    const list = hub.shoppingLists.inSpace(space)[0];
    const planTarget = plans.target(current.id);
    const listTarget = list ? hub.shoppingLists.target(list.id) : null;
    const weekRange = { from: week, to: plusDays(week, 6) };
    const result = await addRange(
      {
        plan: planTarget && 'server' in planTarget ? planTarget.server : null,
        list: listTarget && 'server' in listTarget ? listTarget.server : null,
        range: weekRange,
        meals: inRange(meals.rows(current.id, hub.offline), weekRange).length,
        offline: hub.offline,
        language: i18n.language,
      },
      (path, body) => request<{ added: number; merged: number; skipped?: string[] }>('POST', path, body),
    );
    if (typeof result === 'string') return setReport(`${done} ${t(`plan-shopping-${result}`)}`);
    setReport(`${done} ${t('shopping-recipe-done', { added: result.added, merged: result.merged })}`);
    hub.save();
  };

  function openMeal(day: string, slot: string) {
    if (recipes.length === 0) return setReport(t('plan-no-recipes'));
    setReport(null);
    setMeal({ row: null, day, slot, recipe: recipes[0].id, servings: '2', of: null, locked: false });
  }

  const close = () => {
    setMeal(null);
    setPlan(null);
    setError(null);
  };

  const saveMeal = () => {
    if (!meal || !current) return;
    const servings = Number(meal.servings);
    let refusal: Refusal | null;
    if (meal.of !== null) refusal = meals.addLeftover(meal.of, meal.day, meal.slot, servings, randomUUID());
    else if (meal.row === null) refusal = meals.add(space, current.id, meal.day, meal.slot, meal.recipe, servings, randomUUID());
    else {
      const target = meals.target(meal.row);
      refusal = target ? meals.edit(target, { day: meal.day, slot: meal.slot, recipeRow: meal.recipe, servings }) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const savePlan = () => {
    if (!plan) return;
    let refusal: Refusal | null;
    if (plan.row === null) refusal = plans.add(space, plan.name, randomUUID());
    else {
      const target = plans.target(plan.row);
      refusal = target ? plans.rename(target, plan.name) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const range = shopping && current ? rangeOf(shopping.kind, today(), week, rows, { from: shopping.from, to: shopping.to }) : null;
  const planned = range ? inRange(rows, range) : []; // leftovers are bought with their cooking meal

  const send = async () => {
    if (!shopping || !current) return;
    const planTarget = plans.target(current.id);
    const listTarget = hub.shoppingLists.target(shopping.list);
    const result = await addRange(
      {
        plan: planTarget && 'server' in planTarget ? planTarget.server : null,
        list: listTarget && 'server' in listTarget ? listTarget.server : null,
        range,
        meals: planned.length,
        offline: hub.offline,
        language: i18n.language,
      },
      (path, body) => request<{ added: number; merged: number; skipped?: string[] }>('POST', path, body),
    );
    if (typeof result === 'string') return setError(t(`plan-shopping-${result}`));
    setShopping(null);
    setError(null);
    setReport(
      t('shopping-recipe-done', { added: result.added, merged: result.merged }) +
        (result.skipped.length ? ` ${t('shopping-recipe-skipped', { names: result.skipped.join(', ') })}` : ''),
    );
    hub.save();
  };

  const mealLine = (m: MealRow) => (
    <View key={m.id} style={{ gap: gap.s2 }}>
      <Text style={styles.name}>{t('plan-meal-line', { title: m.title, count: m.servings })}</Text>
      {m.leftoverOf ? <Text style={styles.meta}>{t('plan-leftover-note')}</Text> : null}
      {m.leftoverServings > 0 ? <Text style={styles.meta}>{t('plan-batch', { count: m.servings + m.leftoverServings })}</Text> : null}
      {m.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
      <View style={styles.row}>
        <Button small label={t('plan-change')} a11y={t('plan-change-named', { title: m.title })} onPress={() => setMeal({ row: m.id, day: m.day, slot: m.slot, recipe: m.recipe, servings: String(m.servings), of: null, locked: m.leftoverOf !== null || m.leftoverServings > 0 })} />
        {m.leftoverOf === null ? (
          <Button small label={t('plan-leftover-add')} a11y={t('plan-leftover-add-named', { title: m.title })} onPress={() => setMeal({ row: null, day: plusDays(m.day, 1), slot: m.slot, recipe: m.recipe, servings: String(m.servings), of: m.id, locked: true })} />
        ) : null}
        {m.leftoverServings > 0 ? (
          <Button
            small
            label={t('plan-prep-end')}
            a11y={t('plan-prep-end-named', { title: m.title })}
            onPress={() => {
              meals.endPrep(m.id);
              hub.save();
            }}
          />
        ) : null}
        <Button
          small
          label={t('plan-remove')}
          a11y={t('plan-remove-named', { title: m.title })}
          onPress={() => {
            const target = meals.target(m.id);
            if (target) {
              meals.remove(target);
              hub.save();
            }
          }}
        />
      </View>
    </View>
  );

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      <Dialog visible={meal !== null} title={meal?.of ? t('plan-leftover-add') : meal?.row === null ? t('plan-add-meal') : t('plan-change')} error={error} onClose={close}>
        {meal ? (
          <>
            <Field label={t('plan-field-day')} value={meal.day} autoCapitalize="none" onChangeText={(day) => setMeal({ ...meal, day })} />
            <Choice label={t('plan-field-slot')} value={meal.slot} options={SLOTS.map((s) => ({ value: s, label: t(`plan-slot-${s}`) }))} onChange={(slot) => setMeal({ ...meal, slot })} />
            {meal.locked ? (
              <Text style={styles.note}>{t('plan-recipe-locked', { title: recipes.find((r) => r.id === meal.recipe)?.title ?? '' })}</Text>
            ) : (
              <Choice label={t('plan-field-recipe')} value={meal.recipe} options={recipes.map((r) => ({ value: r.id, label: r.title }))} onChange={(recipe) => setMeal({ ...meal, recipe })} />
            )}
            <Field label={t('plan-field-servings')} value={meal.servings} keyboardType="number-pad" onChangeText={(servings) => setMeal({ ...meal, servings })} />
            <View style={styles.row}>
              <Button primary label={meal.row === null ? t('plan-add') : t('plan-save')} onPress={saveMeal} />
              <Button outline label={t('plan-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={plan !== null} title={plan?.row === null ? t('plan-add-plan') : t('plan-rename')} error={error} onClose={close}>
        {plan ? (
          <>
            <Field label={t('plan-field-name')} value={plan.name} onChangeText={(name) => setPlan({ ...plan, name })} />
            <View style={styles.row}>
              <Button primary label={plan.row === null ? t('plan-add') : t('plan-save')} onPress={savePlan} />
              <Button outline label={t('plan-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      {auto && current ? (
        <AutoPlanDialog
          space={space}
          planRow={current.id}
          start={week}
          onClose={(done, shop) => {
            setAuto(false);
            if (done && shop) void shopWeek(done);
            else if (done) setReport(done);
          }}
        />
      ) : null}
      <Confirm
        visible={asking}
        title={t('plan-delete-title', { name: current?.name ?? '' })}
        note={t('plan-delete-note')}
        confirm={t('plan-delete')}
        cancel={t('plan-cancel')}
        onConfirm={() => {
          const target = current ? plans.target(current.id) : null;
          if (target) plans.remove(target);
          setAsking(false);
          setChosen(null);
          hub.save();
        }}
        onClose={() => setAsking(false)}
      />
      <Dialog visible={shopping !== null} title={t('plan-shopping-heading')} error={error} onClose={() => { setShopping(null); setError(null); }}>
        {shopping ? (
          <>
            <Choice
              label={t('plan-shopping-range')}
              value={shopping.kind}
              options={(['next2', 'next3', 'week', 'plan', 'custom'] as RangeKind[]).map((k) => ({ value: k, label: t(`plan-range-${k}`) }))}
              onChange={(kind) => setShopping({ ...shopping, kind })}
            />
            {shopping.kind === 'custom' ? (
              <>
                <Field label={t('plan-range-from')} value={shopping.from} autoCapitalize="none" onChangeText={(from) => setShopping({ ...shopping, from })} />
                <Field label={t('plan-range-to')} value={shopping.to} autoCapitalize="none" onChangeText={(to) => setShopping({ ...shopping, to })} />
              </>
            ) : null}
            <Text accessibilityLiveRegion="polite" style={styles.note}>
              {range ? t('plan-shopping-preview', { count: planned.length, from: formatDay(range.from, i18n.language), to: formatDay(range.to, i18n.language) }) : t('plan-shopping-bad-range')}
            </Text>
            {lists.length > 0 ? (
              <Choice label={t('shopping-recipe-list')} value={shopping.list} options={lists.map((l) => ({ value: l.id, label: l.name }))} onChange={(list) => setShopping({ ...shopping, list })} />
            ) : (
              <Text style={styles.note}>{t('shopping-recipe-no-list')}</Text>
            )}
            <View style={styles.row}>
              <Button primary disabled={planned.length === 0 || lists.length === 0} label={t('shopping-recipe-add')} onPress={() => void send()} />
              <Button outline label={t('plan-cancel')} onPress={() => { setShopping(null); setError(null); }} />
            </View>
          </>
        ) : null}
      </Dialog>

      {all.length === 0 ? (
        <EmptyCard title={t('plan-empty-title')} note={t('plan-empty-note')} />
      ) : (
        <>
          <Choice label={t('plan-choose')} value={current?.id ?? ''} options={all.map((p) => ({ value: p.id, label: p.name }))} onChange={setChosen} />
          <View style={[styles.row, { flexWrap: 'wrap' }]}>
            <Button small outline label={t('plan-add-plan')} onPress={() => setPlan({ row: null, name: '' })} />
            {current ? <Button small outline label={t('plan-rename')} a11y={t('plan-rename-named', { name: current.name })} onPress={() => setPlan({ row: current.id, name: current.name })} /> : null}
            {current ? <Button small outline label={t('plan-delete')} a11y={t('plan-delete-named', { name: current.name })} onPress={() => setAsking(true)} /> : null}
          </View>
          {report ? <Text accessibilityRole="alert" style={styles.note}>{report}</Text> : null}
          <View style={[styles.row, { flexWrap: 'wrap' }]}>
            <Button small outline label={t('plan-week-previous')} onPress={() => setWeek(plusDays(week, -7))} />
            <Button small outline label={t('plan-week-this')} onPress={() => setWeek(weekStart(today()))} />
            <Button small outline label={t('plan-week-next')} onPress={() => setWeek(plusDays(week, 7))} />
          </View>
          <Text accessibilityRole="header" style={styles.label}>
            {t('plan-week-range', { from: formatDay(week, i18n.language), to: formatDay(plusDays(week, 6), i18n.language) })}
          </Text>
          {weekDays(week).map((day) => {
            const dayRows = rows.filter((r) => r.day === day);
            const kcal = dayCalories(dayRows);
            return (
              <View key={day} style={{ gap: gap.s2 }}>
                <Text accessibilityRole="header" style={styles.subheading}>{formatDay(day, i18n.language)}</Text>
                {kcal ? (
                  <Text style={styles.meta}>
                    {kcal.incomplete ? t('plan-calories-incomplete', { kcal: kcal.kcal }) : t('plan-calories', { kcal: kcal.kcal })}
                  </Text>
                ) : null}
                <RowsCard>
                  {SLOTS.map((slot) => (
                    <View key={slot} style={{ gap: gap.s2 }}>
                      <Text style={styles.label}>{t(`plan-slot-${slot}`)}</Text>
                      {dayRows.filter((r) => r.slot === slot).map(mealLine)}
                      <Button small outline label={t('plan-add-meal')} a11y={t('plan-add-meal-named', { day: formatDay(day, i18n.language), slot: t(`plan-slot-${slot}`) })} onPress={() => openMeal(day, slot)} />
                    </View>
                  ))}
                </RowsCard>
              </View>
            );
          })}
        </>
      )}
    </View>
  );
}

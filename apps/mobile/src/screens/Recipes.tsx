import { randomUUID } from 'expo-crypto';
import type { TFunction } from 'i18next';
import * as ImagePicker from 'expo-image-picker';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Platform, View } from 'react-native';

import { useHub } from '../data/hub';
import { defaultSystem, showGroups, unitsFor, type UnitSystem } from '../features/scaling';
import {
  MAX_GROUPS,
  MEALS,
  NUTRITION_KEYS,
  TAG_GROUPS,
  addGroup,
  formatAmount,
  hasSections,
  moveGroup,
  parseAmount,
  removeGroup,
  renameGroup,
  stepStarts,
  type Recipe,
  type RecipeFields,
  type Refusal,
  type Sort,
} from '../features/recipes';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, colors, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { exportFile, parseFile, plan, type ExportFormat } from '../features/recipeFiles';
import { Cooking } from './Cooking';
import { api, request, type ImportStep } from '../api/client';
import {
  failureKey,
  isVideoLink,
  notes as importNotes,
  photoProblem,
  runImport,
  stepKey,
  textProblem,
  waitForImport,
  webAddress,
  type ImportNotes,
  type ImportOutcome,
  type ImportSource,
} from '../features/recipeImport';
import { describe } from '../api/errors';
import { isEmpty as noAddition, messageProblem, withAddition, type RecipeAddition } from '../features/recipeComplete';
import { addRecipe } from '../features/shopping';
import { clearLink, sourceOfLink, useSharedLink } from '../features/sharedLink';
import { pickText, saveText } from '../platform/files';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

const refusalKeys: Record<Refusal, string> = {
  title: 'error-recipe-title',
  'too-long': 'error-recipe-long',
  number: 'error-recipe-number',
  amount: 'error-recipe-amount',
  unit: 'error-recipe-unit',
  tag: 'error-recipe-tag',
  'too-many': 'error-recipe-many',
  nutrition: 'error-recipe-nutrition',
};

/** What the form holds while a recipe is written: every number is text until it is saved. */
interface Draft {
  row: string | null;
  title: string;
  description: string;
  servings: string;
  prep: string;
  cook: string;
  source: string;
  tags: string[];
  nutrition: Record<string, string>;
  /** The nutrition values are an AI's estimate (they came from an import). */
  nutritionEstimated: boolean;
  ingredients: { name: string | null; rows: { name: string; amount: string; unit: string; note: string }[] }[];
  steps: { name: string | null; rows: string[] }[];
  /** Set while an imported recipe is being reviewed: what to look at before saving. */
  imported?: ImportNotes;
}

const blank: Draft = {
  row: null,
  title: '',
  description: '',
  servings: '',
  prep: '',
  cook: '',
  source: '',
  tags: [],
  nutrition: {},
  nutritionEstimated: false,
  ingredients: [{ name: null, rows: [{ name: '', amount: '', unit: '', note: '' }] }],
  steps: [{ name: null, rows: [''] }],
};

const text = (n: number | null | undefined) => (n == null ? '' : String(n));

function toDraft(row: string | null, r: RecipeFields): Draft {
  return {
    row,
    title: r.title,
    description: r.description ?? '',
    servings: text(r.servings),
    prep: text(r.prep_minutes),
    cook: text(r.cook_minutes),
    source: r.source ?? '',
    tags: r.tags,
    nutrition: Object.fromEntries(NUTRITION_KEYS.map((k) => [k, text(r.nutrition?.[k])])),
    nutritionEstimated: !!r.nutrition?.estimated,
    ingredients: r.ingredient_groups.map((g) => ({
      name: g.name ?? null,
      rows: g.ingredients.map((i) => ({ name: i.name, amount: i.amount == null ? '' : formatAmount(i.amount), unit: i.unit ?? '', note: i.note ?? '' })),
    })),
    steps: r.step_groups.map((g) => ({ name: g.name ?? null, rows: g.steps })),
  };
}

/** The fields of a draft, or what is wrong with a number typed in it. */
function toFields(d: Draft): RecipeFields | Refusal {
  const whole = (s: string): number | null | 'bad' => {
    const t = s.trim();
    if (!t) return null;
    return /^\d+$/.test(t) ? Number(t) : 'bad';
  };
  const [servings, prep_minutes, cook_minutes] = [whole(d.servings), whole(d.prep), whole(d.cook)];
  if ([servings, prep_minutes, cook_minutes].includes('bad')) return 'number';
  const nutrition: Record<string, number | boolean | null> = {};
  for (const k of NUTRITION_KEYS) {
    const t = (d.nutrition[k] ?? '').trim();
    if (!t) nutrition[k] = null;
    else if (/^\d+(\.\d+)?$/.test(t)) nutrition[k] = Number(t);
    else return 'nutrition';
  }
  if (d.nutritionEstimated && NUTRITION_KEYS.some((k) => nutrition[k] !== null)) nutrition.estimated = true;
  const ingredient_groups = [];
  for (const g of d.ingredients) {
    const ingredients = [];
    for (const r of g.rows) {
      const parsed = parseAmount(r.amount);
      if ('invalid' in parsed) return 'amount';
      ingredients.push({ name: r.name, amount: parsed.amount, unit: r.unit || null, note: r.note });
    }
    ingredient_groups.push({ name: g.name, ingredients });
  }
  return {
    title: d.title,
    description: d.description,
    servings: servings as number | null,
    prep_minutes: prep_minutes as number | null,
    cook_minutes: cook_minutes as number | null,
    ingredient_groups,
    step_groups: d.steps.map((g) => ({ name: g.name, steps: g.rows })),
    tags: d.tags,
    nutrition,
    source: d.source,
  };
}

const minutes = (r: Recipe, t: TFunction) => {
  const parts = [];
  if (r.prep_minutes != null) parts.push(t('recipes-prep', { count: r.prep_minutes }));
  if (r.cook_minutes != null) parts.push(t('recipes-cook', { count: r.cook_minutes }));
  return parts.join(' · ');
};

export function RecipesScreen({ space }: { space: Space }) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const recipes = hub.recipes;
  const [draft, setDraft] = useState<Draft | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [asking, setAsking] = useState<string | null>(null);
  const [tags, setTags] = useState<string[]>([]);
  const [sort, setSort] = useState<Sort>('newest');
  const [error, setError] = useState<string | null>(null);
  // The servings the open recipe is shown for; the saved recipe does not change.
  const [shownServings, setShownServings] = useState<{ row: string; count: number } | null>(null);
  // Taking recipes out and bringing them in.
  const [exporting, setExporting] = useState<{ row: string | null } | null>(null);
  const [format, setFormat] = useState<ExportFormat>('json');
  const [listing, setListing] = useState<{ row: string; list: string } | null>(null);
  const [cooking, setCooking] = useState<string | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const [ai, setAi] = useState<{ message: string; busy: boolean; error: string | null; added: RecipeAddition | null; fields: RecipeFields | null } | null>(null);
  const [web, setWeb] = useState<{ kind: ImportSource; url: string; text: string; step: ImportStep | null; error: string | null } | null>(null);
  // A link that was shared to the app opens the import with it filled in.
  const sharedLink = useSharedLink();
  useEffect(() => {
    if (!sharedLink) return;
    setWeb({ kind: sourceOfLink(sharedLink), url: sharedLink, text: '', step: null, error: null });
    setDraft(null);
    clearLink();
  }, [sharedLink]);
  const system = (hub.profile.unit_system as UnitSystem | null | undefined) ?? defaultSystem(hub.formatLocale);

  const startAdd = () => {
    setError(null);
    setDraft(blank);
  };
  const base = recipes.rows(space, { search: '', meal: null, tags, sort }, false);
  const { search, filter } = useDock({
    onAdd: draft || open ? undefined : startAdd,
    searchLabel: t('recipes-search'),
    addLabel: t('recipes-add'),
    filterLabel: t('recipes-meals'),
    filters: [
      { value: 'all', label: `${t('recipes-meal-all')} (${base.counts.all})` },
      ...MEALS.map((m) => ({ value: m, label: `${t(`tag-${m}`)} (${base.counts[m] ?? 0})` })),
    ],
  });
  const meal = filter && filter !== 'all' ? filter : null;
  const { rows, counts, total } = recipes.rows(space, { search, meal, tags, sort }, hub.offline);
  const tagsInUse = [...new Set(recipes.rows(space, { search: '', meal: null, tags: [], sort }, false).rows.flatMap((r) => r.recipe.tags))]
    .filter((x) => !MEALS.includes(x));
  void counts;

  const save = (merged?: RecipeFields) => {
    if (!draft) return;
    const fields = merged ?? toFields(draft);
    if (typeof fields === 'string') return setError(t(refusalKeys[fields]));
    let refusal: Refusal | null = null;
    if (draft.row === null) refusal = recipes.add(space, fields, randomUUID(), Date.now());
    else {
      const target = recipes.target(draft.row);
      if (target) refusal = recipes.edit(target, fields);
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    setDraft(null);
    setAi(null);
    setError(null);
    hub.save();
  };

  /** Asks the AI for the missing part of the recipe being edited. Nothing changes until the person saves. */
  const askAi = async () => {
    if (!draft || !ai) return;
    const problem = messageProblem(ai.message);
    if (problem) return setAi({ ...ai, error: t(`recipes-complete-message-${problem === 'empty' ? 'empty' : 'long'}`) });
    if (hub.offline) return setAi({ ...ai, error: t('recipes-complete-offline') });
    const fields = toFields(draft);
    if (typeof fields === 'string') return setAi({ ...ai, error: t(refusalKeys[fields]) });
    setAi({ ...ai, busy: true, error: null, added: null });
    try {
      const added = await api.completeRecipe(fields, ai.message.trim(), i18n.language);
      setAi((a) => a && { ...a, busy: false, fields, added, error: noAddition(added) ? t('recipes-complete-nothing') : null });
    } catch (error) {
      setAi((a) => a && { ...a, busy: false, error: describe(error, t, 'recipes-complete-failed') });
    }
  };

  const doList = async () => {
    if (!listing) return;
    const { row, list } = listing;
    setListing(null);
    const recipe = recipes.target(row);
    const target = hub.shoppingLists.target(list);
    const result = await addRecipe(
      {
        list: target && 'server' in target ? target.server : null,
        recipe: recipe && 'server' in recipe ? recipe.server : null,
        servings: shownServings?.row === row ? shownServings.count : null,
        offline: hub.offline,
        language: i18n.language,
      },
      (path, body) => request<{ added: number; merged: number; skipped?: string[] }>('POST', path, body),
    );
    if (typeof result === 'string') return setReport(t(`shopping-recipe-${result}`));
    setReport(
      t('shopping-recipe-done', { added: result.added, merged: result.merged }) +
        (result.skipped.length ? ` ${t('shopping-recipe-skipped', { names: result.skipped.join(', ') })}` : ''),
    );
    hub.save();
  };

  const doExport = async () => {
    if (!exporting) return;
    const chosen =
      exporting.row === null
        ? recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).rows.map((r) => r.recipe)
        : [recipes.find(exporting.row)].filter((r): r is Recipe => r !== null);
    setExporting(null);
    if (chosen.length === 0) return setReport(t('recipes-export-none'));
    const file = exportFile(chosen, format);
    try {
      await saveText(file.name, file.mime, file.text);
      setReport(t('recipes-exported', { count: chosen.length }));
    } catch {
      setReport(t('recipes-export-failed'));
    }
  };

  /** Runs an import and opens its draft in the editor, as a new recipe: nothing is saved until the person saves it. */
  const finishImport = (outcome: ImportOutcome, source: ImportSource) => {
    if ('failure' in outcome) return setWeb((w) => w && { ...w, step: null, error: t(failureKey(outcome.failure)) });
    setWeb(null);
    setError(null);
    setDraft({ ...toDraft(null, outcome.draft), imported: importNotes(outcome.draft, outcome.aiUsed, source) });
  };
  const onStep = (step: ImportStep) => setWeb((w) => w && { ...w, step });
  const refuse = (message: string) => setWeb((w) => w && { ...w, error: message });

  const doWebImport = async () => {
    if (!web) return;
    if (hub.offline) return refuse(t('recipes-import-offline'));
    if (web.kind === 'text') {
      const problem = textProblem(web.text);
      if (problem) return refuse(t(failureKey(problem)));
      setWeb({ ...web, error: null, step: 'queued' });
      return finishImport(await waitForImport(() => api.startTextImport(web.text, i18n.language), api.importJob, onStep), 'text');
    }
    const url = webAddress(web.url);
    if (!url) return refuse(t('recipes-import-web-invalid'));
    if (web.kind === 'video') {
      if (!isVideoLink(url)) return refuse(t(failureKey('unsupported_video')));
      setWeb({ ...web, error: null, step: 'queued' });
      return finishImport(await waitForImport(() => api.startVideoImport(url, i18n.language), api.importJob, onStep), 'video');
    }
    setWeb({ ...web, error: null, step: 'queued' });
    finishImport(await runImport(url, i18n.language, { start: api.startImport, job: api.importJob }, onStep), 'page');
  };

  /** Sends a picture to be read: from the camera, a file, a drop or a paste. */
  const importPhoto = async (blob: Blob, type: string) => {
    if (hub.offline) return refuse(t('recipes-import-offline'));
    const problem = photoProblem(type, blob.size);
    if (problem) return refuse(t(failureKey(problem)));
    setWeb((w) => w && { ...w, error: null, step: 'queued' });
    finishImport(await waitForImport(() => api.startPhotoImport(blob, type, i18n.language), api.importJob, onStep), 'photo');
  };

  const pickPhoto = async (camera: boolean) => {
    try {
      const options: ImagePicker.ImagePickerOptions = { mediaTypes: ['images'], quality: 0.8 };
      const result = camera ? await ImagePicker.launchCameraAsync(options) : await ImagePicker.launchImageLibraryAsync(options);
      const a = result.canceled ? null : result.assets[0];
      if (!a) return;
      const blob = await (await fetch(a.uri)).blob();
      await importPhoto(blob, a.mimeType ?? blob.type);
    } catch {
      refuse(t(failureKey('unreadable')));
    }
  };

  // On the web a picture may also be dropped or pasted while the photo import is open.
  const photoOpen = web?.kind === 'photo' && web.step === null;
  useEffect(() => {
    if (Platform.OS !== 'web' || !photoOpen) return;
    const take = (file: File | undefined | null) => file && void importPhoto(file, file.type);
    const onPaste = (e: ClipboardEvent) => take([...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/')));
    const onDrop = (e: DragEvent) => {
      e.preventDefault();
      take(e.dataTransfer?.files?.[0]);
    };
    const onOver = (e: DragEvent) => e.preventDefault();
    document.addEventListener('paste', onPaste);
    document.addEventListener('drop', onDrop);
    document.addEventListener('dragover', onOver);
    return () => {
      document.removeEventListener('paste', onPaste);
      document.removeEventListener('drop', onDrop);
      document.removeEventListener('dragover', onOver);
    };
    // importPhoto closes over the current screen state; the listeners are replaced when the panel changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [photoOpen, hub.offline, i18n.language]);

  const doImport = async () => {
    setReport(null);
    let text: string | null;
    try {
      text = await pickText();
    } catch {
      return setReport(t('recipes-import-unreadable'));
    }
    if (text === null) return;
    const parsed = parseFile(text);
    if ('error' in parsed) return setReport(t(`recipes-import-${parsed.error}`));
    const existing = recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).rows.map((r) => r.recipe);
    const result = plan(parsed.recipes, existing);
    const now = Date.now();
    result.add.forEach((fields, i) => recipes.add(space, fields, randomUUID(), now + i));
    if (result.add.length) hub.save();
    setReport(t('recipes-import-report', { added: result.add.length, duplicates: result.duplicates, invalid: result.invalid }));
  };

  const exportDialog = (
    <Dialog visible={exporting !== null} title={t('recipes-export-heading')} onClose={() => setExporting(null)}>
      <Choice
        label={t('recipes-export-format')}
        value={format}
        options={[
          { value: 'json' as ExportFormat, label: t('recipes-export-json') },
          { value: 'markdown' as ExportFormat, label: t('recipes-export-markdown') },
          { value: 'schema' as ExportFormat, label: t('recipes-export-schema') },
        ]}
        onChange={setFormat}
      />
      <View style={styles.row}>
        <Button primary label={t('recipes-export')} onPress={() => void doExport()} />
        <Button outline label={t('recipes-cancel')} onPress={() => setExporting(null)} />
      </View>
    </Dialog>
  );

  // --- The editor ---
  if (draft) {
    const set = (patch: Partial<Draft>) => setDraft({ ...draft, ...patch });
    const toggleTag = (tag: string) => {
      const without = draft.tags.filter((x) => x !== tag);
      const meal = MEALS.includes(tag);
      set({ tags: draft.tags.includes(tag) ? without : [...(meal ? without.filter((x) => !MEALS.includes(x)) : without), tag] });
    };
    return (
      <View style={{ gap: gap.s4 }}>
        <Text accessibilityRole="header" style={styles.subheading}>
          {draft.row === null ? t('recipes-add-heading') : t('recipes-edit-heading')}
        </Text>
        {error ? <Text accessibilityRole="alert" style={{ color: colors.danger }}>{error}</Text> : null}
        {draft.imported ? (
          <View style={{ gap: gap.s2 }}>
            <Text accessibilityRole="alert" style={styles.note}>{t('recipes-import-review')}</Text>
            {draft.imported.aiUsed ? <Text style={styles.note}>{t('recipes-import-from-ai')}</Text> : null}
            {draft.imported.missingAmounts > 0 ? (
              <Text style={styles.note}>{t('recipes-import-missing-amounts', { count: draft.imported.missingAmounts })}</Text>
            ) : null}
          </View>
        ) : null}
        <Field label={t('recipes-field-title')} value={draft.title} onChangeText={(title) => set({ title })} />
        <Field label={t('recipes-field-description')} value={draft.description} multiline onChangeText={(description) => set({ description })} />
        <View style={styles.row}>
          <View style={{ flex: 1 }}>
            <Field label={t('recipes-field-servings')} value={draft.servings} keyboardType="number-pad" onChangeText={(servings) => set({ servings })} />
          </View>
          <View style={{ flex: 1 }}>
            <Field label={t('recipes-field-prep')} value={draft.prep} keyboardType="number-pad" onChangeText={(prep) => set({ prep })} />
          </View>
          <View style={{ flex: 1 }}>
            <Field label={t('recipes-field-cook')} value={draft.cook} keyboardType="number-pad" onChangeText={(cook) => set({ cook })} />
          </View>
        </View>

        <Text style={styles.label}>{t('recipes-ingredients')}</Text>
        {draft.ingredients.map((g, gi) => (
          <View key={gi} style={{ gap: gap.s2 }}>
            <Field
              label={t('recipes-section-name', { number: gi + 1 })}
              value={g.name ?? ''}
              onChangeText={(name) => set({ ingredients: draft.ingredients.map((x, i) => (i === gi ? { ...x, name } : x)) })}
            />
            <SectionTools
              onUp={() => set({ ingredients: moveGroup(draft.ingredients, gi, -1) })}
              onDown={() => set({ ingredients: moveGroup(draft.ingredients, gi, 1) })}
              onRemove={() => set({ ingredients: removeGroup(draft.ingredients as never[], gi) as never })}
            />
            {g.rows.map((r, ri) => {
              const patch = (p: Partial<typeof r>) =>
                set({ ingredients: draft.ingredients.map((x, i) => (i === gi ? { ...x, rows: x.rows.map((y, j) => (j === ri ? { ...y, ...p } : y)) } : x)) });
              return (
                <View key={ri} style={{ gap: gap.s2 }}>
                  <View style={styles.row}>
                    <View style={{ flex: 1 }}>
                      <Field
                        label={t('recipes-field-amount')}
                        value={r.amount}
                        hint={draft.imported && r.name.trim() && !r.amount.trim() ? t('recipes-import-missing-amount') : undefined}
                        onChangeText={(amount) => patch({ amount })}
                      />
                    </View>
                    <View style={{ flex: 2 }}>
                      <Field label={t('recipes-field-ingredient')} value={r.name} onChangeText={(name) => patch({ name })} />
                    </View>
                  </View>
                  <Choice
                    label={t('recipes-field-unit')}
                    value={r.unit}
                    options={[{ value: '', label: t('recipes-no-unit') }, ...unitsFor(system, r.unit).map((u) => ({ value: u, label: t(`unit-${u}`) }))]}
                    onChange={(unit) => patch({ unit })}
                  />
                  <Field label={t('recipes-field-note')} value={r.note} onChangeText={(note) => patch({ note })} />
                  <Button
                    small
                    label={t('recipes-remove-row')}
                    onPress={() => set({ ingredients: draft.ingredients.map((x, i) => (i === gi ? { ...x, rows: x.rows.filter((_, j) => j !== ri) } : x)) })}
                  />
                </View>
              );
            })}
            <Button
              small
              outline
              label={t('recipes-add-ingredient')}
              onPress={() => set({ ingredients: draft.ingredients.map((x, i) => (i === gi ? { ...x, rows: [...x.rows, { name: '', amount: '', unit: '', note: '' }] } : x)) })}
            />
          </View>
        ))}
        {draft.ingredients.length < MAX_GROUPS ? (
          <Button small outline label={t('recipes-add-section')} onPress={() => set({ ingredients: addGroup(draft.ingredients, { name: '', rows: [{ name: '', amount: '', unit: '', note: '' }] }) })} />
        ) : null}

        <Text style={styles.label}>{t('recipes-steps')}</Text>
        {draft.steps.map((g, gi) => (
          <View key={gi} style={{ gap: gap.s2 }}>
            <Field
              label={t('recipes-section-name', { number: gi + 1 })}
              value={g.name ?? ''}
              onChangeText={(name) => set({ steps: renameGroup(draft.steps, gi, name) })}
            />
            <SectionTools
              onUp={() => set({ steps: moveGroup(draft.steps, gi, -1) })}
              onDown={() => set({ steps: moveGroup(draft.steps, gi, 1) })}
              onRemove={() => set({ steps: removeGroup(draft.steps as never[], gi) as never })}
            />
            {g.rows.map((s, si) => (
              <View key={si} style={{ gap: gap.s2 }}>
                <Field
                  label={t('recipes-field-step')}
                  value={s}
                  multiline
                  onChangeText={(value) => set({ steps: draft.steps.map((x, i) => (i === gi ? { ...x, rows: x.rows.map((y, j) => (j === si ? value : y)) } : x)) })}
                />
                <Button small label={t('recipes-remove-row')} onPress={() => set({ steps: draft.steps.map((x, i) => (i === gi ? { ...x, rows: x.rows.filter((_, j) => j !== si) } : x)) })} />
              </View>
            ))}
            <Button small outline label={t('recipes-add-step')} onPress={() => set({ steps: draft.steps.map((x, i) => (i === gi ? { ...x, rows: [...x.rows, ''] } : x)) })} />
          </View>
        ))}
        {draft.steps.length < MAX_GROUPS ? (
          <Button small outline label={t('recipes-add-section')} onPress={() => set({ steps: addGroup(draft.steps, { name: '', rows: [''] }) })} />
        ) : null}

        <Text style={styles.label}>{t('recipes-tags')}</Text>
        {(Object.keys(TAG_GROUPS) as (keyof typeof TAG_GROUPS)[]).map((group) => (
          <View key={group} style={{ gap: gap.s2 }}>
            <Text style={styles.meta}>{t(`tag-group-${group}`)}</Text>
            <View style={[styles.row, { flexWrap: 'wrap' }]}>
              {TAG_GROUPS[group].map((tag) => (
                <Button key={tag} small outline={!draft.tags.includes(tag)} label={t(`tag-${tag}`)} a11y={t(draft.tags.includes(tag) ? 'recipes-tag-remove' : 'recipes-tag-add', { tag: t(`tag-${tag}`) })} onPress={() => toggleTag(tag)} />
              ))}
            </View>
          </View>
        ))}

        <Text style={styles.label}>{t('recipes-nutrition')}</Text>
        {draft.nutritionEstimated ? <Text style={styles.note}>{t('recipes-import-estimate')}</Text> : null}
        <View style={[styles.row, { flexWrap: 'wrap' }]}>
          {NUTRITION_KEYS.map((k) => (
            <View key={k} style={{ minWidth: 120, flex: 1 }}>
              <Field label={t(`recipes-nutrition-${k}`)} value={draft.nutrition[k] ?? ''} keyboardType="decimal-pad" onChangeText={(v) => set({ nutrition: { ...draft.nutrition, [k]: v } })} />
            </View>
          ))}
        </View>
        <Field label={t('recipes-field-source')} value={draft.source} onChangeText={(source) => set({ source })} />
        {ai ? (
          <View style={{ gap: gap.s3 }}>
            <Text accessibilityRole="header" style={styles.subheading}>{t('recipes-complete')}</Text>
            <Text style={styles.note}>{t('recipes-complete-note')}</Text>
            <Field
              label={t('recipes-complete-message')}
              value={ai.message}
              multiline
              editable={!ai.busy}
              maxLength={1000}
              onChangeText={(message) => setAi({ ...ai, message, error: null, added: null })}
            />
            {ai.error ? <Text accessibilityRole="alert" style={{ color: colors.danger }}>{ai.error}</Text> : null}
            {ai.busy ? <Text accessibilityLiveRegion="polite" style={styles.note}>{t('recipes-complete-writing')}</Text> : null}
            {ai.added && ai.fields && !noAddition(ai.added) ? (
              <View style={{ gap: gap.s2 }}>
                <Text accessibilityRole="alert" style={styles.note}>{t('recipes-complete-written')}</Text>
                {ai.added.ingredient_groups.filter((g) => g.ingredients.length).map((g, gi) => (
                  <View key={`i${gi}`} style={{ gap: gap.s1 }}>
                    <Text style={styles.label}>{[t('recipes-ingredients'), g.name].filter(Boolean).join(' · ')}</Text>
                    {g.ingredients.map((i, n) => (
                      <Text key={n}>{`${t('recipes-complete-ai-mark')} ${[i.amount == null ? null : formatAmount(i.amount), i.unit ? t(`unit-${i.unit}`) : null, i.name, i.note ? `(${i.note})` : null].filter(Boolean).join(' ')}`}</Text>
                    ))}
                  </View>
                ))}
                {ai.added.step_groups.filter((g) => g.steps.length).map((g, gi) => (
                  <View key={`s${gi}`} style={{ gap: gap.s1 }}>
                    <Text style={styles.label}>{[t('recipes-steps'), g.name].filter(Boolean).join(' · ')}</Text>
                    {g.steps.map((step, n) => (
                      <Text key={n}>{`${t('recipes-complete-ai-mark')} ${step}`}</Text>
                    ))}
                  </View>
                ))}
                <View style={styles.row}>
                  <Button primary label={t('recipes-complete-save')} onPress={() => save(withAddition(ai.fields!, ai.added!))} />
                  <Button outline label={t('recipes-complete-discard')} onPress={() => setAi({ ...ai, added: null, error: null })} />
                </View>
              </View>
            ) : (
              <View style={styles.row}>
                <Button primary label={t('recipes-complete-write')} disabled={ai.busy || !ai.message.trim()} onPress={() => void askAi()} />
                <Button outline label={t('recipes-cancel')} disabled={ai.busy} onPress={() => setAi(null)} />
              </View>
            )}
          </View>
        ) : (
          <Button outline label={t('recipes-complete')} onPress={() => setAi({ message: '', busy: false, error: null, added: null, fields: null })} />
        )}
        <View style={styles.row}>
          <Button primary label={t('recipes-save')} onPress={() => save()} />
          <Button outline label={t('recipes-cancel')} onPress={() => { setDraft(null); setAi(null); setError(null); }} />
        </View>
      </View>
    );
  }

  // --- The detail view ---
  const shown = open ? recipes.find(open) : null;
  if (open && shown) {
    const starts = stepStarts(shown.step_groups);
    const servings = shownServings?.row === open ? shownServings.count : (shown.servings ?? 0);
    const groupsShown = showGroups(shown, shown.servings != null ? servings : null, system);
    return (
      <View style={{ gap: gap.s4 }}>
        <Confirm
          visible={asking !== null}
          title={t('recipes-delete-title', { title: shown.title })}
          note={t('recipes-delete-note')}
          confirm={t('recipes-delete')}
          cancel={t('recipes-cancel')}
          onConfirm={() => {
            const target = recipes.target(open);
            if (target) recipes.remove(target);
            setAsking(null);
            setOpen(null);
            hub.save();
          }}
          onClose={() => setAsking(null)}
        />
        {exportDialog}
        <Dialog visible={listing !== null} title={t('shopping-recipe-heading')} onClose={() => setListing(null)}>
          {listing ? (
            <>
              <Choice
                label={t('shopping-recipe-list')}
                value={listing.list}
                options={hub.shoppingLists.inSpace(space).map((l) => ({ value: l.id, label: l.name }))}
                onChange={(list) => setListing({ ...listing, list })}
              />
              <View style={styles.row}>
                <Button primary label={t('shopping-recipe-add')} onPress={() => void doList()} />
                <Button outline label={t('shopping-cancel')} onPress={() => setListing(null)} />
              </View>
            </>
          ) : null}
        </Dialog>
        {cooking === open ? <Cooking recipe={shown} onClose={() => setCooking(null)} /> : null}
        <View style={styles.row}>
          <Button small outline label={t('recipes-back')} onPress={() => setOpen(null)} />
          <Button small label={t('cooking-open')} a11y={t('cooking-open-named', { title: shown.title })} onPress={() => setCooking(open)} />
          <Button
            small
            outline
            label={t('shopping-recipe-button')}
            a11y={t('shopping-recipe-button-named', { title: shown.title })}
            onPress={() => {
              const first = hub.shoppingLists.inSpace(space)[0];
              if (!first) return setReport(t('shopping-recipe-no-list'));
              setReport(null);
              setListing({ row: open, list: first.id });
            }}
          />
          <Button small outline label={t('recipes-export')} a11y={t('recipes-export-named', { title: shown.title })} onPress={() => setExporting({ row: open })} />
          <Button small label={t('recipes-edit')} a11y={t('recipes-edit-named', { title: shown.title })} onPress={() => { setError(null); setDraft(toDraft(open, shown)); }} />
          <Button small label={t('recipes-delete')} a11y={t('recipes-delete-named', { title: shown.title })} onPress={() => setAsking(open)} />
        </View>
        {report ? <Text accessibilityRole="alert" style={styles.note}>{report}</Text> : null}
        <Text accessibilityRole="header" style={styles.heading}>{shown.title}</Text>
        {shown.description ? <Text style={styles.note}>{shown.description}</Text> : null}
        {shown.servings != null ? (
          <View style={[styles.row, { alignItems: 'center' }]}>
            <Button small outline label="−" a11y={t('recipes-servings-less')} onPress={() => setShownServings({ row: open, count: Math.max(1, servings - 1) })} />
            <Text accessibilityLiveRegion="polite">{t('recipes-servings', { count: servings })}</Text>
            <Button small outline label="+" a11y={t('recipes-servings-more')} onPress={() => setShownServings({ row: open, count: Math.min(1000, servings + 1) })} />
            {servings !== shown.servings ? <Button small outline label={t('recipes-servings-reset', { count: shown.servings })} onPress={() => setShownServings(null)} /> : null}
          </View>
        ) : null}
        <Text style={styles.meta}>{minutes(shown, t)}</Text>
        {shown.tags.length ? <Text style={styles.meta}>{shown.tags.map((x) => t(`tag-${x}`)).join(' · ')}</Text> : null}
        <Text style={styles.label}>{t('recipes-ingredients')}</Text>
        <RowsCard>
          {groupsShown.map((g, gi) => (
            <View key={gi} style={{ gap: gap.s2 }}>
              {hasSections(shown.ingredient_groups) && g.name ? <Text style={styles.subheading}>{g.name}</Text> : null}
              {g.ingredients.map((i, ii) => (
                <Text key={ii}>
                  {[i.amount || null, i.unit ? t(`unit-${i.unit}`) : null, i.name].filter(Boolean).join(' ')}
                  {i.note ? ` (${i.note})` : ''}
                </Text>
              ))}
            </View>
          ))}
        </RowsCard>
        <Text style={styles.label}>{t('recipes-steps')}</Text>
        <RowsCard>
          {shown.step_groups.map((g, gi) => (
            <View key={gi} style={{ gap: gap.s2 }}>
              {hasSections(shown.step_groups) && g.name ? <Text style={styles.subheading}>{g.name}</Text> : null}
              {g.steps.map((s, si) => (
                <Text key={si}>{`${starts[gi] + si}. ${s}`}</Text>
              ))}
            </View>
          ))}
        </RowsCard>
        {shown.nutrition ? (
          <>
            <Text style={styles.label}>{shown.nutrition.estimated ? `${t('recipes-nutrition')} (${t('recipes-nutrition-estimated')})` : t('recipes-nutrition')}</Text>
            <Text style={styles.note}>
              {NUTRITION_KEYS.filter((k) => shown.nutrition?.[k] != null).map((k) => `${t(`recipes-nutrition-${k}`)}: ${shown.nutrition?.[k]}`).join(' · ')}
            </Text>
          </>
        ) : null}
        {shown.source ? <Text style={styles.meta}>{t('recipes-source', { source: shown.source })}</Text> : null}
      </View>
    );
  }

  // --- The list ---
  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {exportDialog}
      <View style={[styles.row, { flexWrap: 'wrap' }]}>
        <Button small outline label={t('recipes-import')} onPress={() => void doImport()} />
        <Button small outline label={t('recipes-import-ai')} onPress={() => setWeb({ kind: 'page', url: '', text: '', step: null, error: null })} />
        <Button small outline label={t('recipes-export-all')} onPress={() => setExporting({ row: null })} />
      </View>
      {web ? (
        <View style={{ gap: gap.s3 }}>
          <Text accessibilityRole="header" style={styles.subheading}>{t('recipes-import-heading')}</Text>
          <Choice
            label={t('recipes-import-kind')}
            value={web.kind}
            options={[
              { value: 'page' as ImportSource, label: t('recipes-import-kind-link') },
              { value: 'text' as ImportSource, label: t('recipes-import-kind-text') },
              { value: 'photo' as ImportSource, label: t('recipes-import-kind-photo') },
              { value: 'video' as ImportSource, label: t('recipes-import-kind-video') },
            ]}
            onChange={(kind) => (web.step === null ? setWeb({ ...web, kind, error: null }) : undefined)}
          />
          <Text style={styles.note}>
            {web.kind === 'page' ? t('recipes-import-web-note') : web.kind === 'video' ? t('recipes-import-video-note') : web.kind === 'text' ? t('recipes-import-text-note') : t('recipes-import-photo-note')}
          </Text>
          {web.kind === 'page' || web.kind === 'video' ? (
            <Field
              label={t('recipes-import-web-url')}
              value={web.url}
              editable={web.step === null}
              keyboardType="url"
              autoCapitalize="none"
              autoCorrect={false}
              placeholder="https://"
              onChangeText={(url) => setWeb({ ...web, url, error: null })}
            />
          ) : null}
          {web.kind === 'text' ? (
            <Field
              label={t('recipes-import-text-label')}
              value={web.text}
              editable={web.step === null}
              multiline
              onChangeText={(text) => setWeb({ ...web, text, error: null })}
            />
          ) : null}
          {web.kind === 'photo' ? (
            <View style={{ gap: gap.s2 }}>
              {Platform.OS === 'web' ? <Text style={styles.note}>{t('recipes-import-photo-web-hint')}</Text> : null}
              <View style={[styles.row, { flexWrap: 'wrap' }]}>
                {Platform.OS === 'web' ? null : (
                  <Button outline label={t('recipes-import-photo-camera')} disabled={web.step !== null} onPress={() => void pickPhoto(true)} />
                )}
                <Button outline label={t('recipes-import-photo-file')} disabled={web.step !== null} onPress={() => void pickPhoto(false)} />
              </View>
            </View>
          ) : null}
          {web.error ? <Text accessibilityRole="alert" style={{ color: colors.danger }}>{web.error}</Text> : null}
          {web.step ? <Text accessibilityRole="alert" accessibilityLiveRegion="polite" style={styles.note}>{t(stepKey(web.step))}</Text> : null}
          <View style={styles.row}>
            {web.kind === 'photo' ? null : (
              <Button
                primary
                label={web.kind === 'text' ? t('recipes-import-text-start') : t('recipes-import-web-start')}
                disabled={web.step !== null || !(web.kind === 'text' ? web.text.trim() : web.url.trim())}
                onPress={() => void doWebImport()}
              />
            )}
            <Button outline label={t('recipes-cancel')} disabled={web.step !== null} onPress={() => setWeb(null)} />
          </View>
        </View>
      ) : null}
      {report ? <Text accessibilityRole="alert" style={styles.note}>{report}</Text> : null}
      <Choice
        label={t('recipes-sort')}
        value={sort}
        options={[
          { value: 'newest' as Sort, label: t('recipes-sort-newest') },
          { value: 'az' as Sort, label: t('recipes-sort-az') },
          { value: 'quickest' as Sort, label: t('recipes-sort-quickest') },
        ]}
        onChange={setSort}
      />
      {tagsInUse.length ? (
        <View style={[styles.row, { flexWrap: 'wrap' }]}>
          {tagsInUse.map((tag) => (
            <Button
              key={tag}
              small
              outline={!tags.includes(tag)}
              label={t(`tag-${tag}`)}
              a11y={t(tags.includes(tag) ? 'recipes-filter-remove' : 'recipes-filter-add', { tag: t(`tag-${tag}`) })}
              onPress={() => setTags(tags.includes(tag) ? tags.filter((x) => x !== tag) : [...tags, tag])}
            />
          ))}
        </View>
      ) : null}
      {rows.length === 0 ? (
        total === 0 ? (
          <EmptyCard title={t('recipes-empty-title')} note={t('recipes-empty-note')} />
        ) : (
          <EmptyCard title={t('recipes-no-match-title')} note={t('recipes-no-match-note')} />
        )
      ) : (
        <RowsCard>
          {rows.map((r) => (
            <View key={r.id} style={{ gap: gap.s2 }}>
              <Text style={styles.subheading}>{r.recipe.title}</Text>
              <Text style={styles.meta}>
                {[r.recipe.servings != null ? t('recipes-servings', { count: r.recipe.servings }) : null, r.total != null ? t('recipes-total', { count: r.total }) : null]
                  .filter(Boolean)
                  .join(' · ')}
              </Text>
              {r.waiting ? <Text style={styles.meta}>{t('tasks-waiting')}</Text> : null}
              <Button small outline label={t('recipes-open')} a11y={t('recipes-open-named', { title: r.recipe.title })} onPress={() => setOpen(r.id)} />
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}

function SectionTools({ onUp, onDown, onRemove }: { onUp: () => void; onDown: () => void; onRemove: () => void }) {
  const { t } = useTranslation();
  return (
    <View style={styles.row}>
      <Button small outline label={t('recipes-section-up')} onPress={onUp} />
      <Button small outline label={t('recipes-section-down')} onPress={onDown} />
      <Button small outline label={t('recipes-section-remove')} onPress={onRemove} />
    </View>
  );
}

void renameGroup;

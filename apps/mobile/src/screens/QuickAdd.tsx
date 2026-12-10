// "Add" from anywhere: pick what to make, fill the few fields it needs, done.
// It makes the thing in the space that is open; a plain form, always.

import * as DocumentPicker from 'expo-document-picker';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { request, upload } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { checkFile, tidyName, uploadPath, type DocumentsResponse } from '../features/documents';
import { KINDS, emptyFields, quickAdd, type Fields, type Kind } from '../features/quickadd';
import { today } from '../features/text';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { Dialog } from '../ui/parts';

const SLOTS = ['breakfast', 'midday', 'afternoon'] as const;
const docRefusals = { name: 'error-doc-name', 'too-large': 'error-doc-too-large-server', type: 'error-doc-type', empty: 'error-doc-empty' } as const;

export function QuickAdd({ space, label, visible, onClose, initialKind, initialText }: { space: Space; label: string; visible: boolean; onClose: () => void; initialKind?: Kind | null; initialText?: string }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [kind, setKind] = useState<Kind>('task');
  const [f, setF] = useState<Fields>(() => emptyFields(today()));
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const lists = hub.shoppingLists.inSpace(space);
  const plans = hub.mealPlans.inSpace(space);
  const recipes = hub.recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).rows;
  const categories = hub.expenseCategories.inSpace(space);

  // Each time it opens it starts empty, on today.
  useEffect(() => {
    if (visible) {
      setF({ ...emptyFields(today()), text: initialText ?? '' });
      if (initialKind) setKind(initialKind);
      setError(null);
    }
  }, [visible]); // eslint-disable-line react-hooks/exhaustive-deps

  const choose = (next: Kind) => {
    setKind(next);
    setError(null);
    setF((old) => ({ ...old, where: '', recipe: '' }));
  };
  const set = (patch: Partial<Fields>) => setF((old) => ({ ...old, ...patch }));
  const first = <T extends { id: string }>(rows: T[], now: string) => (rows.some((r) => r.id === now) ? now : (rows[0]?.id ?? ''));
  const where = kind === 'shopping' ? first(lists, f.where) : kind === 'meal' ? first(plans, f.where) : f.where;
  const recipe = first(recipes, f.recipe);

  const save = () => {
    if (kind === 'document') return;
    const missing = kind === 'shopping' && lists.length === 0 ? 'quick-no-lists' : kind === 'meal' && (plans.length === 0 || recipes.length === 0) ? 'quick-no-meal' : null;
    if (missing) return setError(t(missing));
    const key = quickAdd(hub, space, kind, { ...f, where, recipe }, randomUUID());
    if (key) return setError(t(key));
    onClose();
    hub.save();
  };

  /** A file is sent at once and needs the connection, like the Documents screen. */
  const file = async () => {
    setError(null);
    setBusy(true);
    try {
      const result = await DocumentPicker.getDocumentAsync({ copyToCacheDirectory: true, multiple: false });
      const a = result.canceled ? null : result.assets[0];
      if (!a) return;
      const limits = await request<DocumentsResponse>('GET', '/api/documents');
      const type = (a.mimeType ?? '').split(';')[0];
      const refusal = checkFile({ name: a.name, size: a.size ?? 0, type }, limits);
      if (refusal) return setError(t(docRefusals[refusal]));
      const blob = a.file ?? (await (await fetch(a.uri)).blob());
      await upload(uploadPath(tidyName(a.name) ?? a.name, space, null), blob, type);
      onClose();
    } catch (e) {
      setError(describe(e, t, 'quick-file-failed'));
    } finally {
      setBusy(false);
    }
  };

  const textLabel = t(`quick-text-${kind}`);
  const showDay = kind === 'event' || kind === 'meal' || kind === 'expense' || kind === 'receipt';
  const showAmount = kind === 'shopping' || kind === 'expense' || kind === 'receipt';

  return (
    <Dialog visible={visible} title={t('quick-title')} error={error} onClose={onClose}>
      <Text style={styles.meta}>{t('quick-goes-to', { space: label })}</Text>
      <Choice label={t('quick-kind')} value={kind} options={KINDS.map((k) => ({ value: k, label: t(`quick-kind-${k}`) }))} onChange={choose} />
      {kind === 'document' ? (
        <View style={{ gap: gap.s3 }}>
          <Text style={styles.meta}>{t('quick-file-note')}</Text>
          <Button primary label={t('quick-file-choose')} onPress={() => void file()} disabled={busy} />
        </View>
      ) : (
        <>
          {kind !== 'meal' ? <Field label={textLabel} value={f.text} onChangeText={(text) => set({ text })} onSubmitEditing={save} autoFocus /> : null}
          {kind === 'chore' ? <Field label={t('quick-field-every')} value={f.every} keyboardType="number-pad" onChangeText={(every) => set({ every })} onSubmitEditing={save} /> : null}
          {showDay ? <Field label={t('quick-field-day')} value={f.day} autoCapitalize="none" onChangeText={(day) => set({ day })} onSubmitEditing={save} /> : null}
          {showAmount ? <Field label={t(kind === 'shopping' ? 'quick-field-quantity' : 'quick-field-amount')} value={f.amount} keyboardType="decimal-pad" onChangeText={(amount) => set({ amount })} onSubmitEditing={save} /> : null}
          {kind === 'shopping' ? <Choice label={t('quick-field-list')} value={where} options={lists.map((l) => ({ value: l.id, label: l.name }))} onChange={(w) => set({ where: w })} /> : null}
          {kind === 'expense' ? (
            <Choice label={t('money-field-category')} value={where} options={[{ value: '', label: t('money-no-category') }, ...categories.map((c) => ({ value: c.id, label: c.name }))]} onChange={(w) => set({ where: w })} />
          ) : null}
          {kind === 'meal' ? (
            <>
              <Choice label={t('quick-field-plan')} value={where} options={plans.map((p) => ({ value: p.id, label: p.name }))} onChange={(w) => set({ where: w })} />
              <Choice label={t('quick-field-recipe')} value={recipe} options={recipes.map((r) => ({ value: r.id, label: r.recipe.title }))} onChange={(r) => set({ recipe: r })} />
              <Choice label={t('quick-field-slot')} value={f.slot} options={SLOTS.map((s) => ({ value: s as string, label: t(`plan-slot-${s}`) }))} onChange={(slot) => set({ slot })} />
              <Field label={t('quick-field-servings')} value={f.servings} keyboardType="number-pad" onChangeText={(servings) => set({ servings })} onSubmitEditing={save} />
            </>
          ) : null}
          <View style={styles.row}>
            <Button primary label={t('quick-save')} onPress={save} />
            <Button outline label={t('money-cancel')} onPress={onClose} />
          </View>
        </>
      )}
    </Dialog>
  );
}

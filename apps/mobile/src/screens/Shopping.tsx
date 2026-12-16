// Shopping lists: the lists of a space, and the lines of the open one.

import AsyncStorage from '@react-native-async-storage/async-storage';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { useHub } from '../data/hub';
import { sectionOf } from '../features/aisles';
import { UNITS, formatAmount, parseAmount } from '../features/recipes';
import type { ItemRow, Refusal } from '../features/shopping';
import { ALL, STANDARD, find, group, loadChoice, saveChoice, search as searchShops, type Supermarket } from '../features/supermarkets';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { CheckRow, Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';
import { SyncNotice } from '../ui/SyncNotice';

export const refusalKeys: Record<Refusal, string> = {
  name: 'error-shopping-name',
  amount: 'error-shopping-amount',
  unit: 'error-shopping-unit',
  list: 'error-shopping-list',
};

interface LineDraft {
  row: string | null;
  name: string;
  amount: string;
  unit: string;
}

export function ShoppingScreen({ space, initialList }: { space: Space; initialList?: string }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { shoppingLists: lists, shoppingItems: items } = hub;
  const [open, setOpen] = useState<string | null>(initialList ?? null);
  const [line, setLine] = useState<LineDraft | null>(null);
  const [list, setList] = useState<{ row: string | null; name: string } | null>(null);
  const [asking, setAsking] = useState<{ row: string; name: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [market, setMarket] = useState<Supermarket>(STANDARD);
  const [picking, setPicking] = useState<string | null>(null);
  const [view, setView] = useState<string>('all');
  const [selecting, setSelecting] = useState<string[] | null>(null);
  const [target, setTarget] = useState<string>('');
  useEffect(() => {
    void loadChoice(AsyncStorage).then(setMarket);
  }, []);

  const all = lists.inSpace(space);
  const shown = open ? all.find((l) => l.id === open) : null;
  if (open && !shown) setOpen(null);

  useDock({
    onAdd: () => (shown ? setLine({ row: null, name: '', amount: '', unit: '' }) : setList({ row: null, name: '' })),
    addLabel: shown ? t('shopping-add-line') : t('shopping-add-list'),
  });

  const close = () => {
    setLine(null);
    setList(null);
    setError(null);
  };

  const saveLine = () => {
    if (!line || !shown) return;
    const amount = parseAmount(line.amount);
    if ('invalid' in amount) return setError(t('error-shopping-amount'));
    const fields = { name: line.name, amount: amount.amount, unit: line.unit || null };
    let refusal: Refusal | null;
    if (line.row === null) refusal = items.add(space, shown.id, fields, randomUUID());
    else {
      const target = items.target(line.row);
      refusal = target ? items.edit(target, fields) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const saveList = () => {
    if (!list) return;
    let refusal: Refusal | null;
    if (list.row === null) refusal = lists.add(space, list.name, randomUUID());
    else {
      const target = lists.target(list.row);
      refusal = target ? lists.rename(target, list.name) : null;
    }
    if (refusal) return setError(t(refusalKeys[refusal]));
    close();
    hub.save();
  };

  const deleteList = () => {
    if (!asking) return;
    const target = lists.target(asking.row);
    if (target) lists.remove(target);
    setAsking(null);
    setOpen(null);
    hub.save();
  };

  const text = (l: { amount: number | null; unit: string | null; name: string }) =>
    [l.amount != null ? formatAmount(l.amount) : null, l.unit ? t(`unit-${l.unit}`) : null, l.name].filter(Boolean).join(' ');

  const dialogs = (
    <>
      <Dialog visible={line !== null} title={line?.row === null ? t('shopping-add-line') : t('shopping-edit-line')} error={error} onClose={close}>
        {line ? (
          <>
            <Field label={t('shopping-field-name')} value={line.name} onChangeText={(name) => setLine({ ...line, name })} />
            <Field label={t('profile-optional', { label: t('shopping-field-amount') })} value={line.amount} keyboardType="numbers-and-punctuation" onChangeText={(amount) => setLine({ ...line, amount })} />
            <Choice
              label={t('shopping-field-unit')}
              value={line.unit}
              options={[{ value: '', label: t('recipes-no-unit') }, ...UNITS.map((u) => ({ value: u, label: t(`unit-${u}`) }))]}
              onChange={(unit) => setLine({ ...line, unit })}
            />
            <View style={styles.row}>
              <Button primary label={line.row === null ? t('shopping-add') : t('shopping-save')} onPress={saveLine} />
              <Button outline label={t('shopping-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog visible={list !== null} title={list?.row === null ? t('shopping-add-list') : t('shopping-rename-list')} error={error} onClose={close}>
        {list ? (
          <>
            <Field label={t('shopping-list-name')} value={list.name} onChangeText={(name) => setList({ ...list, name })} />
            <View style={styles.row}>
              <Button primary label={list.row === null ? t('shopping-add') : t('shopping-save')} onPress={saveList} />
              <Button outline label={t('shopping-cancel')} onPress={close} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Confirm
        visible={asking !== null}
        title={t('shopping-delete-title', { name: asking?.name ?? '' })}
        note={t('shopping-delete-note')}
        confirm={t('shopping-delete')}
        cancel={t('shopping-cancel')}
        onConfirm={deleteList}
        onClose={() => setAsking(null)}
      />
    </>
  );

  if (shown) {
    const rows = items.lines(shown.id, hub.offline);
    const ticked = rows.filter((r) => r.ticked).length;
    const used = items.shopsOn(shown.id);
    const filter = view === 'all' || view === 'default' || used.includes(view) ? view : 'all';
    const blocks: { shop: string | null; route: Supermarket; rows: ItemRow[] }[] = [];
    if (filter === 'all' || filter === 'default') blocks.push({ shop: null, route: market, rows: rows.filter((r) => r.shop === null) });
    for (const id of used) if (filter === 'all' || filter === id) blocks.push({ shop: id, route: find(id) ?? STANDARD, rows: rows.filter((r) => r.shop === id) });
    const selected = selecting ?? [];
    const toggle = (id: string) => setSelecting(selected.includes(id) ? selected.filter((x) => x !== id) : [...selected, id]);
    const name = (id: string | null) => (id === null ? t('shopping-shop-default') : (find(id)?.name ?? id));

    const line = (r: ItemRow) => (
      <View key={r.id} style={{ gap: gap.s2 }}>
        <CheckRow
          checked={selecting ? selected.includes(r.id) : r.ticked}
          title={text(r)}
          label={
            selecting
              ? t(selected.includes(r.id) ? 'shopping-unselect' : 'shopping-select', { title: text(r) })
              : t(r.ticked ? 'shopping-untick' : 'shopping-tick', { title: text(r) })
          }
          meta={r.waiting ? t('tasks-waiting') : undefined}
          onPress={() => {
            if (selecting) return toggle(r.id);
            const target = items.target(r.id);
            if (target) {
              items.tick(target, !r.ticked);
              hub.save();
            }
          }}
        />
        {!selecting ? (
          <View style={styles.row}>
            <Button small label={t('shopping-edit')} a11y={t('shopping-edit-named', { title: text(r) })} onPress={() => setLine({ row: r.id, name: r.name, amount: r.amount != null ? formatAmount(r.amount) : '', unit: r.unit ?? '' })} />
            <Button
              small
              label={t('shopping-remove')}
              a11y={t('shopping-remove-named', { title: text(r) })}
              onPress={() => {
                const target = items.target(r.id);
                if (target) {
                  items.remove(target);
                  hub.save();
                }
              }}
            />
          </View>
        ) : null}
      </View>
    );

    return (
      <View style={{ gap: gap.s4 }}>
        <SyncNotice />
        {dialogs}
        <Dialog visible={picking !== null} title={t('shopping-market-heading')} onClose={() => setPicking(null)}>
          <Field label={t('shopping-market-search')} value={picking ?? ''} onChangeText={setPicking} />
          {searchShops(picking ?? '').map((s) => (
            <View key={s.id} style={{ gap: gap.s2 }}>
              <Button
                outline={s.id !== market.id}
                label={s.id === 'standard' ? t('shopping-market-standard') : s.name}
                a11y={t('shopping-market-choose', { name: s.id === 'standard' ? t('shopping-market-standard') : s.name })}
                onPress={() => {
                  setMarket(s);
                  void saveChoice(AsyncStorage, s);
                  setPicking(null);
                }}
              />
              <Text style={styles.meta}>{t(`shopping-source-${s.source}`)}</Text>
            </View>
          ))}
        </Dialog>
        <View style={styles.row}>
          <Button small outline label={t('shopping-back')} onPress={() => setOpen(null)} />
          <Button small outline label={t('shopping-rename')} a11y={t('shopping-rename-named', { name: shown.name })} onPress={() => setList({ row: shown.id, name: shown.name })} />
          {shown.canDelete ? (
            <Button small label={t('shopping-delete')} a11y={t('shopping-delete-named', { name: shown.name })} onPress={() => setAsking({ row: shown.id, name: shown.name })} />
          ) : null}
        </View>
        <Text accessibilityRole="header" style={styles.heading}>{shown.name}</Text>
        <View style={[styles.row, { flexWrap: 'wrap' }]}>
          <Button
            small
            outline
            label={t('shopping-market-button', { name: market.id === 'standard' ? t('shopping-market-standard') : market.name })}
            a11y={t('shopping-market-change')}
            onPress={() => setPicking('')}
          />
          {rows.length > 0 ? (
            <Button
              small
              outline
              label={selecting ? t('shopping-select-done') : t('shopping-select-start')}
              onPress={() => setSelecting(selecting ? null : [])}
            />
          ) : null}
        </View>
        {used.length > 0 ? (
          <Choice
            label={t('shopping-filter')}
            value={filter}
            options={[
              { value: 'all', label: t('shopping-filter-all') },
              { value: 'default', label: t('shopping-shop-default') },
              ...used.map((id) => ({ value: id, label: name(id) })),
            ]}
            onChange={setView}
          />
        ) : null}
        {selecting ? (
          <View style={{ gap: gap.s2 }}>
            <Text style={styles.note}>{t('shopping-selected', { count: selected.length })}</Text>
            <Choice
              label={t('shopping-move-to')}
              value={target}
              options={[{ value: '', label: t('shopping-shop-default') }, ...ALL.filter((s) => s.id !== 'standard').map((s) => ({ value: s.id, label: s.name }))]}
              onChange={setTarget}
            />
            <Button
              primary
              disabled={selected.length === 0}
              label={t('shopping-move')}
              onPress={() => {
                items.move(selected, target || null);
                setSelecting(null);
                hub.save();
              }}
            />
          </View>
        ) : null}
        {rows.length === 0 ? (
          <EmptyCard icon="cart" title={t('shopping-lines-empty-title')} note={t('shopping-lines-empty-note')} />
        ) : (
          blocks.map((block) =>
            block.rows.length === 0 && block.shop === null ? null : (
              <View key={block.shop ?? 'default'} style={{ gap: gap.s2 }}>
                {filter === 'all' && used.length > 0 ? <Text accessibilityRole="header" style={styles.subheading}>{name(block.shop)}</Text> : null}
                {group(block.rows, (r) => sectionOf(r.name), block.route).map((g) => (
                  <View key={g.section} style={{ gap: gap.s2 }}>
                    <Text accessibilityRole="header" style={styles.label}>{t(`section-${g.section}`)}</Text>
                    <RowsCard>{g.rows.map(line)}</RowsCard>
                  </View>
                ))}
              </View>
            ),
          )
        )}
        {ticked > 0 && !selecting ? (
          <Button
            outline
            label={t('shopping-clear', { count: ticked })}
            onPress={() => {
              items.clearTicked(shown.id);
              hub.save();
            }}
          />
        ) : null}
      </View>
    );
  }

  return (
    <View style={{ gap: gap.s4 }}>
      <SyncNotice />
      {dialogs}
      {all.length === 0 ? (
        <EmptyCard icon="cart" title={t('shopping-empty-title')} note={t('shopping-empty-note')} />
      ) : (
        <RowsCard>
          {all.map((l) => (
            <View key={l.id} style={[styles.row, { justifyContent: 'space-between' }]}>
              <View style={{ flex: 1 }}>
                <Text style={styles.name}>{l.name}</Text>
                <Text style={styles.meta}>{t('shopping-open-count', { count: items.open(l.id) })}</Text>
              </View>
              <Button small label={t('shopping-open')} a11y={t('shopping-open-named', { name: l.name })} onPress={() => setOpen(l.id)} />
            </View>
          ))}
        </RowsCard>
      )}
    </View>
  );
}

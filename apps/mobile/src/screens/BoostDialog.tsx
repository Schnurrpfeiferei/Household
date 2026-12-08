// Using a boost item on a creature: pick what is missing (the item or the
// creature), see what the server says the use would do, and confirm. The server
// decides and checks everything; this dialog only asks and shows the answer.

import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { blockedTextKey, boostKindTextKey, boostTextKey, isUsable, sortBoosts, statTextKey, type BoostItem, type BoostResult } from '../features/boosts';
import { RARITY_COLOR, creatureTextKey, type Creature } from '../features/quests';
import { BoostArt } from '../ui/BoostArt';
import { CreatureArt } from '../ui/CreatureArt';
import { Button, Text, space, styles } from '../ui/kit';
import { Dialog } from '../ui/parts';

export function BoostRow({ item, onPress }: { item: BoostItem; onPress?: () => void }) {
  const { t } = useTranslation();
  const name = t(boostTextKey(item.key));
  const usable = isUsable(item);
  return (
    <Pressable
      accessibilityRole={onPress ? 'button' : undefined}
      accessibilityLabel={`${name}, ${t(`rarity-${item.rarity}`)}, ${t(boostKindTextKey(item.kind))}, ${t('boost-left', { count: item.count })}${usable ? '' : `. ${t('boost-unknown-note')}`}`}
      accessibilityState={{ disabled: !usable }}
      disabled={!onPress || !usable}
      onPress={onPress}
      style={[styles.sheet, { flexDirection: 'row', alignItems: 'center', gap: space.s3, padding: space.s3, borderLeftWidth: 4, borderLeftColor: RARITY_COLOR[item.rarity], opacity: usable ? 1 : 0.6 }]}
    >
      <BoostArt kind={item.kind} rarity={item.rarity} size={48} />
      <View style={{ flex: 1 }}>
        <Text style={styles.label}>{name}</Text>
        <Text style={styles.note}>{usable ? `${t(boostKindTextKey(item.kind))} · ${t('boost-left', { count: item.count })}` : t('boost-unknown-note')}</Text>
      </View>
    </Pressable>
  );
}

function Preview({ result, creature }: { result: BoostResult; creature: Creature }) {
  const { t } = useTranslation();
  const name = t(creatureTextKey(creature.species));
  const stat = result.stat ?? '';
  if (result.blocked) {
    return <Text accessibilityRole="alert">{t(blockedTextKey(result.blocked), { name, stat: t(statTextKey(stat)) })}</Text>;
  }
  return (
    <View style={{ gap: space.s1 }} accessible accessibilityLiveRegion="polite">
      {result.experience_gained > 0 ? <Text>{t('boost-preview-experience', { count: result.experience_gained })}</Text> : null}
      {result.leveled_up ? <Text style={styles.label}>{t('boost-preview-level', { from: result.level_before, to: result.level })}</Text> : null}
      {result.stat_gained > 0 ? <Text>{t('boost-preview-stat', { stat: t(statTextKey(stat)), count: result.stat_gained })}</Text> : null}
    </View>
  );
}

export function BoostDialog({ item: fixedItem, creature: fixedCreature, onClose }: { item?: string; creature?: string; onClose: () => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const [item, setItem] = useState<string | null>(fixedItem ?? null);
  const [species, setSpecies] = useState<string | null>(fixedCreature ?? null);
  const [preview, setPreview] = useState<BoostResult | null>(null);
  const [done, setDone] = useState<BoostResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void hub.boosts.load().then(() => hub.changed());
    if (hub.rewards.creatures === null) void hub.rewards.loadCreatures().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  // Ask the server what the use would do as soon as both are chosen.
  useEffect(() => {
    setPreview(null);
    setError(null);
    if (!item || !species) return;
    let current = true;
    hub.boosts.preview(item, species).then(
      (r) => current && setPreview(r),
      (e) => current && setError(describe(e, t, 'boost-error')),
    );
    return () => {
      current = false;
    };
  }, [item, species]); // eslint-disable-line react-hooks/exhaustive-deps

  const items = sortBoosts(hub.boosts.items);
  const creatures = (hub.rewards.creatures ?? []).filter((c) => c.count > 0);
  const chosenItem = items.find((i) => i.key === item);
  const chosenCreature = creatures.find((c) => c.species === species);

  const confirm = async () => {
    if (!item || !species) return;
    setBusy(true);
    setError(null);
    try {
      const result = await hub.boosts.use(item, species);
      await hub.rewards.loadCreatures();
      setDone(result);
    } catch (e) {
      setError(describe(e, t, 'boost-error'));
    } finally {
      setBusy(false);
      hub.changed();
    }
  };

  const name = chosenCreature ? t(creatureTextKey(chosenCreature.species)) : '';

  return (
    <Dialog visible title={t('boost-title')} error={error} onClose={onClose}>
      {done ? (
        <>
          <Text accessibilityRole="alert">{done.used ? t('boost-used', { name: t(creatureTextKey(done.species)), level: done.creature.level }) : t(blockedTextKey(done.blocked ?? ''), { name: t(creatureTextKey(done.species)), stat: t(statTextKey(done.stat ?? '')) })}</Text>
          <Button primary label={t('opening-done')} onPress={onClose} />
        </>
      ) : (
        <>
          {!item ? (
            <View style={{ gap: space.s2 }}>
              <Text style={styles.label}>{t('boost-pick-item')}</Text>
              {items.length === 0 ? <Text style={styles.note}>{t('boosts-empty-note')}</Text> : items.map((i) => <BoostRow key={i.key} item={i} onPress={() => setItem(i.key)} />)}
            </View>
          ) : chosenItem ? (
            <BoostRow item={chosenItem} />
          ) : null}

          {item && !species ? (
            <View style={{ gap: space.s2 }}>
              <Text style={styles.label}>{t('boost-pick-creature')}</Text>
              {creatures.map((c) => (
                <Pressable
                  key={c.species}
                  accessibilityRole="button"
                  accessibilityLabel={`${t(creatureTextKey(c.species))}, ${t('creature-level', { level: c.level })}`}
                  onPress={() => setSpecies(c.species)}
                  style={[styles.sheet, { flexDirection: 'row', alignItems: 'center', gap: space.s3, padding: space.s2 }]}
                >
                  <CreatureArt species={c.species} rarity={c.rarity} size={44} />
                  <Text style={[styles.label, { flex: 1 }]}>{t(creatureTextKey(c.species))}</Text>
                  <Text style={styles.note}>{t('creature-level', { level: c.level })}</Text>
                </Pressable>
              ))}
            </View>
          ) : chosenCreature ? (
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
              <CreatureArt species={chosenCreature.species} rarity={chosenCreature.rarity} size={56} />
              <Text style={styles.label}>
                {name} · {t('creature-level', { level: chosenCreature.level })}
              </Text>
            </View>
          ) : null}

          {item && species && chosenCreature ? (
            <>
              {preview ? <Preview result={preview} creature={chosenCreature} /> : error ? null : <Text style={styles.note}>{t('opening-working')}</Text>}
              <View style={styles.row}>
                <Button primary disabled={busy || !preview || !!preview.blocked} label={t('boost-confirm')} onPress={() => void confirm()} />
                <Button
                  label={t('onboarding-back')}
                  onPress={() => {
                    if (!fixedCreature) setSpecies(null);
                    else if (!fixedItem) setItem(null);
                    else onClose();
                  }}
                />
              </View>
            </>
          ) : (
            <Button label={t('action-dismiss')} onPress={onClose} />
          )}
        </>
      )}
    </Dialog>
  );
}


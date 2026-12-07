// The avatar: a preview, the base look, and the equipment the person found,
// by slot. Everything is chosen on the server, which checks it; this screen
// only asks. The same editor serves onboarding (the look only) and the avatar
// section of Home.

import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import {
  DEFAULT_LOOK,
  HAIR_COLORS,
  LOOK_PARTS,
  SKIN_COLORS,
  SLOTS,
  avatarFriends,
  equipmentTextKey,
  hasArt,
  lookTextKey,
  slotTextKey,
  sortEquipment,
  wornIn,
  type AvatarLook,
  type EquipmentItem,
  type LookPart,
  type Slot,
} from '../features/avatar';
import { RARITY_COLOR, creatureTextKey } from '../features/quests';
import { AvatarFigure } from '../ui/AvatarFigure';
import { CreatureArt } from '../ui/CreatureArt';
import { Button, Card, Choice, ErrorText, Text, colors, radius, space, styles } from '../ui/kit';
import { EmptyCard } from '../ui/parts';

/** Loads the avatar and the collection once, and again when asked. */
export function useAvatarData() {
  const hub = useHub();
  useEffect(() => {
    void hub.avatar.load().then(() => hub.changed());
    if (hub.rewards.creatures === null) void hub.rewards.loadCreatures().then(() => hub.changed());
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  return hub.avatar.data;
}

/** The avatar with a few creatures beside it: the companion first, then the latest found. */
export function AvatarWithFriends({ size = 120 }: { size?: number }) {
  const { t } = useTranslation();
  const hub = useHub();
  const data = hub.avatar.data;
  const friends = avatarFriends(hub.rewards.creatures);
  return (
    <View style={{ flexDirection: 'row', alignItems: 'flex-end', justifyContent: 'center', gap: space.s2 }}>
      <AvatarFigure look={data?.look ?? DEFAULT_LOOK} worn={data?.worn ?? []} size={size} label={t('avatar-a11y')} />
      {friends.length > 0 ? (
        <View style={{ gap: space.s1 }} accessible accessibilityLabel={t('avatar-friends-a11y', { names: friends.map((f) => t(creatureTextKey(f.species))).join(', ') })}>
          {friends.map((f) => (
            <CreatureArt key={f.species} species={f.species} rarity={f.rarity} size={Math.round(size * 0.36)} />
          ))}
        </View>
      ) : null}
    </View>
  );
}

/** The card of Today and the profile: the avatar and its friends, and the way to the editor. */
export function AvatarCard({ onOpen }: { onOpen: () => void }) {
  const { t } = useTranslation();
  useAvatarData();
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={t('avatar-edit')} onPress={onOpen} style={styles.sheet}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3 }}>
        <AvatarWithFriends size={96} />
        <View style={{ flex: 1, gap: space.s1 }}>
          <Text style={styles.label}>{t('avatar-title')}</Text>
          <Text style={styles.note}>{t('avatar-card-note')}</Text>
          <Text style={[styles.label, { color: colors.focus }]}>{t('avatar-edit')}</Text>
        </View>
      </View>
    </Pressable>
  );
}

function Swatch({ color, name, selected, onPress }: { color: string; name: string; selected: boolean; onPress: () => void }) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={name}
      accessibilityState={{ selected }}
      onPress={onPress}
      style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}
    >
      <View
        style={{
          width: 32,
          height: 32,
          borderRadius: 16,
          backgroundColor: color,
          borderWidth: selected ? 3 : 1,
          borderColor: selected ? colors.ink : colors.line,
        }}
      />
    </Pressable>
  );
}

function ItemTile({ item, worn, look, busy, onPress }: { item: EquipmentItem; worn: boolean; look: AvatarLook; busy: boolean; onPress: () => void }) {
  const { t } = useTranslation();
  const found = item.count > 0;
  const drawable = hasArt(item.key);
  const name = found ? t(equipmentTextKey(item.key)) : t('equipment-hidden');
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${name}, ${t(`rarity-${item.rarity}`)}${found ? `, ${worn ? t('equipment-worn') : t('equipment-not-worn')}` : ''}`}
      accessibilityState={{ selected: worn, disabled: !found || busy }}
      disabled={!found || busy}
      onPress={onPress}
      style={[
        styles.sheet,
        {
          width: 104,
          alignItems: 'center',
          gap: space.s1,
          padding: space.s2,
          borderTopWidth: 3,
          borderTopColor: found ? RARITY_COLOR[item.rarity] : colors.line,
          borderWidth: worn ? 2 : 0,
          borderColor: colors.ink,
        },
      ]}
    >
      {drawable ? (
        // A silhouette is the same drawing, dimmed, with the look of nobody in particular.
        <View style={{ opacity: found ? 1 : 0.25 }}>
          <AvatarFigure look={found ? look : DEFAULT_LOOK} worn={[{ slot: item.slot, item: item.key }]} size={64} />
        </View>
      ) : (
        <View style={{ width: 64, height: 77, alignItems: 'center', justifyContent: 'center', borderRadius: radius.large, backgroundColor: colors.sunken }}>
          <Text style={styles.label}>?</Text>
        </View>
      )}
      <Text style={[styles.note, { textAlign: 'center' }]}>{name}</Text>
      {found ? <Text style={styles.note}>{worn ? t('equipment-worn') : t('creature-count', { count: item.count })}</Text> : null}
    </Pressable>
  );
}

export function AvatarEditor({ lookOnly }: { lookOnly?: boolean }) {
  const { t } = useTranslation();
  const hub = useHub();
  const data = useAvatarData();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(describe(e, t, 'avatar-error'));
    } finally {
      setBusy(false);
      hub.changed();
    }
  };

  if (!data) {
    return <EmptyCard title={t('avatar-offline-title')} note={t('avatar-offline-note')} />;
  }

  const setPart = (part: LookPart, value: string) => void run(() => hub.avatar.setLook({ ...data.look, [part]: value }));
  const wear = (slot: Slot, item: string | null) => void run(() => hub.avatar.wear(slot, item));

  const colorOf = (part: LookPart, key: string) => (part === 'skin' ? SKIN_COLORS[key] : HAIR_COLORS[key]);

  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <AvatarWithFriends size={160} />
      </Card>

      <Card>
        <Text accessibilityRole="header" style={styles.label}>
          {t('avatar-look')}
        </Text>
        {LOOK_PARTS.map((part) => {
          const options = data.options[part];
          const swatches = part === 'skin' || part === 'hair_color';
          return (
            <View key={part} style={{ gap: space.s1 }}>
              <Text style={styles.note}>{t(`avatar-part-${part}`)}</Text>
              {swatches ? (
                <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
                  {options.map((key) => (
                    <Swatch key={key} color={colorOf(part, key) ?? colors.sunken} name={t(lookTextKey(part, key))} selected={data.look[part] === key} onPress={() => setPart(part, key)} />
                  ))}
                </View>
              ) : (
                <Choice value={data.look[part]} options={options.map((key) => ({ value: key, label: t(lookTextKey(part, key)) }))} onChange={(value) => setPart(part, value)} />
              )}
            </View>
          );
        })}
      </Card>

      {lookOnly
        ? null
        : SLOTS.map((slot) => {
            const items = sortEquipment(data.equipment, slot);
            const current = wornIn(data.worn, slot);
            return (
              <Card key={slot}>
                <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: space.s3 }}>
                  <Text accessibilityRole="header" style={styles.label}>
                    {t(slotTextKey(slot))}
                  </Text>
                  {current ? <Button small label={t('equipment-take-off')} a11y={t('equipment-take-off-a11y', { slot: t(slotTextKey(slot)) })} onPress={() => wear(slot, null)} /> : null}
                </View>
                {items.length === 0 ? (
                  <Text style={styles.note}>{t('equipment-none')}</Text>
                ) : (
                  <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 }}>
                    {items.map((item) => (
                      <ItemTile key={item.key} item={item} look={data.look} busy={busy} worn={current === item.key} onPress={() => wear(slot, current === item.key ? null : item.key)} />
                    ))}
                  </View>
                )}
              </Card>
            );
          })}
      {error ? <ErrorText>{error}</ErrorText> : null}
    </View>
  );
}

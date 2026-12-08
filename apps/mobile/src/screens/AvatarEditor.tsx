// The avatar: the 3D figure, its two free colours, the hair style and the
// clothes. What the person has unlocked comes from the server, which checks
// everything; this screen only asks. A locked item is shown, dimmed, so that the
// person sees what there is to find. The same editor serves onboarding (only
// what is free to everybody) and the avatar section of Home.

import { useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { describe } from '../api/errors';
import { AvatarPicture, HairPicture, ItemPicture } from '../avatar3d/pictures';
import { sortLightToDark } from '../avatar3d/colorOrder';
import { BrushStroke } from '../avatar3d/BrushStroke';
import { AVATAR_ITEMS, itemTexts, pieceOf } from '../avatar3d/items';
import { ItemTile } from '../avatar3d/ItemTile';
import { AvatarStage } from '../avatar3d/stage';
import { useHub } from '../data/hub';
import { DEFAULT_LOOK, STARTER_WORN, avatarFriends, isOwned, itemsOf, wornIn, type Slot, type WardrobeItem } from '../features/avatar';
import { creatureTextKey } from '../features/quests';
import { CreatureArt } from '../ui/CreatureArt';
import { Card, Choice, ErrorText, Text, colors, space, styles } from '../ui/kit';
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
      <AvatarPicture look={data?.look ?? DEFAULT_LOOK} worn={data?.worn ?? STARTER_WORN} size={size} label={t('avatar-a11y')} />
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
        <AvatarWithFriends size={84} />
        <View style={{ flex: 1, gap: space.s1 }}>
          <Text style={styles.label}>{t('avatar-title')}</Text>
          <Text style={styles.note}>{t('avatar-card-note')}</Text>
          <Text style={[styles.label, { color: colors.focus }]}>{t('avatar-edit')}</Text>
        </View>
      </View>
    </Pressable>
  );
}

/** The name of an item for a screen reader and the reveal of a chest: "Red hoodie". */
export function useItemName() {
  const { t } = useTranslation();
  return (id: string): string => {
    const texts = itemTexts(id);
    if (!texts) return t('avatar3d-unknown');
    const piece = t(texts.piece);
    if (!texts.colour) return piece;
    return t(id.endsWith('_stripes') ? 'avatar3d-item-name-striped' : 'avatar3d-item-name', { piece, colour: t(texts.colour) });
  };
}

function Swatches({ label, name, options, value, busy, onChange }: { label: string; name: string; options: string[]; value: string; busy: boolean; onChange: (color: string) => void }) {
  const { t } = useTranslation();
  // Light to dark, worked out from the colours, so a colour added later finds its place.
  const sorted = useMemo(() => sortLightToDark(options, (c) => c, (c) => c), [options]);
  return (
    <View style={styles.field}>
      <Text style={styles.label}>{label}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
        {sorted.map((color, i) => (
          <Pressable
            key={color}
            accessibilityRole="button"
            accessibilityLabel={t('avatar3d-color-a11y', { part: name, number: i + 1 })}
            accessibilityState={{ selected: color === value, disabled: busy }}
            disabled={busy}
            onPress={() => color !== value && onChange(color)}
            style={{ width: 46, height: 44, alignItems: 'center', justifyContent: 'center' }}
          >
            <BrushStroke color={color} edge={colors.line} ink={colors.ink} seed={i} selected={color === value} />
          </Pressable>
        ))}
      </View>
    </View>
  );
}

type ClothingSlot = Exclude<Slot, 'hair'>;
const CLOTHING: ClothingSlot[] = ['top', 'bottom', 'shoes'];

/** The items of a slot in rows by piece, the colours of each piece from light to dark. */
export function piecesOf(items: WardrobeItem[]): { piece: string; items: WardrobeItem[] }[] {
  const swatch = (item: WardrobeItem) => (AVATAR_ITEMS as Record<string, { swatch?: string }>)[item.key]?.swatch ?? '#808080';
  const pieces: { piece: string; items: WardrobeItem[] }[] = [];
  for (const item of items) {
    if (!(item.key in AVATAR_ITEMS)) continue;
    const piece = pieceOf(item.key);
    const row = pieces.find((p) => p.piece === piece);
    if (row) row.items.push(item);
    else pieces.push({ piece, items: [item] });
  }
  return pieces.map((p) => ({ piece: p.piece, items: sortLightToDark(p.items, swatch, (i) => i.key) }));
}

const grid = { flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 } as const;

export function AvatarEditor({ lookOnly }: { lookOnly?: boolean }) {
  const { t } = useTranslation();
  const hub = useHub();
  const data = useAvatarData();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [slot, setSlot] = useState<ClothingSlot>('top');
  const itemName = useItemName();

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

  const wear = (which: Slot, item: string | null) => void run(() => hub.avatar.wear(which, item));
  // In onboarding only what is free to everybody is offered.
  const shown = (items: WardrobeItem[]) => (lookOnly ? items.filter((i) => i.default_unlocked) : items);
  const tile = (item: WardrobeItem, picture: React.ReactNode) => {
    const name = itemName(item.key);
    const owned = isOwned(data, item.key);
    return (
      <ItemTile key={item.key} label={owned ? name : t('avatar3d-locked-a11y', { name })} selected={wornIn(data.worn, item.slot) === item.key} locked={!owned} onPress={() => wear(item.slot, item.key)}>
        {picture}
      </ItemTile>
    );
  };

  const hair = shown(itemsOf(data, 'hair')).filter((i) => i.key in AVATAR_ITEMS);
  const clothes = piecesOf(shown(itemsOf(data, slot)));
  const hasLocked = !lookOnly && data.items.some((i) => !i.owned);

  return (
    <View style={{ gap: space.s4 }}>
      <Card>
        <AvatarStage look={data.look} worn={data.worn} />
        <AvatarFriendsRow />
      </Card>

      <Card>
        <View style={styles.field}>
          <Text accessibilityRole="header" style={styles.label}>
            {t('avatar3d-hair')}
          </Text>
          <View style={grid}>
            {hair.map((item) =>
              tile(item, <HairPicture item={item.key} hairColor={data.look.hair_color} skin={data.look.skin} size={60} />),
            )}
          </View>
        </View>
        <Swatches label={t('avatar3d-hair-color')} name={t('avatar3d-hair-color')} options={data.options.hair_color} value={data.look.hair_color} busy={busy} onChange={(c) => void run(() => hub.avatar.setLook({ ...data.look, hair_color: c }))} />
        <Swatches label={t('avatar3d-skin')} name={t('avatar3d-skin')} options={data.options.skin} value={data.look.skin} busy={busy} onChange={(c) => void run(() => hub.avatar.setLook({ ...data.look, skin: c }))} />
      </Card>

      <Card>
        <Text accessibilityRole="header" style={styles.label}>
          {t('avatar3d-clothes')}
        </Text>
        <Choice value={slot} options={CLOTHING.map((value) => ({ value, label: t(`avatar3d-${value}`) }))} onChange={setSlot} />
        {slot === 'shoes' ? (
          <View style={grid}>
            <ItemTile label={t('avatar3d-shoes-none')} caption={t('avatar3d-shoes-none')} selected={wornIn(data.worn, 'shoes') === null} onPress={() => wear('shoes', null)} />
          </View>
        ) : null}
        {clothes.map(({ piece, items }) => (
          <View key={piece} style={{ gap: space.s1 }}>
            <Text style={styles.note}>{t(`avatar3d-${slot}-${piece}`)}</Text>
            <View style={grid}>{items.map((item) => tile(item, <ItemPicture item={item.key} size={60} />))}</View>
          </View>
        ))}
        {hasLocked ? <Text style={styles.note}>{t('avatar3d-locked-hint')}</Text> : null}
      </Card>
      {error ? <ErrorText>{error}</ErrorText> : null}
    </View>
  );
}

/** The creatures beside the avatar, under the stage. */
function AvatarFriendsRow() {
  const { t } = useTranslation();
  const hub = useHub();
  const friends = avatarFriends(hub.rewards.creatures);
  if (friends.length === 0) return null;
  return (
    <View
      style={{ flexDirection: 'row', justifyContent: 'center', gap: space.s2 }}
      accessible
      accessibilityLabel={t('avatar-friends-a11y', { names: friends.map((f) => t(creatureTextKey(f.species))).join(', ') })}
    >
      {friends.map((f) => (
        <CreatureArt key={f.species} species={f.species} rarity={f.rarity} size={44} />
      ))}
    </View>
  );
}


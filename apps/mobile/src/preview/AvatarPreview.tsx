// A look at the 3D avatar before it is part of the app: nothing is saved, and
// nothing here talks to the server or to the flat avatar.

import { useFonts } from 'expo-font';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ScrollView, useColorScheme, useWindowDimensions, View } from 'react-native';

import '../i18n';
import { applyScheme, Choice, ErrorText, fontFiles, Heading, Pressable, Text, colors, space, styles } from '../ui/kit';
import { AvatarScene, type Figure, type Look } from './AvatarScene';
import { BrushStroke } from './BrushStroke';
import { ItemTile } from './ItemTile';
import { AvatarItem } from './items';
import { manifest } from './models';
import { createThumbnails, type Item } from './thumbnails';

const itemsOf = (slot: string) => manifest.items.filter((item) => item.slot === slot);
function Swatches({ label, options, value, onChange }: { label: string; options: string[]; value: string; onChange: (color: string) => void }) {
  const { t } = useTranslation();
  return (
    <View style={styles.field}>
      <Text style={styles.label}>{label}</Text>
      <View style={{ flexDirection: 'row', flexWrap: 'wrap' }}>
        {options.map((color, i) => (
          <Pressable
            key={color}
            accessibilityRole="button"
            accessibilityLabel={t('avatar3d-color-a11y', { part: label, number: i + 1 })}
            accessibilityState={{ selected: color === value }}
            onPress={() => onChange(color)}
            style={{ width: 46, height: 44, alignItems: 'center', justifyContent: 'center' }}
          >
            <BrushStroke color={color} edge={colors.line} ink={colors.ink} seed={i} selected={color === value} />
          </Pressable>
        ))}
      </View>
    </View>
  );
}

// Only to show how a locked item looks; nothing here is earned or saved.
const LOCKED = new Set<string>([
  AvatarItem.TopTankBlack,
  AvatarItem.TopBunnyTshirtStripes,
  AvatarItem.TopHoodieStripes,
  AvatarItem.TopOpenHoodie,
  AvatarItem.TopOpenHoodieGrey,
  AvatarItem.TopOpenHoodieOrange,
  AvatarItem.TopOpenHoodieTeal,
  AvatarItem.BottomJeansOlive,
  AvatarItem.ShoesBabyLilac,
  AvatarItem.ShoesSneakersNavy,
  AvatarItem.ShoesSneakersBlack,
]);

type Slot = 'top' | 'bottom' | 'shoes';

const grid = { flexDirection: 'row', flexWrap: 'wrap', gap: space.s2 } as const;

/** Every piece in every colour is its own tile, one slot at a time. */
function Wardrobe({ look, pictures, onWear }: { look: Look; pictures: Map<string, string>; onWear: (slot: Slot, id: string) => void }) {
  const { t } = useTranslation();
  const [slot, setSlot] = useState<Slot>('top');
  const name = (item: Item) => {
    const piece = item.variantOf ?? item.id;
    const number = itemsOf(slot).filter((one) => (one.variantOf ?? one.id) === piece).indexOf(item) + 1;
    return t('avatar3d-color-a11y', { part: t(`avatar3d-${slot}-${piece}`), number });
  };
  return (
    <View style={styles.field}>
      <Text style={styles.label}>{t('avatar3d-clothes')}</Text>
      <Choice value={slot} options={(['top', 'bottom', 'shoes'] as const).map((value) => ({ value, label: t(`avatar3d-${value}`) }))} onChange={setSlot} />
      <View style={grid}>
        {slot === 'shoes' ? (
          <ItemTile label={t('avatar3d-shoes-none')} caption={t('avatar3d-shoes-none')} selected={look.shoes === ''} onPress={() => onWear('shoes', '')} />
        ) : null}
        {itemsOf(slot).map((item) => (
          <ItemTile
            key={item.id}
            picture={pictures.get(item.id)}
            label={LOCKED.has(item.id) ? t('avatar3d-locked-a11y', { name: name(item) }) : name(item)}
            selected={look[slot] === item.id}
            locked={LOCKED.has(item.id)}
            onPress={() => onWear(slot, item.id)}
          />
        ))}
      </View>
    </View>
  );
}

export default function AvatarPreview() {
  const { t } = useTranslation();
  const [fontsReady] = useFonts(fontFiles);
  applyScheme(useColorScheme() === 'dark' ? 'dark' : 'light');
  const { width, height } = useWindowDimensions();
  const wide = width >= 760;

  const [look, setLook] = useState<Look>({
    hair: itemsOf('hair')[0].id,
    face: itemsOf('face')[0].id,
    top: itemsOf('top')[0].id,
    bottom: itemsOf('bottom')[0].id,
    shoes: '',
    hairColor: manifest.colors.hair.default,
    skin: manifest.colors.skin.default,
  });
  const set = (part: keyof Look) => (value: string) => setLook((old) => ({ ...old, [part]: value }));
  const [figure, setFigure] = useState<Figure | null>(null);
  const [broken, setBroken] = useState(false);
  const failed = useCallback(() => setBroken(true), []);

  const thumbnails = useMemo(() => (figure ? createThumbnails(figure) : null), [figure]);
  useEffect(() => () => thumbnails?.dispose(), [thumbnails]);
  const clothes = useMemo(
    () => new Map(thumbnails ? manifest.items.filter((item) => item.swatch).map((item) => [item.id, thumbnails.clothing(item)]) : []),
    [thumbnails],
  );
  // Every style shows the chosen colour.
  const hairstyles = useMemo(
    () => new Map(thumbnails ? itemsOf('hair').map((item) => [item.id, thumbnails.hair(item, look.hairColor, look.skin, itemsOf('face')[0])]) : []),
    [thumbnails, look.hairColor, look.skin],
  );

  if (!fontsReady) return null;

  return (
    <View style={{ flex: 1, height, flexDirection: wide ? 'row' : 'column', backgroundColor: colors.background }}>
      <View style={wide ? { flex: 1 } : { height: height * 0.5 }}>
        <AvatarScene look={look} onReady={setFigure} onError={failed} />
      </View>
      <View style={wide ? { width: 360 } : { flex: 1 }}>
        <ScrollView contentContainerStyle={{ padding: space.s5, gap: space.s4 }}>
        <Heading>{t('avatar3d-title')}</Heading>
        <Text style={styles.note}>{t('avatar3d-hint')}</Text>
        {!figure && !broken ? <Text style={styles.meta}>{t('avatar3d-loading')}</Text> : null}
        {broken ? <ErrorText>{t('avatar3d-error')}</ErrorText> : null}
        <View style={styles.field}>
          <Text style={styles.label}>{t('avatar3d-hair')}</Text>
          <View style={grid}>
            {itemsOf('hair').map((item) => (
              <ItemTile key={item.id} picture={hairstyles.get(item.id)} label={t(`avatar3d-hair-${item.id}`)} selected={look.hair === item.id} onPress={() => set('hair')(item.id)} />
            ))}
          </View>
        </View>
        <Swatches label={t('avatar3d-hair-color')} options={manifest.colors.hair.options} value={look.hairColor} onChange={set('hairColor')} />
        <Swatches label={t('avatar3d-skin')} options={manifest.colors.skin.options} value={look.skin} onChange={set('skin')} />
        <Wardrobe look={look} pictures={clothes} onWear={(slot, id) => set(slot)(id)} />
        </ScrollView>
      </View>
    </View>
  );
}

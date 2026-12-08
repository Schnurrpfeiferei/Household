// A look at the 3D avatar before it is part of the app: nothing is saved, and
// nothing here talks to the server or to the flat avatar.

import { useFonts } from 'expo-font';
import { useCallback, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ScrollView, useColorScheme, useWindowDimensions, View } from 'react-native';

import '../i18n';
import { applyScheme, Button, Choice, ErrorText, fontFiles, Heading, Pressable, Text, colors, radius, space, styles } from '../ui/kit';
import { AvatarScene, type Look } from './AvatarScene';
import { manifest } from './models';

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
            style={{ width: 44, height: 44, alignItems: 'center', justifyContent: 'center' }}
          >
            <View
              style={{
                width: 32,
                height: 32,
                borderRadius: radius.pill,
                backgroundColor: color,
                borderWidth: color === value ? 3 : 1,
                borderColor: color === value ? colors.ink : colors.line,
              }}
            />
          </Pressable>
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
    hairColor: manifest.colors.hair.default,
    skin: manifest.colors.skin.default,
  });
  const set = (part: keyof Look) => (value: string) => setLook((old) => ({ ...old, [part]: value }));
  const [waving, setWaving] = useState(true);
  const [state, setState] = useState<'loading' | 'ready' | 'error'>('loading');
  const ready = useCallback(() => setState('ready'), []);
  const failed = useCallback(() => setState('error'), []);

  if (!fontsReady) return null;

  return (
    <View style={{ flex: 1, height, flexDirection: wide ? 'row' : 'column', backgroundColor: colors.background }}>
      <View style={wide ? { flex: 1 } : { height: height * 0.5 }}>
        <AvatarScene look={look} waving={waving} onReady={ready} onError={failed} />
      </View>
      <View style={wide ? { width: 360 } : { flex: 1 }}>
        <ScrollView contentContainerStyle={{ padding: space.s5, gap: space.s4 }}>
        <Heading>{t('avatar3d-title')}</Heading>
        <Text style={styles.note}>{t('avatar3d-hint')}</Text>
        {state === 'loading' ? <Text style={styles.meta}>{t('avatar3d-loading')}</Text> : null}
        {state === 'error' ? <ErrorText>{t('avatar3d-error')}</ErrorText> : null}
        <Choice
          label={t('avatar3d-hair')}
          value={look.hair}
          options={itemsOf('hair').map((item) => ({ value: item.id, label: t(`avatar3d-hair-${item.id}`) }))}
          onChange={set('hair')}
        />
        <Swatches label={t('avatar3d-hair-color')} options={manifest.colors.hair.options} value={look.hairColor} onChange={set('hairColor')} />
        <Swatches label={t('avatar3d-skin')} options={manifest.colors.skin.options} value={look.skin} onChange={set('skin')} />
        <Choice
          label={t('avatar3d-face')}
          value={look.face}
          options={itemsOf('face').map((item) => ({ value: item.id, label: t(`avatar3d-face-${item.label}`) }))}
          onChange={set('face')}
        />
        <Button primary={state === 'ready'} label={waving ? t('avatar3d-stop') : t('avatar3d-wave')} disabled={state !== 'ready'} onPress={() => setWaving((on) => !on)} />
        </ScrollView>
      </View>
    </View>
  );
}

// The world on a phone (#159, #160): until native 3D (expo-gl) is measured on a device, a phone shows the island as a
// still scene with the avatar picture and the buildings as buttons, so the shortcuts work everywhere.
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { AvatarPicture } from '../avatar3d/pictures';
import { DEFAULT_LOOK, STARTER_WORN } from '../features/avatar';
import { Text, colors, radius, space, styles } from '../ui/kit';
import type { WorldViewProps } from './WorldView';

export function WorldView({ map, look = DEFAULT_LOOK, worn = STARTER_WORN, height, onEnter, chest = null }: WorldViewProps) {
  const { t } = useTranslation();
  return (
    <View style={{ height, borderRadius: radius.large, backgroundColor: colors['world-wash'], padding: space.s4, gap: space.s3, justifyContent: 'space-between' }}>
      <View style={{ alignItems: 'center', flex: 1, justifyContent: 'center' }}>
        <AvatarPicture look={look} worn={worn} size={Math.min(160, height / 2)} label={t('avatar-a11y')} />
      </View>
      <View style={[styles.row, { flexWrap: 'wrap', justifyContent: 'center' }]}>
        {[...(chest ? [{ key: 'chest' as const }] : []), ...map.places].map((p) => (
          <Pressable
            key={p.key}
            accessibilityRole="button"
            accessibilityLabel={t('world-enter', { place: t(`world-place-${p.key}`) })}
            onPress={() => onEnter(p.key)}
            style={{ minHeight: 48, paddingHorizontal: space.s4, borderRadius: 24, backgroundColor: colors.surface, justifyContent: 'center' }}
          >
            <Text style={styles.name}>{t(`world-place-${p.key}`)}</Text>
          </Pressable>
        ))}
      </View>
    </View>
  );
}

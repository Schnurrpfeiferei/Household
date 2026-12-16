// The world on a phone (#159, #160, #253): until native 3D (expo-gl) is measured on a device, a phone shows the
// island as a still, full-screen scene with the avatar, and a waiting chest to open. No feature buttons.
import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { AvatarPicture } from '../avatar3d/pictures';
import { DEFAULT_LOOK, STARTER_WORN } from '../features/avatar';
import { Icon, Text, colors, space, styles } from '../ui/kit';
import type { WorldViewProps } from './WorldView';

export function WorldView({ map, look = DEFAULT_LOOK, worn = STARTER_WORN, onClose, onEnter, chest = null }: WorldViewProps) {
  const { t } = useTranslation();
  return (
    <View accessibilityLabel={t('world-a11y')} style={{ flex: 1, backgroundColor: colors['world-wash'], padding: space.s4, paddingTop: space.s7, paddingBottom: space.s7 }}>
      {onClose ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-close')}
          onPress={onClose}
          hitSlop={8}
          style={{ width: 40, height: 40, borderRadius: 20, backgroundColor: 'rgba(255,255,255,0.7)', alignItems: 'center', justifyContent: 'center' }}
        >
          <Icon name="close" size={20} color="#1d2433" />
        </Pressable>
      ) : null}
      <View style={{ alignItems: 'center', flex: 1, justifyContent: 'center' }}>
        <AvatarPicture look={look} worn={worn} size={200} label={t('avatar-a11y')} />
      </View>
      {chest ? (
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={t('world-action-chest')}
          onPress={() => onEnter({ key: 'chest', at: map.chest })}
          style={{ alignSelf: 'center', minHeight: 48, paddingHorizontal: space.s5, borderRadius: 24, backgroundColor: colors.surface, justifyContent: 'center' }}
        >
          <Text style={styles.name}>{t('world-action-chest')}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

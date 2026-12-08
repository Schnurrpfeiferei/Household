// The big figure of the editor on a phone: the still picture, large (decision 175).
// It does not wave or turn, so "reduce motion" has nothing to switch off.

import { useTranslation } from 'react-i18next';
import { View, useWindowDimensions } from 'react-native';

import { DEFAULT_LOOK, STARTER_WORN, type AvatarLook, type Worn } from '../features/avatar';
import { colors, radius } from '../ui/kit';
import { AvatarPicture } from './pictures';

export function AvatarStage({ look = DEFAULT_LOOK, worn = STARTER_WORN, height = 320 }: { look?: AvatarLook; worn?: Worn[]; height?: number }) {
  const { t } = useTranslation();
  const { width } = useWindowDimensions();
  const size = Math.min(width - 64, Math.round((height - 16) / 1.4));
  return (
    <View style={{ height, borderRadius: radius.large, backgroundColor: colors.sunken, alignItems: 'center', justifyContent: 'center' }}>
      <AvatarPicture look={look} worn={worn} size={size} label={t('avatar-a11y')} />
    </View>
  );
}

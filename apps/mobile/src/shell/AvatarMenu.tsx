// The avatar menu (#151, #157): a bottom sheet with the space switch and the
// places that are not tabs (World, Avatar, Quests, Items, Creatures, Chests and Settings; #181, #183, #187). It opens from the avatar at the top left of every screen.

import { useTranslation } from 'react-i18next';
import { Pressable, View } from 'react-native';

import { avatarSplit } from '../region';
import { sameSpace, type Space } from '../offline/collection';
import { GAME_ROUTES, HOUSEHOLD_FOCUS, type RouteName } from '../nav';
import { AvatarStack, type Person } from '../ui/Avatar';
import { BottomSheet, ListRow, SpaceChip } from '../ui/design';
import { Icon, colors, radius, size, space, styles, Text } from '../ui/kit';
import type tokens from '../ui/tokens.json';
import type { SpaceOption } from './spaces';

const PLACES: { route: RouteName; icon: keyof typeof tokens.icons; label: string }[] = [
  { route: 'world', icon: 'world', label: 'area-world' },
  { route: 'avatar', icon: 'profile', label: 'home-section-avatar' },
  { route: 'quests', icon: 'star', label: 'rewards-tab-quests' },
  { route: 'items', icon: 'bag', label: 'rewards-tab-items' },
  { route: 'creatures', icon: 'paw', label: 'rewards-tab-creatures' },
  { route: 'chests', icon: 'chest', label: 'rewards-tab-chests' },
  { route: 'dungeons', icon: 'dungeon', label: 'screen-dungeons' },
  { route: 'online', icon: 'people', label: 'screen-online' },
  { route: 'settings', icon: 'settings', label: 'screen-settings' },
];

export function AvatarMenu({
  visible,
  onClose,
  spaces,
  current,
  peopleOf,
  onSpace,
  onOpen,
  onNewHousehold,
}: {
  visible: boolean;
  onClose: () => void;
  spaces: SpaceOption[];
  current: Space;
  peopleOf: (s: Space) => Person[];
  onSpace: (s: Space) => void;
  onOpen: (route: RouteName) => void;
  onNewHousehold: () => void;
}) {
  const { t } = useTranslation();
  return (
    <BottomSheet visible={visible} title={t('menu-title')} closeLabel={t('action-close')} onClose={onClose}>
      <Text style={styles.label}>{t('space-switch')}</Text>
      <View style={{ gap: space.s1 }}>
        {spaces.map(({ space: s, label }) => {
          const selected = sameSpace(s, current);
          const people = peopleOf(s);
          const { shown, extra } = avatarSplit(people.length);
          return (
            <Pressable
              key={s.kind === 'personal' ? 'personal' : s.id}
              accessibilityRole="button"
              accessibilityLabel={t('space-current', { name: label })}
              accessibilityState={{ selected }}
              onPress={() => onSpace(s)}
              style={{ minHeight: size.touch + space.s2, flexDirection: 'row', alignItems: 'center', gap: space.s3, paddingHorizontal: space.s3, borderRadius: radius.medium, backgroundColor: selected ? colors.sunken : 'transparent' }}
            >
              <AvatarStack people={people.slice(0, shown)} extra={extra} size={28} />
              <View style={{ flex: 1 }}>
                <SpaceChip name={label} space={s} />
              </View>
              {selected ? <Icon name="tick" size={18} /> : null}
            </Pressable>
          );
        })}
        <Pressable accessibilityRole="button" onPress={onNewHousehold} style={{ minHeight: size.touch, flexDirection: 'row', alignItems: 'center', gap: space.s3, paddingHorizontal: space.s3 }}>
          <Icon name="plus" size={18} color={colors['ink-soft']} />
          <Text style={styles.muted}>{t('space-new')}</Text>
        </Pressable>
      </View>
      <View style={{ height: 1, backgroundColor: colors.line, marginVertical: space.s1 }} />
      <View>
        {PLACES.filter((p) => !HOUSEHOLD_FOCUS || !GAME_ROUTES.includes(p.route)).map((p) => (
          <ListRow key={p.route} icon={p.icon} title={t(p.label)} onPress={() => onOpen(p.route)} />
        ))}
      </View>
    </BottomSheet>
  );
}

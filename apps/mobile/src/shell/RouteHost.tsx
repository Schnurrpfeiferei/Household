// One screen of a tab's stack. It owns the screen's dock (add button, search
// and filters the screen offers with `useDock`), draws the header with the
// avatar menu, the title and the space chip, keeps its scroll position while
// hidden, and on iOS goes back with a swipe from the left edge.

import { useEffect, useRef, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Animated, PanResponder, Platform, Pressable, ScrollView, View, type ScrollViewInstance } from 'react-native';

import type { Space } from '../offline/collection';
import { DockProvider, useDockState } from '../ui/dock';
import { BottomActions, ChipFilter, SpaceChip, type BottomAction } from '../ui/design';
import { useEnter, useReducedMotion, type Enter } from '../ui/motion';
import { Icon, IconButton, Text, TextInput, colors, focusBorder, radius, size, space, styles, useFocusRing } from '../ui/kit';

export function RouteHost({
  visible,
  title,
  canBack,
  onBack,
  avatar,
  onMenu,
  spaceName,
  space: current,
  children,
  scroll = true,
  footer,
  enter = 'none',
}: {
  visible: boolean;
  title: string;
  canBack: boolean;
  onBack: () => void;
  avatar: ReactNode;
  onMenu: () => void;
  spaceName: string;
  space: Space;
  children: ReactNode;
  /** False for screens that fill the space themselves (the world). */
  scroll?: boolean;
  /** Bottom actions of the screen, drawn above the tab bar. */
  footer?: ReactNode;
  /** How the screen comes into view when it turns visible (#189). */
  enter?: Enter;
}) {
  const { t } = useTranslation();
  const dock = useDockState();
  const { offer } = dock;
  const ref = useRef<ScrollViewInstance>(null);
  const y = useRef(0);
  const entrance = useEnter(visible, enter, useReducedMotion());
  const [searching, ring] = useFocusRing();

  // A hidden screen keeps its place; it comes back where it was left.
  useEffect(() => {
    if (visible && y.current > 0) ref.current?.scrollTo({ y: y.current, animated: false });
  }, [visible]);

  // iOS: a swipe from the left edge goes back, like a navigation stack.
  const swipe = useRef(
    PanResponder.create({
      onMoveShouldSetPanResponder: (e, g) => g.dx > 12 && Math.abs(g.dy) < 20 && e.nativeEvent.pageX - g.dx < 24,
      onPanResponderRelease: (_e, g) => {
        if (g.dx > 80) onBackRef.current();
      },
    }),
  ).current;
  const onBackRef = useRef(onBack);
  onBackRef.current = onBack;

  const header = (
    <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s3, minHeight: size.touch }}>
      {/* A sub-screen shows back and its title; the avatar menu lives on the tab roots (#199). */}
      {canBack ? (
        <IconButton icon="back" label={t('action-back')} onPress={onBack} />
      ) : (
        <Pressable accessibilityRole="button" accessibilityLabel={t('menu-open')} onPress={onMenu} hitSlop={4} style={{ minWidth: size.touch, minHeight: size.touch, justifyContent: 'center' }}>
          {avatar}
        </Pressable>
      )}
      <View style={{ flex: 1, gap: 2 }}>
        <Text accessibilityRole="header" numberOfLines={canBack ? 1 : 2} style={[styles.heading, canBack && { fontSize: 24, lineHeight: 28 }]}>
          {title}
        </Text>
        <Pressable accessibilityRole="button" accessibilityLabel={t('space-current', { name: spaceName })} onPress={onMenu} hitSlop={8}>
          <SpaceChip name={spaceName} space={current} compact />
        </Pressable>
      </View>
    </View>
  );

  const tools =
    offer.searchLabel || offer.filters ? (
      <View style={{ gap: space.s2 }}>
        {offer.searchLabel ? (
          <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s2, minHeight: size.touch, borderRadius: radius.pill, backgroundColor: colors.surface, borderWidth: 1.5, borderColor: colors.control, paddingHorizontal: space.s4, ...focusBorder(searching) }}>
            <Icon name="search" size={18} color={colors['ink-soft']} />
            <TextInput {...ring} accessibilityLabel={offer.searchLabel} placeholder={offer.searchLabel} value={dock.search} onChangeText={dock.setSearch} style={{ flex: 1, minHeight: size.touch }} autoCapitalize="none" />
          </View>
        ) : null}
        {offer.filters ? (
          <ChipFilter label={offer.filterLabel ?? offer.searchLabel ?? ''} value={dock.filter ?? offer.filters[0].value} options={offer.filters} onChange={dock.setFilter} />
        ) : null}
      </View>
    ) : null;

  // One add button per screen (#190): the screen's own add is a labelled main action at the
  // bottom, next to its other actions, instead of a second round + above the tab bar's.
  const onAdd = offer.onAdd;
  const actions: BottomAction[] = [
    ...(offer.actions ?? []).map((a) => ({ ...a, primary: onAdd ? false : a.primary }) as BottomAction),
    ...(onAdd ? [{ key: 'add', label: offer.addLabel ?? t('nav-add'), icon: 'plus' as const, primary: true, onPress: onAdd }] : []),
  ];

  const content = (
    <View style={{ gap: space.s4 }}>
      {header}
      {tools}
      {children}
    </View>
  );

  return (
    <DockProvider value={dock}>
      <Animated.View style={[{ flex: 1, display: visible ? 'flex' : 'none' }, entrance]} {...(Platform.OS === 'ios' && canBack ? swipe.panHandlers : {})}>
        {scroll ? (
          <ScrollView
            ref={ref}
            style={{ flex: 1 }}
            onScroll={(e) => {
              y.current = e.nativeEvent.contentOffset.y;
            }}
            scrollEventThrottle={64}
            contentContainerStyle={{ padding: size.gutter, paddingBottom: space.s8 + space.s7, width: '100%', maxWidth: size.column, alignSelf: 'center' }}
            keyboardShouldPersistTaps="handled"
          >
            {content}
          </ScrollView>
        ) : (
          <View style={{ flex: 1 }}>
            <View style={{ padding: size.gutter, paddingBottom: 0 }}>{header}</View>
            <View style={{ flex: 1 }}>{children}</View>
          </View>
        )}
        {footer ?? (actions.length ? <BottomActions actions={actions} /> : null)}
      </Animated.View>
    </DockProvider>
  );
}

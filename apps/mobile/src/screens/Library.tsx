// The Library (#157): notes, contacts, inventory, wishlists and documents as tiles, and one search across them.
import { useTranslation } from 'react-i18next';
import { Pressable, View, useWindowDimensions } from 'react-native';

import { useHub } from '../data/hub';
import type { RouteName } from '../nav';
import type { Space } from '../offline/collection';
import { EmptyState, ListRow } from '../ui/design';
import { useDock } from '../ui/dock';
import { Icon, Text, colors, radius, space as gap, styles } from '../ui/kit';
import tokens from '../ui/tokens.json';

type IconName = keyof typeof tokens.icons;
import { RowsCard } from '../ui/parts';

export const LIBRARY: { route: RouteName; icon: IconName; title: string }[] = [
  { route: 'notes', icon: 'note', title: 'home-section-notes' },
  { route: 'contacts', icon: 'profile', title: 'home-section-contacts' },
  { route: 'inventory', icon: 'home', title: 'home-section-inventory' },
  { route: 'wishlists', icon: 'star', title: 'home-section-wishlists' },
  { route: 'documents', icon: 'file', title: 'home-section-documents' },
];

/** At most this many hits are shown for each kind. */
const PER_KIND = 5;

export function LibraryScreen({ space, onOpen }: { space: Space; onOpen: (route: RouteName, params?: Record<string, string>) => void }) {
  const { t } = useTranslation();
  const hub = useHub();
  const { width } = useWindowDimensions();
  const { search } = useDock({ searchLabel: t('library-search') });
  const query = search.trim();

  const counts: Partial<Record<RouteName, number>> = {
    notes: hub.notes.rows(space, '', false).length,
    contacts: hub.contacts.rows(space, '', false).total,
    inventory: hub.inventory.rows(space, '', false).total,
    wishlists: hub.wishes.sections(space, '', false).reduce((n, s) => n + s.wishes.length, 0),
  };

  if (query) {
    const hits: { route: RouteName; id: string; title: string; meta: string | null }[] = [
      ...hub.notes
        .rows(space, query, false)
        .slice(0, PER_KIND)
        .map((n) => ({ route: 'notes' as RouteName, id: n.id, title: n.heading, meta: n.snippet })),
      ...hub.contacts
        .rows(space, query, false)
        .rows.slice(0, PER_KIND)
        .map((c) => ({ route: 'contacts' as RouteName, id: c.id, title: c.contact.name, meta: c.contact.role ?? null })),
      ...hub.inventory
        .rows(space, query, false)
        .rows.slice(0, PER_KIND)
        .map((i) => ({ route: 'inventory' as RouteName, id: i.id, title: i.name, meta: i.place })),
      ...hub.wishes
        .sections(space, query, false)
        .flatMap((s) => s.wishes.map((w) => ({ route: 'wishlists' as RouteName, id: w.id, title: w.title, meta: s.name })))
        .slice(0, PER_KIND),
    ];
    if (hits.length === 0) return <EmptyState icon="library" title={t('library-no-match-title')} note={t('library-no-match-note')} />;
    return (
      <RowsCard>
        {hits.map((h) => (
          <ListRow
            key={`${h.route}-${h.id}`}
            icon={LIBRARY.find((l) => l.route === h.route)?.icon}
            title={h.title}
            meta={[t(LIBRARY.find((l) => l.route === h.route)?.title ?? ''), h.meta].filter(Boolean).join(' · ')}
            onPress={() => onOpen(h.route, { open: h.id })}
          />
        ))}
      </RowsCard>
    );
  }

  const columns = width >= 700 ? 3 : 2;
  return (
    <View style={{ flexDirection: 'row', flexWrap: 'wrap', gap: gap.s3 }}>
      {LIBRARY.map((l) => {
        const count = counts[l.route];
        return (
          <Pressable
            key={l.route}
            accessibilityRole="button"
            accessibilityLabel={count === undefined ? t(l.title) : `${t(l.title)}, ${count}`}
            onPress={() => onOpen(l.route)}
            style={({ pressed }) => ({
              // Every tile has the same width, also the last one of an odd row (#308).
              width: `${100 / columns - 3}%`,
              minHeight: 112,
              padding: gap.s4,
              gap: gap.s2,
              justifyContent: 'space-between',
              borderRadius: radius.medium,
              backgroundColor: colors['home-wash'],
              opacity: pressed ? 0.8 : 1,
            })}
          >
            <Icon name={l.icon} color={colors.home} />
            <Text style={styles.subheading}>{t(l.title)}</Text>
            <Text style={styles.meta}>{count !== undefined ? t('library-count', { count }) : t('library-documents-note')}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

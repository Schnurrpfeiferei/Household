import { useTranslation } from 'react-i18next';
import { View } from 'react-native';

import { api, type Profile } from '../api/client';
import { describe } from '../api/errors';
import { useHub } from '../data/hub';
import { UNIT_SYSTEMS } from '../features/scaling';
import { CURRENCIES, FORMAT_LOCALES, LANGUAGES, WEEKDAYS } from '../region';
import { Choice, Text, styles } from '../ui/kit';

/** Language and region. Changes are saved right away; an empty value goes back to the device's. */
export function RegionForm({
  onLanguage,
  onError,
}: {
  onLanguage: (code: string | null) => void;
  onError: (text: string) => void;
}) {
  const { t } = useTranslation();
  const hub = useHub();
  const profile = hub.profile;

  const save = async (patch: Partial<Profile>) => {
    try {
      hub.profile = await api.updateProfile(patch);
      hub.changed();
      if ('language' in patch) onLanguage(patch.language || null);
    } catch (e) {
      onError(describe(e, t, 'error-save-profile'));
    }
  };

  return (
    <View style={{ gap: 12 }}>
      <Text style={styles.label}>{t('profile-region')}</Text>
      <Text style={styles.muted}>{t('profile-region-note')}</Text>
      <Choice
        label={t('region-language')}
        value={profile.language ?? ''}
        options={[{ value: '', label: t('region-use-device') }, ...LANGUAGES.map((l) => ({ value: l.code as string, label: l.name }))]}
        onChange={(language) => void save({ language })}
      />
      <Choice
        label={t('region-format')}
        value={profile.format_locale ?? ''}
        options={[{ value: '', label: t('region-from-device') }, ...FORMAT_LOCALES.map(([tag, name]) => ({ value: tag, label: name }))]}
        onChange={(format_locale) => void save({ format_locale })}
      />
      <Choice
        label={t('region-currency')}
        value={profile.currency ?? ''}
        options={[{ value: '', label: t('region-from-device') }, ...CURRENCIES.map((c) => ({ value: c as string, label: `${c} · ${t(`currency-${c.toLowerCase()}`)}` }))]}
        onChange={(currency) => void save({ currency })}
      />
      <Choice
        label={t('region-first-weekday')}
        value={profile.first_weekday ?? ''}
        options={[{ value: '', label: t('region-from-device') }, ...WEEKDAYS.map((d) => ({ value: d as string, label: t(`weekday-${d}`) }))]}
        onChange={(first_weekday) => void save({ first_weekday })}
      />
      <Choice
        label={t('region-unit-system')}
        value={profile.unit_system ?? ''}
        options={[
          { value: '', label: t('region-from-device') },
          ...UNIT_SYSTEMS.map((u) => ({ value: u as string, label: t(`unit-system-${u}`) })),
        ]}
        onChange={(unit_system) => void save({ unit_system })}
      />

    </View>
  );
}

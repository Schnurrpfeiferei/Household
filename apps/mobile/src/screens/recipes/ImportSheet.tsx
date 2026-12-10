// Bringing a recipe in: from a link (a page or a video), typed text, a photo, or a file, in a sheet over the library.
import * as ImagePicker from 'expo-image-picker';
import { randomUUID } from 'expo-crypto';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Platform, View } from 'react-native';

import { api, type ImportStep } from '../../api/client';
import { useHub } from '../../data/hub';
import { parseFile, plan } from '../../features/recipeFiles';
import {
  failureKey,
  isVideoLink,
  notes as importNotes,
  photoProblem,
  runImport,
  stepKey,
  textProblem,
  waitForImport,
  webAddress,
  type ImportOutcome,
  type ImportSource,
} from '../../features/recipeImport';
import type { Space } from '../../offline/collection';
import { pickText } from '../../platform/files';
import { BottomSheet, ChipFilter } from '../../ui/design';
import { Button, Field, Text, space as gap, styles } from '../../ui/kit';
import { toDraft, type Draft } from './draft';

export type ImportKind = 'link' | 'text' | 'photo' | 'file';
const KINDS: ImportKind[] = ['link', 'text', 'photo', 'file'];

export function ImportSheet({
  space,
  link,
  onClose,
  onDraft,
  onReport,
}: {
  space: Space;
  /** A link shared to the app, filled in. */
  link: string;
  onClose: () => void;
  /** An import read a recipe: it opens in the editor, unsaved. */
  onDraft: (draft: Draft) => void;
  /** A file import added recipes straight away: what happened. */
  onReport: (text: string) => void;
}) {
  const { t, i18n } = useTranslation();
  const hub = useHub();
  const [kind, setKind] = useState<ImportKind>('link');
  const [url, setUrl] = useState(link);
  const [text, setText] = useState('');
  const [step, setStep] = useState<ImportStep | null>(null);
  const [error, setError] = useState<string | null>(null);
  const busy = step !== null;

  const finish = (outcome: ImportOutcome, source: ImportSource) => {
    setStep(null);
    if ('failure' in outcome) return setError(t(failureKey(outcome.failure)));
    onDraft({ ...toDraft(null, outcome.draft), imported: importNotes(outcome.draft, outcome.aiUsed, source) });
  };

  const start = async () => {
    setError(null);
    if (hub.offline) return setError(t('recipes-import-offline'));
    if (kind === 'text') {
      const problem = textProblem(text);
      if (problem) return setError(t(failureKey(problem)));
      setStep('queued');
      return finish(await waitForImport(() => api.startTextImport(text, i18n.language), api.importJob, setStep), 'text');
    }
    const address = webAddress(url);
    if (!address) return setError(t('recipes-import-web-invalid'));
    setStep('queued');
    if (isVideoLink(address)) return finish(await waitForImport(() => api.startVideoImport(address, i18n.language), api.importJob, setStep), 'video');
    finish(await runImport(address, i18n.language, { start: api.startImport, job: api.importJob }, setStep), 'page');
  };

  /** Sends a picture to be read: from the camera, a file, a drop or a paste. */
  const importPhoto = async (blob: Blob, type: string) => {
    if (hub.offline) return setError(t('recipes-import-offline'));
    const problem = photoProblem(type, blob.size);
    if (problem) return setError(t(failureKey(problem)));
    setError(null);
    setStep('queued');
    finish(await waitForImport(() => api.startPhotoImport(blob, type, i18n.language), api.importJob, setStep), 'photo');
  };

  const pickPhoto = async (camera: boolean) => {
    try {
      const options: ImagePicker.ImagePickerOptions = { mediaTypes: ['images'], quality: 0.8 };
      const result = camera ? await ImagePicker.launchCameraAsync(options) : await ImagePicker.launchImageLibraryAsync(options);
      const a = result.canceled ? null : result.assets[0];
      if (!a) return;
      const blob = await (await fetch(a.uri)).blob();
      await importPhoto(blob, a.mimeType ?? blob.type);
    } catch {
      setError(t(failureKey('unreadable')));
    }
  };

  // On the web a picture may also be dropped or pasted while the photo import is open.
  const photoOpen = kind === 'photo' && !busy;
  useEffect(() => {
    if (Platform.OS !== 'web' || !photoOpen) return;
    const take = (file: File | undefined | null) => file && void importPhoto(file, file.type);
    const onPaste = (e: ClipboardEvent) => take([...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/')));
    const onDrop = (e: DragEvent) => {
      e.preventDefault();
      take(e.dataTransfer?.files?.[0]);
    };
    const onOver = (e: DragEvent) => e.preventDefault();
    document.addEventListener('paste', onPaste);
    document.addEventListener('drop', onDrop);
    document.addEventListener('dragover', onOver);
    return () => {
      document.removeEventListener('paste', onPaste);
      document.removeEventListener('drop', onDrop);
      document.removeEventListener('dragover', onOver);
    };
    // importPhoto closes over the current state; the listeners are replaced when the kind changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [photoOpen, hub.offline, i18n.language]);

  /** A file of recipes (exported from here or elsewhere) adds them at once, without the editor. */
  const importFile = async () => {
    let content: string | null;
    try {
      content = await pickText();
    } catch {
      return setError(t('recipes-import-unreadable'));
    }
    if (content === null) return;
    const parsed = parseFile(content);
    if ('error' in parsed) return setError(t(`recipes-import-${parsed.error}`));
    const existing = hub.recipes.rows(space, { search: '', meal: null, tags: [], sort: 'az' }, false).rows.map((r) => r.recipe);
    const result = plan(parsed.recipes, existing);
    const now = Date.now();
    result.add.forEach((fields, i) => hub.recipes.add(space, fields, randomUUID(), now + i));
    if (result.add.length) hub.save();
    onReport(t('recipes-import-report', { added: result.add.length, duplicates: result.duplicates, invalid: result.invalid }));
  };

  const ready = kind === 'text' ? text.trim() : url.trim();
  return (
    <BottomSheet
      visible
      title={t('recipes-import-heading')}
      onClose={busy ? () => undefined : onClose}
      closeLabel={t('action-close')}
      error={error}
      footer={
        kind === 'link' || kind === 'text' ? (
          <Button
            primary
            label={kind === 'text' ? t('recipes-import-text-start') : t('recipes-import-web-start')}
            disabled={busy || !ready}
            onPress={() => void start()}
          />
        ) : null
      }
    >
      <ChipFilter<ImportKind>
        label={t('recipes-import-kind')}
        value={kind}
        options={KINDS.map((k) => ({ value: k, label: t(`recipes-import-kind-${k}`) }))}
        onChange={(k) => (busy ? undefined : (setKind(k), setError(null)))}
      />
      <Text style={styles.note}>
        {kind === 'link'
          ? t('recipes-import-link-note')
          : kind === 'text'
            ? t('recipes-import-text-note')
            : kind === 'photo'
              ? t('recipes-import-photo-note')
              : t('recipes-import-file-note')}
      </Text>
      {kind === 'link' ? (
        <Field
          label={t('recipes-import-web-url')}
          value={url}
          editable={!busy}
          keyboardType="url"
          autoCapitalize="none"
          autoCorrect={false}
          autoFocus={!link}
          placeholder="https://"
          onChangeText={(v) => (setUrl(v), setError(null))}
        />
      ) : null}
      {kind === 'text' ? (
        <Field label={t('recipes-import-text-label')} value={text} editable={!busy} multiline onChangeText={(v) => (setText(v), setError(null))} />
      ) : null}
      {kind === 'photo' ? (
        <View style={{ gap: gap.s2 }}>
          {Platform.OS === 'web' ? <Text style={styles.note}>{t('recipes-import-photo-web-hint')}</Text> : null}
          <View style={[styles.row, { flexWrap: 'wrap' }]}>
            {Platform.OS === 'web' ? null : <Button outline label={t('recipes-import-photo-camera')} disabled={busy} onPress={() => void pickPhoto(true)} />}
            <Button outline label={t('recipes-import-photo-file')} disabled={busy} onPress={() => void pickPhoto(false)} />
          </View>
        </View>
      ) : null}
      {kind === 'file' ? <Button outline label={t('recipes-import')} onPress={() => void importFile()} /> : null}
      {step ? (
        <Text accessibilityRole="alert" accessibilityLiveRegion="polite" style={styles.note}>
          {t(stepKey(step))}
        </Text>
      ) : null}
    </BottomSheet>
  );
}

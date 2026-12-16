import * as DocumentPicker from 'expo-document-picker';
import { File, Paths } from 'expo-file-system';
import * as ImagePicker from 'expo-image-picker';
import * as Sharing from 'expo-sharing';
import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Platform, View } from 'react-native';

import { describe } from '../api/errors';
import { download, downloadTarget, request, upload } from '../api/client';
import {
  COLORS,
  checkFile,
  countIn,
  formatSize,
  groups,
  tidyName,
  uploadPath,
  type DocumentFile,
  type DocumentsResponse,
  type Folder,
  type Refusal,
} from '../features/documents';
import type { Space } from '../offline/collection';
import { Button, Choice, Field, Text, colors, space as gap, styles } from '../ui/kit';
import { useDock } from '../ui/dock';
import { Confirm, Dialog, EmptyCard, RowsCard } from '../ui/parts';

const refusalKeys: Record<Refusal, string> = {
  name: 'error-doc-name',
  'too-large': 'error-doc-too-large',
  type: 'error-doc-type',
  empty: 'error-doc-empty',
};

interface FileDraft {
  id: number;
  name: string;
  folder: string;
}
interface FolderDraft {
  id: number | null;
  name: string;
  color: string;
}

const NONE = '';
const dot = (name: string): string => colors[name as 'recipes'] ?? colors.ink;

export function DocumentsScreen({ space }: { space: Space }) {
  const { t } = useTranslation();
  const [data, setData] = useState<DocumentsResponse | null>(null);
  const [offline, setOffline] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [file, setFile] = useState<FileDraft | null>(null);
  const [folder, setFolder] = useState<FolderDraft | null>(null);
  const [asking, setAsking] = useState<{ folder: Folder; count: number } | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setData(await request<DocumentsResponse>('GET', '/api/documents'));
      setOffline(false);
    } catch {
      setOffline(true);
    }
  }, []);
  useEffect(() => {
    void load();
  }, [load]);

  /** Runs a request, then reloads; shows why it failed. */
  const act = async (run: () => Promise<unknown>): Promise<boolean> => {
    setBusy(true);
    setMessage(null);
    try {
      await run();
      await load();
      return true;
    } catch (e) {
      setMessage(describe(e, t, 'error-doc-failed'));
      return false;
    } finally {
      setBusy(false);
    }
  };

  const send = async (asset: { name: string; size: number; type: string; blob: () => Promise<Blob> }, into: number | null) => {
    if (!data) return;
    const refusal = checkFile(asset, data);
    if (refusal) return setMessage(t(refusalKeys[refusal], { max: formatSize(data.max_bytes) }));
    const name = tidyName(asset.name) ?? asset.name;
    await act(async () => upload(uploadPath(name, space, into), await asset.blob(), asset.type.split(';')[0]));
  };

  const pick = async () => {
    const result = await DocumentPicker.getDocumentAsync({ copyToCacheDirectory: true, multiple: false });
    const a = result.canceled ? null : result.assets[0];
    if (!a) return;
    await send(
      { name: a.name, size: a.size ?? 0, type: a.mimeType ?? '', blob: async () => a.file ?? (await (await fetch(a.uri)).blob()) },
      null,
    );
  };

  const camera = async () => {
    const result = await ImagePicker.launchCameraAsync({ mediaTypes: ['images'], quality: 0.8 });
    const a = result.canceled ? null : result.assets[0];
    if (!a) return;
    const blob = await (await fetch(a.uri)).blob();
    await send({ name: a.fileName ?? `photo-${Date.now()}.jpg`, size: blob.size, type: a.mimeType ?? blob.type, blob: async () => blob }, null);
  };

  const { search } = useDock({ onAdd: () => void pick(), searchLabel: t('documents-search'), addLabel: t('documents-upload') });

  const open = async (d: DocumentFile) => {
    setBusy(true);
    setMessage(null);
    try {
      const path = `/api/documents/${d.id}/file`;
      if (Platform.OS === 'web') {
        const url = URL.createObjectURL(await download(path));
        const link = document.createElement('a');
        link.href = url;
        link.download = d.name;
        link.click();
        URL.revokeObjectURL(url);
      } else {
        const target = downloadTarget(path);
        const saved = await File.downloadFileAsync(target.url, Paths.cache, { headers: target.headers, idempotent: true });
        await Sharing.shareAsync(saved.uri);
      }
    } catch (e) {
      setMessage(describe(e, t, 'error-doc-failed'));
    } finally {
      setBusy(false);
    }
  };

  const folderOptions = (data?.folders ?? [])
    .filter((f) => (space.kind === 'personal' ? f.space.kind === 'personal' : f.space.kind === 'household' && f.space.id === space.id))
    .map((f) => ({ value: String(f.id), label: f.name }));

  const saveFile = async () => {
    if (!file) return;
    const name = tidyName(file.name);
    if (!name) return setError(t('error-doc-name'));
    const ok = await act(() =>
      request('PUT', `/api/documents/${file.id}`, { name, folder: file.folder === NONE ? null : Number(file.folder) }),
    );
    if (ok) setFile(null);
    else setError(t('error-doc-failed', { reason: '' }));
  };

  const saveFolder = async () => {
    if (!folder) return;
    const name = tidyName(folder.name);
    if (!name) return setError(t('error-doc-name'));
    const ok = await act(() =>
      folder.id === null
        ? request('POST', '/api/document-folders', { space, name, color: folder.color })
        : request('PUT', `/api/document-folders/${folder.id}`, { name, color: folder.color }),
    );
    if (ok) setFolder(null);
  };

  if (offline && !data) {
    return (
      <View style={{ gap: gap.s4 }}>
        <EmptyCard icon="file" title={t('documents-offline-title')} note={t('documents-offline-note')} />
        <Button label={t('documents-retry')} onPress={() => void load()} />
      </View>
    );
  }
  const list = data ? groups(data, space, search) : [];
  const nothing = data ? !data.documents.some((d) => JSON.stringify(d.space) === JSON.stringify(space)) && !data.folders.some((f) => JSON.stringify(f.space) === JSON.stringify(space)) : false;

  return (
    <View style={{ gap: gap.s4 }}>
      {offline ? (
        <Text accessibilityRole="alert" style={styles.muted}>
          {t('documents-offline-note')}
        </Text>
      ) : null}
      {message ? (
        <Text accessibilityRole="alert" style={{ color: colors.danger }}>
          {message}
        </Text>
      ) : null}
      <Dialog visible={file !== null} title={t('documents-edit-heading')} error={error} onClose={() => { setFile(null); setError(null); }}>
        {file ? (
          <>
            <Field label={t('documents-field-name')} value={file.name} onChangeText={(name) => setFile({ ...file, name })} />
            {folderOptions.length ? (
              <Choice
                label={t('documents-field-folder')}
                value={file.folder}
                options={[{ value: NONE, label: t('documents-no-folder') }, ...folderOptions]}
                onChange={(value) => setFile({ ...file, folder: value })}
              />
            ) : null}
            <View style={styles.row}>
              <Button primary label={t('documents-save')} onPress={() => void saveFile()} />
              <Button outline label={t('documents-cancel')} onPress={() => { setFile(null); setError(null); }} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Dialog
        visible={folder !== null}
        title={folder?.id === null ? t('documents-folder-add-heading') : t('documents-folder-edit-heading')}
        error={error}
        onClose={() => { setFolder(null); setError(null); }}
      >
        {folder ? (
          <>
            <Field label={t('documents-field-name')} value={folder.name} onChangeText={(name) => setFolder({ ...folder, name })} />
            <Choice
              label={t('documents-field-color')}
              value={folder.color}
              options={COLORS.map((c) => ({ value: c, label: t(`calendar-color-${c}`) }))}
              onChange={(color) => setFolder({ ...folder, color })}
            />
            <View style={styles.row}>
              <Button primary label={t('documents-save')} onPress={() => void saveFolder()} />
              <Button outline label={t('documents-cancel')} onPress={() => { setFolder(null); setError(null); }} />
            </View>
          </>
        ) : null}
      </Dialog>
      <Confirm
        visible={asking !== null}
        title={t('documents-folder-delete-title', { name: asking?.folder.name ?? '' })}
        note={t('documents-folder-delete-note', { count: asking?.count ?? 0 })}
        confirm={t('documents-delete')}
        cancel={t('documents-cancel')}
        onConfirm={() => {
          const target = asking;
          setAsking(null);
          if (target) void act(() => request('DELETE', `/api/document-folders/${target.folder.id}`));
        }}
        onClose={() => setAsking(null)}
      />

      <View style={[styles.row, { justifyContent: 'space-between' }]}>
        <Text style={styles.label}>{t('documents-heading')}</Text>
        <View style={styles.row}>
          {Platform.OS !== 'web' ? <Button small outline label={t('documents-camera')} onPress={() => void camera()} /> : null}
          <Button small outline label={t('documents-folder-add')} onPress={() => setFolder({ id: null, name: '', color: 'home' })} />
        </View>
      </View>
      {busy ? <Text style={styles.muted}>{t('documents-working')}</Text> : null}
      {!data ? null : list.length === 0 ? (
        nothing ? (
          <EmptyCard icon="file" title={t('documents-empty-title')} note={t('documents-empty-note', { max: formatSize(data.max_bytes) })} />
        ) : (
          <EmptyCard icon="file" title={t('documents-no-match-title')} note={t('documents-no-match-note')} />
        )
      ) : (
        list.map((g) => (
          <View key={g.folder?.id ?? 'none'} style={{ gap: gap.s2 }}>
            <View style={[styles.row, { justifyContent: 'space-between' }]}>
              <View style={[styles.row, { alignItems: 'center' }]}>
                {g.folder ? <View style={{ width: 12, height: 12, borderRadius: 6, backgroundColor: dot(g.folder.color) }} /> : null}
                <Text accessibilityRole="header" style={styles.subheading}>
                  {g.folder?.name ?? t('documents-no-folder')}
                </Text>
              </View>
              {g.folder?.can_change ? (
                <View style={styles.row}>
                  <Button small label={t('documents-edit')} a11y={t('documents-folder-edit-named', { name: g.folder.name })} onPress={() => setFolder({ id: g.folder!.id, name: g.folder!.name, color: g.folder!.color })} />
                  <Button small label={t('documents-delete')} a11y={t('documents-folder-delete-named', { name: g.folder.name })} onPress={() => setAsking({ folder: g.folder!, count: countIn(data, g.folder!.id) })} />
                </View>
              ) : null}
            </View>
            {g.documents.length === 0 ? (
              <EmptyCard icon="file" title={t('documents-folder-empty')} />
            ) : (
              <RowsCard>
                {g.documents.map((d) => (
                  <View key={d.id} style={{ gap: gap.s2 }}>
                    <Text style={styles.name}>{d.name}</Text>
                    <Text style={styles.meta}>{`${formatSize(d.size)} · ${new Date(d.created_ms).toLocaleDateString()}`}</Text>
                    <View style={styles.row}>
                      <Button small outline label={t('documents-open')} a11y={t('documents-open-named', { name: d.name })} onPress={() => void open(d)} />
                      {d.can_change ? (
                        <>
                          <Button small label={t('documents-edit')} a11y={t('documents-edit-named', { name: d.name })} onPress={() => setFile({ id: d.id, name: d.name, folder: d.folder == null ? NONE : String(d.folder) })} />
                          <Button small label={t('documents-delete')} a11y={t('documents-delete-named', { name: d.name })} onPress={() => void act(() => request('DELETE', `/api/documents/${d.id}`))} />
                        </>
                      ) : null}
                    </View>
                  </View>
                ))}
              </RowsCard>
            )}
          </View>
        ))
      )}
    </View>
  );
}

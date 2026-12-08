// The pictures the web draws once and keeps: whole figures and the tiles of items,
// made by one hidden figure and one hidden WebGL context, never one canvas per view.

import { useEffect, useRef, useState } from 'react';

import { loadFigure } from './figure';
import { urlOf } from './models';
import { createThumbnails } from './thumbnails';

type Studio = ReturnType<typeof createThumbnails>;

let studio: Promise<Studio> | null = null;
/** The studio, made on first use: the models are only loaded when a picture is wanted. */
export const getStudio = (): Promise<Studio> => (studio ??= loadFigure(urlOf, { wave: false }).then(createThumbnails));

const pictures = new Map<string, string>();

/** The picture for `key`, made by `make` once for the whole app; none while the studio is loading. */
export function usePicture(key: string, make: (studio: Studio) => string): string | undefined {
  const [uri, setUri] = useState(pictures.get(key));
  const maker = useRef(make);
  maker.current = make;
  useEffect(() => {
    const known = pictures.get(key);
    if (known) return setUri(known);
    setUri(undefined);
    let alive = true;
    getStudio().then(
      (s) => {
        let made = pictures.get(key);
        if (!made) pictures.set(key, (made = maker.current(s)));
        if (alive) setUri(made);
      },
      () => undefined,
    );
    return () => {
      alive = false;
    };
  }, [key]);
  return uri;
}

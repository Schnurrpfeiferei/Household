import { afterEach, describe, expect, it } from 'vitest';

import { clearLink, linkIn, offerLink, sourceOfLink } from './sharedLink';
import { isVideoLink } from './recipeImport';

describe('linkIn', () => {
  it('finds the link in shared text', () => {
    expect(linkIn('Look at this https://www.tiktok.com/@u/video/1?x=1 so good!')).toBe('https://www.tiktok.com/@u/video/1?x=1');
    expect(linkIn('(https://youtu.be/abc).')).toBe('https://youtu.be/abc');
    expect(linkIn('https://www.instagram.com/reel/abc/')).toBe('https://www.instagram.com/reel/abc/');
  });
  it('finds nothing where there is no web address', () => {
    expect(linkIn('no link here')).toBeNull();
    expect(linkIn('ftp://example.com')).toBeNull();
    expect(linkIn('')).toBeNull();
    expect(linkIn(null)).toBeNull();
  });
});

describe('video links', () => {
  it('knows the supported platforms and only them', () => {
    for (const ok of ['https://youtube.com/shorts/a', 'https://m.youtube.com/watch?v=a', 'https://vm.tiktok.com/a', 'https://instagram.com/reel/a'])
      expect(isVideoLink(ok), ok).toBe(true);
    for (const bad of ['https://evilyoutube.com/a', 'https://youtube.com.evil.example/a', 'https://example.com/a.mp4', 'youtube.com', ''])
      expect(isVideoLink(bad), bad).toBe(false);
    expect(sourceOfLink('https://youtu.be/a')).toBe('video');
    expect(sourceOfLink('https://example.com/recipe')).toBe('page');
  });
});

describe('offerLink', () => {
  afterEach(() => clearLink());
  it('ignores text without a link', () => {
    expect(() => offerLink('hello')).not.toThrow();
  });
});

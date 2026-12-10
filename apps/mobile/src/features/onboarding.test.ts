import { describe, expect, it } from 'vitest';

import { inviteOf, suggestHandle } from './onboarding';

describe('first start', () => {
  it('suggests a handle from a first name', () => {
    expect(suggestHandle('Zoë')).toBe('zoe');
    expect(suggestHandle('Anna-Lena')).toBe('annalena');
    expect(suggestHandle('Al')).toBe('');
  });

  it('finds the invite in a link or a bare code', () => {
    expect(inviteOf('  ')).toBeNull();
    expect(inviteOf('abc')).toBeNull();
    expect(inviteOf('Xy12_ab-CD34')).toBe('Xy12_ab-CD34');
    expect(inviteOf('https://example.test/join#Abc123XYZ')).toBe('Abc123XYZ');
  });
});

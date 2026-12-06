import { describe, expect, it } from 'vitest';

import { accountToken, householdLink, householdToken } from './links';

describe('invite links', () => {
  it('finds the token in the server address, the app scheme and the bare path', () => {
    expect(householdToken('https://home.example/join#abc123')).toBe('abc123');
    expect(householdToken('household://join#abc123')).toBe('abc123');
    expect(householdToken(' /join/#abc123 ')).toBe('abc123');
  });

  it('holds no token for anything else', () => {
    expect(householdToken('https://home.example/invite#abc123')).toBeNull();
    expect(householdToken('https://home.example/join')).toBeNull();
    expect(householdToken('https://home.example/join#')).toBeNull();
    expect(householdToken('https://home.example/join#a b')).toBeNull();
    expect(householdToken(`/join#${'x'.repeat(129)}`)).toBeNull();
    expect(accountToken('https://home.example/join#abc123')).toBeNull();
  });

  it('reads back the link it makes', () => {
    expect(householdToken(householdLink('https://home.example', 'tok9'))).toBe('tok9');
  });
});

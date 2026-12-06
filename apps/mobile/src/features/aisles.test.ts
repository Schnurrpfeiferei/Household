import { describe, expect, it } from 'vitest';

import { sectionOf } from './aisles';

describe('sections', () => {
  it('knows items in every language', () => {
    expect(sectionOf('Milk')).toBe('dairy');
    expect(sectionOf('Vollmilch')).toBe('dairy');
    expect(sectionOf('Apples')).toBe('produce');
    expect(sectionOf('Äpfel')).toBe('produce');
    expect(sectionOf('Apfel')).toBe('produce');
    expect(sectionOf('Bananas')).toBe('produce');
    expect(sectionOf('Pan integral')).toBe('bakery');
    expect(sectionOf('Poulet')).toBe('meat');
    expect(sectionOf('Poisson blanc')).toBe('fish');
    expect(sectionOf('Spaghetti pasta')).toBe('dry');
    expect(sectionOf('Parmigiano')).toBe('dairy');
    expect(sectionOf('Olio d’oliva')).toBe('spices');
    expect(sectionOf('Toilet paper')).toBe('household');
    expect(sectionOf('Salmón')).toBe('fish');
    expect(sectionOf('Tiefkühlpizza')).toBe('frozen');
  });
  it('puts unknown items in other, and never throws', () => {
    expect(sectionOf('Zorblax')).toBe('other');
    expect(sectionOf('')).toBe('other');
    expect(sectionOf('   ')).toBe('other');
    expect(sectionOf('((')).toBe('other');
  });
  it('looks for a phrase as it stands', () => {
    expect(sectionOf('canned coconut milk')).toBe('canned');
  });
});

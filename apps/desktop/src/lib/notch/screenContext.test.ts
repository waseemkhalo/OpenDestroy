import { describe, expect, it } from 'vitest';
import { contextSummaryLabel, correctionNote } from './screenContext';

describe('screen context copy', () => {
  it('labels the source and how many names were found', () => {
    expect(contextSummaryLabel({ source: 'Slack', terms: 4 })).toBe('Using Slack · 4 names');
    expect(contextSummaryLabel({ source: '', terms: 1 })).toBe('Using this window · 1 name');
    expect(contextSummaryLabel({ source: 'Mail', terms: 250 })).toBe('Using Mail · 100+ names');
  });

  it('shows nothing without context', () => {
    expect(contextSummaryLabel(null)).toBe('');
    expect(contextSummaryLabel({ source: 'Notes', terms: 0 })).toBe('');
  });

  it('summarizes corrections without repeating names', () => {
    expect(correctionNote([])).toBe('');
    expect(correctionNote([{ from: 'Chan', to: 'Chen' }, { from: 'chan', to: 'Chen' }])).toBe('Spelled as on screen: Chen');
    expect(correctionNote(['A', 'B', 'C', 'D'].map(to => ({ from: to.toLowerCase(), to })))).toBe('Spelled as on screen: A, B, C…');
  });
});

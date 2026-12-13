import { describe, expect, it } from 'vitest';
import { arrangeWords, hasRearrangement, liveTail, splitWords } from './liveWords';

describe('arrangeWords', () => {
  it('keeps surviving words under the same key so they can glide', () => {
    const { before, after } = arrangeWords('um so hello there', 'So, hello there.');
    expect(before.map(w => [w.text, w.state])).toEqual([
      ['um', 'removed'],
      ['so', 'kept'],
      ['hello', 'kept'],
      ['there', 'kept'],
    ]);
    expect(after.map(w => [w.text, w.state])).toEqual([
      ['So,', 'kept'],
      ['hello', 'kept'],
      ['there.', 'kept'],
    ]);
    expect(after.map(w => w.key)).toEqual(['w1', 'w2', 'w3']);
  });

  it('marks words the cleanup added', () => {
    const { after } = arrangeWords('buy milk eggs', 'Buy milk and eggs.');
    expect(after.map(w => [w.text, w.state, w.key])).toEqual([
      ['Buy', 'kept', 'w0'],
      ['milk', 'kept', 'w1'],
      ['and', 'added', 'n2'],
      ['eggs.', 'kept', 'w2'],
    ]);
  });

  it('gives every key once per stage', () => {
    const { before, after } = arrangeWords('the the cat sat', 'The cat sat on the mat');
    expect(new Set(before.map(w => w.key)).size).toBe(before.length);
    expect(new Set(after.map(w => w.key)).size).toBe(after.length);
  });

  it('matches punctuation-only tokens exactly', () => {
    const { after } = arrangeWords('a — b', 'a - b');
    expect(after.map(w => w.state)).toEqual(['kept', 'added', 'kept']);
  });

  it('skips matching for very long text instead of stalling', () => {
    const long = Array.from({ length: 600 }, (_, i) => `w${i}`).join(' ');
    const { before, after } = arrangeWords(long, long);
    expect(before.every(w => w.state === 'removed')).toBe(true);
    expect(after.every(w => w.state === 'added')).toBe(true);
  });

  it('handles empty text', () => {
    expect(arrangeWords('', '')).toEqual({ before: [], after: [] });
    expect(arrangeWords('hello', '').after).toEqual([]);
  });
});

describe('live view helpers', () => {
  it('detects whether cleanup changed anything', () => {
    expect(hasRearrangement('hello  there', 'hello there')).toBe(false);
    expect(hasRearrangement('hello there', 'Hello there.')).toBe(true);
  });

  it('shows only the most recent words', () => {
    expect(liveTail('a b c d', 2)).toEqual({ words: ['c', 'd'], clipped: true });
    expect(liveTail('a b', 5)).toEqual({ words: ['a', 'b'], clipped: false });
    expect(splitWords('  ')).toEqual([]);
  });
});

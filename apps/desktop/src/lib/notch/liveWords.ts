/**
 * Live words and the rearrange on release.
 *
 * While recording, the notch shows the words recognized so far. On release,
 * the raw words rearrange into the final, cleaned-up text: words that survive
 * glide to their new position, removed words fade out, and added words fade
 * in. Matching is word-level (longest common subsequence), comparing words by
 * their letters and digits only, so "hello," and "Hello." are the same word
 * restyled rather than one word removed and another added.
 */

export type ArrangedWord = {
  /** Stable across both stages for a surviving word, so it can glide. */
  key: string;
  text: string;
  state: 'kept' | 'removed' | 'added';
};

export type Arrangement = { before: ArrangedWord[]; after: ArrangedWord[] };

/** Matching is quadratic; past this many word pairs, skip the glide. */
const MAX_DIFF_CELLS = 250_000;

/** Words shown at once in the live view; earlier ones scroll off. */
export const LIVE_VISIBLE_WORDS = 36;

export function splitWords(text: string): string[] {
  return text.trim().split(/\s+/u).filter(Boolean);
}

function normalizeWord(word: string): string {
  return word.normalize('NFKC').toLocaleLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
}

function sameWord(a: string, b: string): boolean {
  const left = normalizeWord(a);
  // Punctuation-only tokens ("—", "-") match only themselves exactly.
  return left ? left === normalizeWord(b) : a === b;
}

/** Pair raw words with final words, in order. */
export function arrangeWords(rawText: string, finalText: string): Arrangement {
  const raw = splitWords(rawText);
  const final = splitWords(finalText);
  const n = raw.length;
  const m = final.length;
  const pairs: Array<[number, number]> = [];
  if (n * m <= MAX_DIFF_CELLS) {
    // lengths[i][j]: common words between raw[i..] and final[j..].
    const lengths = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
    for (let i = n - 1; i >= 0; i--) {
      for (let j = m - 1; j >= 0; j--) {
        lengths[i][j] = sameWord(raw[i], final[j])
          ? lengths[i + 1][j + 1] + 1
          : Math.max(lengths[i + 1][j], lengths[i][j + 1]);
      }
    }
    let i = 0;
    let j = 0;
    while (i < n && j < m) {
      if (sameWord(raw[i], final[j])) {
        pairs.push([i, j]);
        i++;
        j++;
      } else if (lengths[i + 1][j] >= lengths[i][j + 1]) {
        i++;
      } else {
        j++;
      }
    }
  }
  const keptRaw = new Map(pairs);
  const keptFinal = new Map(pairs.map(([i, j]) => [j, i]));
  return {
    before: raw.map((text, i) => ({
      key: `w${i}`,
      text,
      state: keptRaw.has(i) ? 'kept' : 'removed',
    })),
    after: final.map((text, j) => {
      const source = keptFinal.get(j);
      return source === undefined
        ? { key: `n${j}`, text, state: 'added' }
        : { key: `w${source}`, text, state: 'kept' };
    }),
  };
}

/** True when cleanup changed anything worth showing. */
export function hasRearrangement(rawText: string, finalText: string): boolean {
  return splitWords(rawText).join(' ') !== splitWords(finalText).join(' ');
}

/** The most recent words for the live view, and whether earlier ones are hidden. */
export function liveTail(text: string, limit = LIVE_VISIBLE_WORDS): { words: string[]; clipped: boolean } {
  const words = splitWords(text);
  return words.length > limit
    ? { words: words.slice(words.length - limit), clipped: true }
    : { words, clipped: false };
}

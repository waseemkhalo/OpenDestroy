/** Notch copy for on-screen context. The terms themselves never reach the
 * webview: only the source app, a count, and the corrections made. */

export type ContextSummary = { source: string; terms: number };
export type NameCorrection = { from: string; to: string };
export type CorrectedTranscript = { text: string; corrections: NameCorrection[] };

export function contextSummaryLabel(summary: ContextSummary | null | undefined): string {
  if (!summary || summary.terms < 1) return '';
  const source = summary.source.trim().slice(0, 40) || 'this window';
  const count = summary.terms >= 100 ? '100+' : String(summary.terms);
  return `Using ${source} · ${count} ${summary.terms === 1 ? 'name' : 'names'}`;
}

export function correctionNote(corrections: NameCorrection[]): string {
  const names = [...new Set(corrections.map(correction => correction.to))];
  if (!names.length) return '';
  const shown = names.slice(0, 3).join(', ');
  return `Spelled as on screen: ${shown}${names.length > 3 ? '…' : ''}`;
}

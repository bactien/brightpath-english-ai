import type { VocabCard } from "../types";

const FALLBACK_DISTRACTORS = [
  "cặp sách",
  "thời khóa biểu",
  "kỳ quan thiên nhiên",
  "kinh tế tuần hoàn",
  "sự tự tin",
  "phát âm chuẩn",
];

/** Builds deterministic shuffled multiple-choice Vietnamese meanings for SRS Quick Quiz mode. */
export function buildSrsQuizOptions(
  target: VocabCard,
  pool: VocabCard[],
  count = 4
): string[] {
  const seen = new Set<string>([target.meaningVi.trim().toLowerCase()]);
  const distractors: string[] = [];

  for (const card of pool) {
    if (card.id === target.id) continue;
    const m = card.meaningVi.trim();
    if (!m || seen.has(m.toLowerCase())) continue;
    seen.add(m.toLowerCase());
    distractors.push(m);
    if (distractors.length >= count - 1) break;
  }

  for (const f of FALLBACK_DISTRACTORS) {
    if (distractors.length >= count - 1) break;
    if (!seen.has(f.toLowerCase())) {
      seen.add(f.toLowerCase());
      distractors.push(f);
    }
  }

  const options = [target.meaningVi.trim(), ...distractors.slice(0, count - 1)];
  // Deterministic spread using target word characters so option order varies smoothly per card
  const seed = target.word
    .split("")
    .reduce((acc, ch) => acc + ch.charCodeAt(0), 0);
  for (let i = options.length - 1; i > 0; i--) {
    const j = (seed + i * 7) % (i + 1);
    const tmp = options[i];
    options[i] = options[j];
    options[j] = tmp;
  }
  return options;
}

export function normalizeSpellingText(input: string): string {
  return input
    .trim()
    .toLowerCase()
    .replace(/[.,!?;:'"()[\]]+/g, "")
    .replace(/\s+/g, " ");
}

export function checkSpellingAnswer(
  expected: string,
  actual: string
): {
  correct: boolean;
  normalizedExpected: string;
  normalizedActual: string;
} {
  const normalizedExpected = normalizeSpellingText(expected);
  const normalizedActual = normalizeSpellingText(actual);
  return {
    correct:
      normalizedExpected.length > 0 && normalizedExpected === normalizedActual,
    normalizedExpected,
    normalizedActual,
  };
}


import type { LessonRecord, SchoolLevel, VocabCard } from "../types";

export interface WordMatchPair {
  id: string;
  word: string;
  meaningVi: string;
  phonetic: string;
}

export interface SentencePuzzleItem {
  id: string;
  lessonTitle: string;
  answerWords: string[];
  shuffledTokens: string[];
  meaningVi: string;
}

export interface ListeningLightningItem {
  id: string;
  word: string;
  phonetic: string;
  correctMeaningVi: string;
  options: string[];
}

export function buildWordMatchPairs(cards: VocabCard[], count = 6): WordMatchPair[] {
  return cards.slice(0, count).map((c) => ({
    id: c.id,
    word: c.word,
    meaningVi: c.meaningVi,
    phonetic: c.phonetic,
  }));
}

/** Rotates tokens deterministically so tests stay reproducible while UI order looks scrambled. */
export function deterministicScramble(tokens: string[]): string[] {
  if (tokens.length <= 1) return [...tokens];
  const copy = [...tokens];
  // Interleave odd/even indices and reverse half for consistent scramble
  const odds = copy.filter((_, idx) => idx % 2 === 1);
  const evens = copy.filter((_, idx) => idx % 2 === 0).reverse();
  const mixed = [...odds, ...evens];
  if (mixed.join(" ") === tokens.join(" ") && mixed.length >= 2) {
    const tmp = mixed[0];
    mixed[0] = mixed[mixed.length - 1];
    mixed[mixed.length - 1] = tmp;
  }
  return mixed;
}

export function buildSentencePuzzles(
  lessons: LessonRecord[],
  schoolLevel: SchoolLevel,
  limit = 6
): SentencePuzzleItem[] {
  const puzzles: SentencePuzzleItem[] = [];
  const speaking = lessons.filter((l) => l.schoolLevel === schoolLevel && l.skill === "speaking");

  for (const lesson of speaking) {
    const sentences = ((lesson.content as { sentences?: Array<{ text: string; meaningVi: string }> })
      .sentences ?? []);
    for (let i = 0; i < sentences.length && puzzles.length < limit; i++) {
      const s = sentences[i];
      const cleanWords = s.text
        .replace(/_/g, " ")
        .trim()
        .split(/\s+/)
        .filter(Boolean);
      if (cleanWords.length >= 4 && cleanWords.length <= 12) {
        puzzles.push({
          id: `${lesson.id}-${i}`,
          lessonTitle: lesson.titleVi,
          answerWords: cleanWords,
          shuffledTokens: deterministicScramble(cleanWords),
          meaningVi: s.meaningVi,
        });
      }
    }
    if (puzzles.length >= limit) break;
  }

  return puzzles;
}

export function checkSentenceOrder(picked: string[], answerWords: string[]): boolean {
  if (picked.length !== answerWords.length) return false;
  return picked.every((w, i) => w.toLowerCase() === answerWords[i].toLowerCase());
}

export function buildListeningLightningDeck(
  cards: VocabCard[],
  count = 8
): ListeningLightningItem[] {
  if (cards.length < 2) return [];
  const selected = cards.slice(0, Math.min(count, cards.length));
  return selected.map((card, idx) => {
    const distractors = cards
      .filter((c) => c.id !== card.id)
      .map((c) => c.meaningVi)
      .slice(0, 3);
    const options = [card.meaningVi, ...distractors];
    // Rotate option order deterministically by index
    const shift = idx % options.length;
    const rotated = [...options.slice(shift), ...options.slice(0, shift)];
    return {
      id: `ll-${card.id}`,
      word: card.word,
      phonetic: card.phonetic,
      correctMeaningVi: card.meaningVi,
      options: rotated,
    };
  });
}

export function computeMiniGameXp(score: number, maxCombo: number): number {
  const safeScore = Math.max(0, Math.min(100, Math.round(score)));
  const comboBonus = Math.min(20, Math.max(0, maxCombo) * 2);
  return Math.max(12, Math.round(safeScore / 4) + comboBonus);
}


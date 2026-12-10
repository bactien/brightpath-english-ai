import { describe, expect, it } from "vitest";
import {
  buildListeningLightningDeck,
  buildSentencePuzzles,
  buildWordMatchPairs,
  checkSentenceOrder,
  computeMiniGameXp,
  deterministicScramble,
} from "./miniGames";
import type { LessonRecord, VocabCard } from "../types";

const mockVocab = (idx: number): VocabCard => ({
  id: `v-${idx}`,
  profileId: "p1",
  word: `word${idx}`,
  phonetic: `/w${idx}/`,
  meaningVi: `nghia ${idx}`,
  partOfSpeech: "noun",
  exampleEn: `This is word${idx}.`,
  exampleVi: `Đây là từ ${idx}.`,
  schoolLevel: "cap1",
  easeFactor: 2.5,
  intervalDays: 0,
  repetitions: 0,
  dueAt: "2026-12-10",
  lastReviewedAt: null,
});

describe("miniGames", () => {
  it("builds word match pairs and scrambled sentence puzzles cleanly", () => {
    const cards = [1, 2, 3, 4, 5, 6].map(mockVocab);
    const pairs = buildWordMatchPairs(cards, 4);
    expect(pairs).toHaveLength(4);
    expect(pairs[0].word).toBe("word1");

    const tokens = ["I", "love", "learning", "English", "every", "day"];
    const scrambled = deterministicScramble(tokens);
    expect(scrambled).toHaveLength(tokens.length);
    expect(scrambled.join(" ")).not.toBe(tokens.join(" "));
    expect(checkSentenceOrder(tokens, tokens)).toBe(true);
    expect(checkSentenceOrder(scrambled, tokens)).toBe(false);

    const speakingLessons: LessonRecord[] = [
      {
        id: "c1-speak-1",
        schoolLevel: "cap1",
        skill: "speaking",
        title: "Phonics",
        titleVi: "Phonics",
        cefr: "A1",
        topic: "Test",
        durationMinutes: 5,
        isCustom: false,
        content: {
          sentences: [
            {
              text: "Seven playful puppies sleep beside my red bed.",
              meaningVi: "Bảy chú cún con tinh nghịch ngủ cạnh giường đỏ.",
            },
          ],
        },
      },
    ];
    const puzzles = buildSentencePuzzles(speakingLessons, "cap1", 4);
    expect(puzzles).toHaveLength(1);
    expect(puzzles[0].answerWords).toEqual([
      "Seven",
      "playful",
      "puppies",
      "sleep",
      "beside",
      "my",
      "red",
      "bed.",
    ]);
  });

  it("builds listening lightning options and computes bounded XP", () => {
    const cards = [1, 2, 3, 4, 5].map(mockVocab);
    const deck = buildListeningLightningDeck(cards, 3);
    expect(deck).toHaveLength(3);
    expect(deck[0].options).toContain(deck[0].correctMeaningVi);
    expect(deck[0].options.length).toBeGreaterThanOrEqual(4);

    expect(computeMiniGameXp(100, 5)).toBe(35);
    expect(computeMiniGameXp(0, 0)).toBe(12);
  });
});


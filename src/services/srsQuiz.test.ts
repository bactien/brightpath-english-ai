import { describe, expect, it } from "vitest";
import type { VocabCard } from "../types";
import { buildSrsQuizOptions, checkSpellingAnswer } from "./srsQuiz";

function makeCard(id: string, word: string, meaningVi: string): VocabCard {
  return {
    id,
    profileId: "p1",
    word,
    phonetic: "/test/",
    meaningVi,
    partOfSpeech: "noun",
    exampleEn: "Example.",
    exampleVi: "Ví dụ.",
    schoolLevel: "cap1",
    easeFactor: 2.5,
    intervalDays: 0,
    repetitions: 0,
    dueAt: new Date().toISOString(),
    lastReviewedAt: null,
  };
}

describe("SRS quiz and spelling recall helpers", () => {
  it("builds unique options containing target Vietnamese meaning", () => {
    const target = makeCard("1", "lantern", "đèn lồng");
    const pool = [
      target,
      makeCard("2", "helmet", "mũ bảo hiểm"),
      makeCard("3", "chore", "việc nhà"),
      makeCard("4", "bright", "tươi sáng"),
    ];
    const opts = buildSrsQuizOptions(target, pool, 4);
    expect(opts).toHaveLength(4);
    expect(new Set(opts).size).toBe(4);
    expect(opts).toContain("đèn lồng");
  });

  it("validates spelling answers ignoring case, whitespace, and trailing punctuation", () => {
    const ok = checkSpellingAnswer("digital footprint", "  Digital   Footprint! ");
    expect(ok.correct).toBe(true);
    expect(ok.normalizedExpected).toBe("digital footprint");

    const bad = checkSpellingAnswer("lantern", "latern");
    expect(bad.correct).toBe(false);
  });
});


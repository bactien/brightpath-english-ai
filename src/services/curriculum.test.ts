import { describe, expect, it } from "vitest";
import rawSeed from "./webSeedData.json";
import type { LessonRecord, VocabCard } from "../types";
import {
  collectPrewarmItems,
  filterLessonsByGradeAndTier,
  filterVocabByGradeAndTier,
  getTierMeta,
} from "./curriculum";

describe("curriculum filter & native prewarm helpers", () => {
  const sampleLessons: LessonRecord[] = [
    {
      id: "l1",
      schoolLevel: "cap1",
      skill: "listening",
      title: "T1",
      titleVi: "Bài 1",
      cefr: "Pre-A1",
      topic: "Toys",
      durationMinutes: 5,
      content: {
        script: "Emma: Hello Ben!\nBen: Hi Emma!",
      },
      isCustom: false,
      grade: 1,
      difficultyTier: "basic",
      unitTag: "Lớp 1",
      voicePreset: "en-US-AnaNeural",
    },
    {
      id: "l2",
      schoolLevel: "cap2",
      skill: "reading",
      title: "T2",
      titleVi: "Bài 2",
      cefr: "B1+",
      topic: "Exam",
      durationMinutes: 10,
      content: { passage: "Active recall helps students." },
      isCustom: false,
      grade: 9,
      difficultyTier: "advanced",
      unitTag: "Lớp 9",
      voicePreset: "en-US-AndrewMultilingualNeural",
    },
  ];

  it("filters lessons and vocab by exact grade and difficulty tier", () => {
    expect(filterLessonsByGradeAndTier(sampleLessons, 1, "basic")).toHaveLength(1);
    expect(filterLessonsByGradeAndTier(sampleLessons, 9, "basic")).toHaveLength(0);
    expect(filterLessonsByGradeAndTier(sampleLessons, "all", "advanced")).toHaveLength(1);
    expect(getTierMeta("advanced").labelVi).toBe("Nâng cao");

    const cards = [
      { id: "v1", grade: 5, difficultyTier: "basic" },
      { id: "v2", grade: 5, difficultyTier: "advanced" },
      { id: "v3", grade: 8, difficultyTier: "intermediate" },
    ] as VocabCard[];
    expect(filterVocabByGradeAndTier(cards, 5, "advanced")).toHaveLength(1);
    expect(filterVocabByGradeAndTier(cards, 5, "all")).toHaveLength(2);
  });

  it("extracts distinct native dialogue lines for TTS cache pre-warming", () => {
    const items = collectPrewarmItems(sampleLessons, "en-US", 10);
    expect(items).toHaveLength(2);
    expect(items[0].text).toBe("Hello Ben!");
    expect(items[1].text).toBe("Hi Emma!");
    expect(items[0].voiceRole).not.toBe(items[1].voiceRole);
  });

  it("bundles 198 multi-tier lessons and Grade 1-9 vocab packs in webSeedData", () => {
    const seed = rawSeed as {
      lessons: LessonRecord[];
      gradeVocabPacks?: Record<string, unknown[]>;
    };
    expect(seed.lessons.length).toBe(198);
    expect(seed.gradeVocabPacks).toBeDefined();
    for (let g = 1; g <= 9; g++) {
      expect((seed.gradeVocabPacks?.[String(g)] ?? []).length).toBeGreaterThanOrEqual(15);
      const forGrade = seed.lessons.filter((l) => l.grade === g);
      expect(forGrade.length).toBeGreaterThanOrEqual(6);
    }
  });
});


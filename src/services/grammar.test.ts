import { describe, expect, it } from "vitest";
import rawSeed from "./webSeedData.json";
import type { GrammarTopic } from "../types";
import {
  formatCountdownMmSs,
  isGrammarAnswerCorrect,
  normalizeGrammarAnswer,
  scoreGrammarSession,
  summarizeGradeProgress,
} from "./grammar";

const SEED_TOPICS = ((rawSeed as { grammarTopics?: GrammarTopic[] }).grammarTopics ??
  []) as GrammarTopic[];

describe("grammar service helpers", () => {
  it("normalizes contractions, smart quotes, case, and punctuation", () => {
    expect(normalizeGrammarAnswer("Don’t!")).toBe("do not");
    expect(
      isGrammarAnswerCorrect("I'm going to visit Hue.", {
        correctAnswer: "I am going to visit Hue",
        acceptedAnswers: ["I am going to visit Hue"],
      })
    ).toBe(true);
    expect(
      isGrammarAnswerCorrect("cannot", {
        correctAnswer: "can't",
        acceptedAnswers: ["can't", "can not"],
      })
    ).toBe(true);
    expect(
      isGrammarAnswerCorrect("didn't", {
        correctAnswer: "doesn't",
        acceptedAnswers: ["doesn't"],
      })
    ).toBe(false);
  });

  it("scores grammar exercises and returns 10-point & 100-point metrics plus weak points", () => {
    const exercises = [
      {
        id: "q1",
        kind: "mcq" as const,
        prompt: "She ___ to school.",
        options: ["go", "goes"],
        correctAnswer: "goes",
        acceptedAnswers: ["goes"],
        wordBank: [],
        explanationVi: "Hiện tại đơn ngôi 3 số ít",
        grammarPoint: "Hiện tại đơn",
      },
      {
        id: "q2",
        kind: "fill_blank" as const,
        prompt: "I ___ play football.",
        options: [],
        correctAnswer: "don't",
        acceptedAnswers: ["don't", "do not"],
        wordBank: [],
        explanationVi: "Phủ định",
        grammarPoint: "Phủ định HTĐ",
      },
      {
        id: "q3",
        kind: "rewrite" as const,
        prompt: "Order words",
        options: [],
        correctAnswer: "I like cats.",
        acceptedAnswers: ["I like cats."],
        wordBank: ["cats.", "like", "I"],
        explanationVi: "Mẫu câu I like",
        grammarPoint: "I like",
      },
    ];

    const result = scoreGrammarSession(exercises, {
      q1: "go",
      q2: "Do not",
      q3: "I like cats",
    });

    expect(result.total).toBe(3);
    expect(result.correctCount).toBe(2);
    expect(result.percentScore).toBe(67);
    expect(result.tenPointScore).toBe(6.7);
    expect(result.wrongPoints).toEqual(["Hiện tại đơn"]);
  });

  it("formats countdown mm:ss and summarizes grade progress", () => {
    expect(formatCountdownMmSs(125)).toBe("02:05");
    expect(formatCountdownMmSs(-10)).toBe("00:00");

    const mockTopics = [
      { id: "g5-1", grade: 5 },
      { id: "g5-2", grade: 5 },
      { id: "g6-1", grade: 6 },
    ] as GrammarTopic[];
    const progress = [
      {
        topicId: "g5-1",
        grade: 5,
        attempts: 2,
        bestScore: 90,
        lastScore: 90,
        lastAttemptAt: "2026-12-10T00:00:00Z",
      },
    ];
    const summary = summarizeGradeProgress(mockTopics, progress, 5);
    expect(summary.gradeTopicsCount).toBe(2);
    expect(summary.completedTopicsCount).toBe(1);
    expect(summary.masteredTopicsCount).toBe(1);
    expect(summary.avgBestScore).toBe(90);
  });

  it("bundles all 9 grades of grammar topics and 300+ exercises in webSeedData", () => {
    expect(SEED_TOPICS.length).toBeGreaterThanOrEqual(40);
    const totalExercises = SEED_TOPICS.reduce((acc, t) => acc + t.exercises.length, 0);
    expect(totalExercises).toBeGreaterThanOrEqual(300);
    for (let g = 1; g <= 9; g++) {
      const forGrade = SEED_TOPICS.filter((t) => t.grade === g);
      expect(forGrade.some((t) => t.isExam)).toBe(true);
      expect(forGrade.filter((t) => !t.isExam).length).toBeGreaterThanOrEqual(4);
    }
  });
});


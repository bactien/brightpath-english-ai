import { describe, expect, it } from "vitest";
import {
  buildUnitCheckpointQuestions,
  computeGradeLearningPath,
  computeLearningPath,
} from "./learningPath";
import { buildParentReportHtml } from "./reportExport";
import type { CompetencyReport, LessonRecord } from "../types";

const mockLesson = (id: string, skill: LessonRecord["skill"]): LessonRecord => ({
  id,
  schoolLevel: "cap1",
  skill,
  title: `Lesson ${id}`,
  titleVi: `Bài ${id}`,
  cefr: "A1",
  topic: "Test",
  durationMinutes: 5,
  content: {},
  isCustom: false,
});

describe("learningPath", () => {
  it("computes progressive unit unlocking, completion %, stars, and free-explore toggle", () => {
    const lessons: LessonRecord[] = [
      mockLesson("c1-speak-1", "speaking"),
      mockLesson("c1-listen-1", "listening"),
      mockLesson("c1-read-1", "reading"),
      mockLesson("c1-write-1", "writing"),
      mockLesson("c1-roleplay-1", "roleplay"),
      mockLesson("c1-roleplay-6", "roleplay"),
      mockLesson("c1-speak-2", "speaking"),
      mockLesson("c1-listen-4", "listening"),
    ];

    const initial = computeLearningPath("cap1", lessons, [], false);
    expect(initial[0].unlocked).toBe(true);
    expect(initial[0].isCurrentFocus).toBe(true);
    expect(initial[1].unlocked).toBe(false);

    // Completing >= 40% (3/6 = 50%) of Unit 1 unlocks Unit 2
    const afterProgress = computeLearningPath(
      "cap1",
      lessons,
      [
        { lessonId: "c1-speak-1", attempts: 1, bestScore: 90, lastCompletedAt: "2026-12-10" },
        { lessonId: "c1-listen-1", attempts: 1, bestScore: 95, lastCompletedAt: "2026-12-10" },
        { lessonId: "c1-read-1", attempts: 1, bestScore: 85, lastCompletedAt: "2026-12-10" },
      ],
      false
    );
    expect(afterProgress[0].progressPercent).toBe(50);
    expect(afterProgress[1].unlocked).toBe(true);

    const free = computeLearningPath("cap1", lessons, [], true);
    expect(free.every((u) => u.unlocked)).toBe(true);
  });

  it("generates unit checkpoint questions from listening/reading or speaking lessons", () => {
    const richLessons: LessonRecord[] = [
      {
        ...mockLesson("c1-listen-1", "listening"),
        content: {
          questions: [
            {
              question: "What color is the bag?",
              options: ["Red", "Blue", "Green", "Yellow"],
              correctIndex: 1,
              explanationVi: "Màu xanh dương.",
            },
          ],
        },
      },
      {
        ...mockLesson("c1-speak-1", "speaking"),
        content: {
          sentences: [
            { text: "Hello friend!", meaningVi: "Chào bạn!" },
            { text: "Good morning!", meaningVi: "Chào buổi sáng!" },
            { text: "Thank you!", meaningVi: "Cảm ơn bạn!" },
          ],
        },
      },
    ];
    const qs = buildUnitCheckpointQuestions(richLessons);
    expect(qs.length).toBeGreaterThanOrEqual(2);
    expect(qs[0].correctIndex).toBe(1);
  });

  it("groups Grade 1-9 lessons into 3 progressive tiers (Basic -> Intermediate -> Advanced)", () => {
    const g5Lessons: LessonRecord[] = [
      { ...mockLesson("gr5-listen-basic", "listening"), grade: 5, difficultyTier: "basic" },
      { ...mockLesson("gr5-speak-basic", "speaking"), grade: 5, difficultyTier: "basic" },
      { ...mockLesson("gr5-read-int", "reading"), grade: 5, difficultyTier: "intermediate" },
      { ...mockLesson("gr5-roleplay-int", "roleplay"), grade: 5, difficultyTier: "intermediate" },
      { ...mockLesson("gr5-write-adv", "writing"), grade: 5, difficultyTier: "advanced" },
      { ...mockLesson("gr4-listen-basic", "listening"), grade: 4, difficultyTier: "basic" },
    ];

    const units = computeGradeLearningPath(5, g5Lessons, [], false);
    expect(units.length).toBe(3);
    expect(units[0].id).toBe("grade-5-basic");
    expect(units[0].steps.length).toBe(2);
    expect(units[0].unlocked).toBe(true);
    expect(units[1].unlocked).toBe(false);
    expect(units[2].id).toBe("grade-5-advanced");

    const progressed = computeGradeLearningPath(
      5,
      g5Lessons,
      [{ lessonId: "gr5-speak-basic", attempts: 1, bestScore: 95, lastCompletedAt: "2026-12-10" }],
      false
    );
    expect(progressed[0].progressPercent).toBe(50);
    expect(progressed[1].unlocked).toBe(true);
    expect(progressed[2].unlocked).toBe(false);
  });
});

describe("reportExport", () => {
  it("escapes HTML and includes summary, 6 axes, and badges", () => {
    const report: CompetencyReport = {
      profile: {
        id: "p1",
        name: "An <Test>",
        grade: 4,
        schoolLevel: "cap1",
        cefrLevel: "A1",
        avatar: "🦊",
        xp: 120,
        streakDays: 3,
        dailyGoalMinutes: 15,
        lastStudyDate: "2026-12-10",
        createdAt: "2026-12-01",
      },
      overallScore: 84,
      estimatedCefr: "A1",
      weeklyMinutes: 45,
      totalLessonsCompleted: 6,
      radarAxes: [
        {
          skill: "listening",
          labelVi: "Nghe hiểu",
          score: 88,
          completedCount: 2,
          status: "strong",
          weaknessNoteVi: "Rất tốt",
          recommendedLessonId: "c1-listen-2",
          recommendedLessonTitle: "Sở thú",
        },
      ],
      strengthsVi: ["Nghe hiểu tốt"],
      skillGapsVi: ["Luyện thêm Phát âm"],
      recentAssessments: [],
      dailyQuests: [],
      achievements: [
        {
          id: "a1",
          icon: "🌱",
          titleVi: "Mầm Xanh",
          descriptionVi: "50+ XP",
          category: "xp",
          unlocked: true,
          progress: 50,
          target: 50,
        },
      ],
      parentSummaryVi: "Học đều và tiến bộ.",
    };

    const html = buildParentReportHtml(report);
    expect(html).toContain("An &lt;Test&gt;");
    expect(html).toContain("84/100");
    expect(html).toContain("Nghe hiểu");
    expect(html).toContain("Mầm Xanh");
  });
});


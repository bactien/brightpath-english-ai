import type { LessonProgressItem, LessonRecord, SchoolLevel, SkillKind } from "../types";

export interface LearningUnitBlueprint {
  unitNumber: number;
  id: string;
  titleVi: string;
  subtitleVi: string;
  badgeEmoji: string;
  lessonIds: string[];
}

export interface ComputedUnitStep {
  lesson: LessonRecord;
  completed: boolean;
  bestScore: number;
  attempts: number;
}

export interface ComputedLearningUnit {
  unitNumber: number;
  id: string;
  titleVi: string;
  subtitleVi: string;
  badgeEmoji: string;
  steps: ComputedUnitStep[];
  completedCount: number;
  totalCount: number;
  progressPercent: number;
  stars: 0 | 1 | 2 | 3;
  unlocked: boolean;
  isCurrentFocus: boolean;
  nextLesson: LessonRecord | null;
}

const SKILL_ORDER: Record<SkillKind, number> = {
  speaking: 1,
  listening: 2,
  reading: 3,
  writing: 4,
  roleplay: 5,
};

const LEVEL_UNIT_BLUEPRINTS: Record<SchoolLevel, LearningUnitBlueprint[]> = {
  cap1: [
    {
      unitNumber: 1,
      id: "c1-unit-1",
      titleVi: "Chặng 1: Lớp học & Làm quen bạn mới",
      subtitleVi: "Đồ dùng học tập, màu sắc, bảng chữ cái Phonics ngắn & chào hỏi",
      badgeEmoji: "🎒",
      lessonIds: ["c1-speak-1", "c1-listen-1", "c1-read-1", "c1-write-1", "c1-roleplay-1", "c1-roleplay-6"],
    },
    {
      unitNumber: 2,
      id: "c1-unit-2",
      titleVi: "Chặng 2: Gia đình, Trung Thu & Tết sum vầy",
      subtitleVi: "Thói quen lành mạnh, món ăn, đêm Trung Thu & chúc Tết ông bà",
      badgeEmoji: "🏮",
      lessonIds: ["c1-speak-2", "c1-listen-4", "c1-listen-9", "c1-read-2", "c1-read-4", "c1-write-2", "c1-write-9", "c1-roleplay-4", "c1-roleplay-5"],
    },
    {
      unitNumber: 3,
      id: "c1-unit-3",
      titleVi: "Chặng 3: Thế giới Động vật, Đại dương & Bốn mùa",
      subtitleVi: "Thú cưng, sở thú, bảo vệ rùa biển, cá heo & thời tiết",
      badgeEmoji: "🐬",
      lessonIds: ["c1-speak-3", "c1-listen-2", "c1-listen-3", "c1-listen-10", "c1-read-3", "c1-read-7", "c1-read-10", "c1-write-3", "c1-roleplay-2"],
    },
    {
      unitNumber: 4,
      id: "c1-unit-4",
      titleVi: "Chặng 4: Sinh nhật, Cảm xúc & Chia sẻ cùng bạn",
      subtitleVi: "Bài vè Phonics, cụm phụ âm & thói quen giúp bố mẹ",
      badgeEmoji: "🎂",
      lessonIds: ["c1-speak-4", "c1-speak-5", "c1-speak-6", "c1-speak-9", "c1-speak-10", "c1-listen-5", "c1-listen-6", "c1-read-5", "c1-write-4", "c1-write-5", "c1-write-6", "c1-roleplay-3", "c1-roleplay-7", "c1-roleplay-9"],
    },
    {
      unitNumber: 5,
      id: "c1-unit-5",
      titleVi: "Chặng 5: Phương tiện Giao thông & Truyện Phiêu lưu",
      subtitleVi: "Đi xe đạp an toàn, tàu điện, chú thỏ Pip & Nhà Cây Phép thuật",
      badgeEmoji: "🚲",
      lessonIds: ["c1-listen-7", "c1-read-6", "c1-read-8", "c1-read-9", "c1-write-8"],
    },
    {
      unitNumber: 6,
      id: "c1-unit-6",
      titleVi: "Chặng 6: Phiêu lưu Vũ trụ & Ước mơ Tương lai",
      subtitleVi: "Nguyên âm dài Magic E, ngày hội thể thao & Bảo tàng Vũ trụ",
      badgeEmoji: "🚀",
      lessonIds: ["c1-speak-7", "c1-speak-8", "c1-listen-8", "c1-write-7", "c1-roleplay-8"],
    },
  ],
  cap2: [
    {
      unitNumber: 1,
      id: "c2-unit-1",
      titleVi: "Chặng 1: Môi trường Xanh & Chỉ đường quanh Phố",
      subtitleVi: "CLB Xanh, câu điều kiện & hỏi đường bảo tàng lịch sử",
      badgeEmoji: "🌿",
      lessonIds: ["c2-speak-1", "c2-listen-1", "c2-listen-2", "c2-read-1", "c2-write-1", "c2-roleplay-1", "c2-roleplay-2"],
    },
    {
      unitNumber: 2,
      id: "c2-unit-2",
      titleVi: "Chặng 2: Sức khỏe Tuổi Teen & Giao thông Đô thị",
      subtitleVi: "Cân bằng màn hình, thói quen ngủ nghỉ & phòng y tế trường",
      badgeEmoji: "🚴",
      lessonIds: ["c2-speak-2", "c2-listen-3", "c2-listen-4", "c2-read-2", "c2-read-4", "c2-write-2", "c2-roleplay-3", "c2-roleplay-7"],
    },
    {
      unitNumber: 3,
      id: "c2-unit-3",
      titleVi: "Chặng 3: Di sản Thiên nhiên & Lễ hội Văn hóa",
      subtitleVi: "Vịnh Hạ Long, Phong Nha, trọng âm từ & giao lưu văn hóa",
      badgeEmoji: "🏮",
      lessonIds: ["c2-speak-3", "c2-speak-4", "c2-listen-6", "c2-read-3", "c2-read-5", "c2-write-3", "c2-roleplay-4", "c2-roleplay-5"],
    },
    {
      unitNumber: 4,
      id: "c2-unit-4",
      titleVi: "Chặng 4: Khoa học STEM, Sơ cứu & Kỹ năng Sống",
      subtitleVi: "Kính thiên văn, sơ cứu trường học, nối âm & thuyết trình STEM",
      badgeEmoji: "🔭",
      lessonIds: ["c2-speak-5", "c2-speak-6", "c2-speak-9", "c2-speak-10", "c2-listen-5", "c2-listen-7", "c2-listen-9", "c2-read-6", "c2-read-7", "c2-write-4", "c2-write-5", "c2-write-6", "c2-roleplay-6", "c2-roleplay-9"],
    },
    {
      unitNumber: 5,
      id: "c2-unit-5",
      titleVi: "Chặng 5: An toàn Mạng, Đọc Sách & Phát minh Khoa học",
      subtitleVi: "Cân bằng số Pomodoro, sách giấy vs e-book & review phim/nhạc",
      badgeEmoji: "🛡️",
      lessonIds: ["c2-speak-7", "c2-listen-8", "c2-read-9", "c2-write-7", "c2-write-8"],
    },
    {
      unitNumber: 6,
      id: "c2-unit-6",
      titleVi: "Chặng 6: Tình nguyện Cộng đồng & Ẩm thực Đường phố Việt",
      subtitleVi: "Quyên góp sách, vườn thảo mộc tái chế, phở & bánh mì giòn",
      badgeEmoji: "🍜",
      lessonIds: ["c2-speak-8", "c2-listen-10", "c2-read-8", "c2-read-10", "c2-write-9", "c2-roleplay-8"],
    },
  ],
  cap3: [
    {
      unitNumber: 1,
      id: "c3-unit-1",
      titleVi: "Chặng 1: Trí tuệ Nhân tạo & Nghề nghiệp Tương lai",
      subtitleVi: "Tư duy phản biện kỷ nguyên số, tranh biện AI & phỏng vấn học bổng",
      badgeEmoji: "🤖",
      lessonIds: ["c3-speak-1", "c3-listen-1", "c3-read-1", "c3-write-1", "c3-roleplay-1", "c3-roleplay-2"],
    },
    {
      unitNumber: 2,
      id: "c3-unit-2",
      titleVi: "Chặng 2: Đô thị Bền vững, Dữ liệu Năng lượng & Kinh tế Tuần hoàn",
      subtitleVi: "Năng lượng sạch, pin lưu trữ lưới điện & gọi vốn dự án xanh",
      badgeEmoji: "🌍",
      lessonIds: ["c3-speak-2", "c3-speak-5", "c3-listen-2", "c3-listen-5", "c3-listen-9", "c3-read-2", "c3-read-5", "c3-write-2", "c3-write-9", "c3-roleplay-3"],
    },
    {
      unitNumber: 3,
      id: "c3-unit-3",
      titleVi: "Chặng 3: Công dân Toàn cầu & Bảo tồn Di sản",
      subtitleVi: "Bản sắc văn hóa, bình đẳng cơ hội & thuyết trình giao lưu",
      badgeEmoji: "🏛️",
      lessonIds: ["c3-speak-3", "c3-speak-4", "c3-listen-3", "c3-listen-4", "c3-read-3", "c3-read-4", "c3-write-3", "c3-write-4", "c3-roleplay-4", "c3-roleplay-5"],
    },
    {
      unitNumber: 4,
      id: "c3-unit-4",
      titleVi: "Chặng 4: Công nghệ Sinh học, Y tế số & Lãnh đạo Trẻ",
      subtitleVi: "Mô tả biểu đồ THPT, thực tập hè & giải quyết xung đột nhóm",
      badgeEmoji: "🧬",
      lessonIds: ["c3-speak-6", "c3-listen-6", "c3-listen-7", "c3-read-6", "c3-read-7", "c3-write-5", "c3-write-6", "c3-roleplay-6", "c3-roleplay-7"],
    },
    {
      unitNumber: 5,
      id: "c3-unit-5",
      titleVi: "Chặng 5: Đạo đức Công nghệ, Tâm lý Học & Tư duy Liên ngành",
      subtitleVi: "Đạo đức AI, Behavioral Nudge, minh bạch thuật toán & Paraphrasing B2",
      badgeEmoji: "📰",
      lessonIds: ["c3-speak-7", "c3-speak-9", "c3-listen-8", "c3-listen-10", "c3-read-8", "c3-read-9", "c3-read-10", "c3-write-7", "c3-roleplay-9"],
    },
    {
      unitNumber: 6,
      id: "c3-unit-6",
      titleVi: "Chặng 6: Bảo vệ Nghiên cứu, Sáng kiến Thanh niên & Viết luận B2+",
      subtitleVi: "Speaking Part 3, bảo vệ phương pháp nghiên cứu & Diễn đàn Châu Á",
      badgeEmoji: "🎓",
      lessonIds: ["c3-speak-8", "c3-speak-10", "c3-write-8", "c3-roleplay-8"],
    },
  ],
};

export function computeLearningPath(
  schoolLevel: SchoolLevel,
  allLessons: LessonRecord[],
  progressItems: LessonProgressItem[],
  freeExplore = false
): ComputedLearningUnit[] {
  const levelLessons = allLessons.filter((l) => l.schoolLevel === schoolLevel);
  const byId = new Map<string, LessonRecord>(levelLessons.map((l) => [l.id, l]));
  const progressMap = new Map<string, LessonProgressItem>(
    progressItems.map((p) => [p.lessonId, p])
  );

  const blueprints = LEVEL_UNIT_BLUEPRINTS[schoolLevel] ?? LEVEL_UNIT_BLUEPRINTS.cap1;
  const assignedIds = new Set<string>();

  const rawUnits = blueprints.map((bp) => {
    const unitLessons = bp.lessonIds
      .map((id) => byId.get(id))
      .filter((l): l is LessonRecord => Boolean(l));
    unitLessons.forEach((l) => assignedIds.add(l.id));
    unitLessons.sort((a, b) => (SKILL_ORDER[a.skill] ?? 9) - (SKILL_ORDER[b.skill] ?? 9));

    const steps: ComputedUnitStep[] = unitLessons.map((lesson) => {
      const prog = progressMap.get(lesson.id);
      return {
        lesson,
        completed: Boolean(prog),
        bestScore: prog?.bestScore ?? 0,
        attempts: prog?.attempts ?? 0,
      };
    });

    const completedSteps = steps.filter((s) => s.completed);
    const completedCount = completedSteps.length;
    const totalCount = steps.length;
    const progressPercent =
      totalCount > 0 ? Math.round((completedCount / totalCount) * 100) : 0;
    const avgScore =
      completedCount > 0
        ? completedSteps.reduce((acc, s) => acc + s.bestScore, 0) / completedCount
        : 0;

    let stars: 0 | 1 | 2 | 3 = 0;
    if (progressPercent >= 100 && avgScore >= 85) stars = 3;
    else if (progressPercent >= 60 && avgScore >= 70) stars = 2;
    else if (completedCount > 0) stars = 1;

    const nextStep = steps.find((s) => !s.completed) ?? steps[0] ?? null;

    return {
      ...bp,
      steps,
      completedCount,
      totalCount,
      progressPercent,
      stars,
      nextLesson: nextStep ? nextStep.lesson : null,
    };
  });

  // Include any custom or newly added lessons in a bonus unit if present
  const unassigned = levelLessons.filter((l) => !assignedIds.has(l.id));
  if (unassigned.length > 0) {
    const steps: ComputedUnitStep[] = unassigned.map((lesson) => {
      const prog = progressMap.get(lesson.id);
      return {
        lesson,
        completed: Boolean(prog),
        bestScore: prog?.bestScore ?? 0,
        attempts: prog?.attempts ?? 0,
      };
    });
    const completedCount = steps.filter((s) => s.completed).length;
    const progressPercent = Math.round((completedCount / steps.length) * 100);
    rawUnits.push({
      unitNumber: rawUnits.length + 1,
      id: `${schoolLevel}-custom-unit`,
      titleVi: "Chặng mở rộng: Bài học AI tự tạo",
      subtitleVi: "Các bài đọc hiểu và tình huống giao tiếp do bạn hoặc phụ huynh tạo thêm",
      badgeEmoji: "✨",
      lessonIds: unassigned.map((l) => l.id),
      steps,
      completedCount,
      totalCount: steps.length,
      progressPercent,
      stars: completedCount > 0 ? (progressPercent === 100 ? 3 : 1) : 0,
      nextLesson: (steps.find((s) => !s.completed) ?? steps[0])?.lesson ?? null,
    });
  }

  let focusAssigned = false;
  return rawUnits.map((unit, idx) => {
    const prevUnit = idx > 0 ? rawUnits[idx - 1] : null;
    const prevStarted = prevUnit
      ? prevUnit.completedCount >= Math.max(1, Math.ceil(prevUnit.totalCount * 0.4))
      : true;
    const unlocked = idx === 0 || freeExplore || unit.completedCount > 0 || prevStarted;
    const isCurrentFocus =
      !focusAssigned && unlocked && unit.progressPercent < 100 && unit.totalCount > 0;
    if (isCurrentFocus) focusAssigned = true;

    return {
      unitNumber: unit.unitNumber,
      id: unit.id,
      titleVi: unit.titleVi,
      subtitleVi: unit.subtitleVi,
      badgeEmoji: unit.badgeEmoji,
      steps: unit.steps,
      completedCount: unit.completedCount,
      totalCount: unit.totalCount,
      progressPercent: unit.progressPercent,
      stars: unit.stars,
      unlocked,
      isCurrentFocus,
      nextLesson: unit.nextLesson,
    };
  });
}

const GRADE_TIER_BLUEPRINTS: Array<{
  tier: "basic" | "intermediate" | "advanced";
  unitNumber: number;
  titlePrefix: string;
  subtitleVi: string;
  badgeEmoji: string;
}> = [
  {
    tier: "basic",
    unitNumber: 1,
    titlePrefix: "Chặng 1 • Nền tảng Cơ bản",
    subtitleVi: "Khởi động phát âm chuẩn bản xứ & nghe hiểu căn bản theo khung GDPT 2018",
    badgeEmoji: "🌱",
  },
  {
    tier: "intermediate",
    unitNumber: 2,
    titlePrefix: "Chặng 2 • Vận dụng 4 Kỹ năng",
    subtitleVi: "Đọc hiểu chủ điểm SGK, ghép câu viết đoạn & hội thoại thực tế",
    badgeEmoji: "🚀",
  },
  {
    tier: "advanced",
    unitNumber: 3,
    titlePrefix: "Chặng 3 • Bồi dưỡng & Ôn thi Nâng cao",
    subtitleVi: "Phân tích sâu, luyện viết đạt chuẩn cao & bứt phá đề kiểm tra học kỳ",
    badgeEmoji: "🏆",
  },
];

export function computeGradeLearningPath(
  grade: number,
  allLessons: LessonRecord[],
  progressItems: LessonProgressItem[],
  freeExplore = false
): ComputedLearningUnit[] {
  const gradeLessons = allLessons.filter((l) => l.grade === grade);
  const progressMap = new Map<string, LessonProgressItem>(
    progressItems.map((p) => [p.lessonId, p])
  );

  const rawUnits = GRADE_TIER_BLUEPRINTS.map((bp) => {
    const unitLessons = gradeLessons
      .filter((l) => (l.difficultyTier ?? "basic") === bp.tier)
      .sort((a, b) => (SKILL_ORDER[a.skill] ?? 9) - (SKILL_ORDER[b.skill] ?? 9));

    const steps: ComputedUnitStep[] = unitLessons.map((lesson) => {
      const prog = progressMap.get(lesson.id);
      return {
        lesson,
        completed: Boolean(prog),
        bestScore: prog?.bestScore ?? 0,
        attempts: prog?.attempts ?? 0,
      };
    });

    const completedSteps = steps.filter((s) => s.completed);
    const completedCount = completedSteps.length;
    const totalCount = steps.length;
    const progressPercent =
      totalCount > 0 ? Math.round((completedCount / totalCount) * 100) : 0;
    const avgScore =
      completedCount > 0
        ? completedSteps.reduce((acc, s) => acc + s.bestScore, 0) / completedCount
        : 0;

    let stars: 0 | 1 | 2 | 3 = 0;
    if (progressPercent >= 100 && avgScore >= 85) stars = 3;
    else if (progressPercent >= 60 && avgScore >= 70) stars = 2;
    else if (completedCount > 0) stars = 1;

    const nextStep = steps.find((s) => !s.completed) ?? steps[0] ?? null;

    return {
      unitNumber: bp.unitNumber,
      id: `grade-${grade}-${bp.tier}`,
      titleVi: `${bp.titlePrefix} (Lớp ${grade})`,
      subtitleVi: bp.subtitleVi,
      badgeEmoji: bp.badgeEmoji,
      steps,
      completedCount,
      totalCount,
      progressPercent,
      stars,
      nextLesson: nextStep ? nextStep.lesson : null,
    };
  }).filter((u) => u.totalCount > 0);

  let focusAssigned = false;
  return rawUnits.map((unit, idx) => {
    const prevUnit = idx > 0 ? rawUnits[idx - 1] : null;
    const prevStarted = prevUnit
      ? prevUnit.completedCount >= Math.max(1, Math.ceil(prevUnit.totalCount * 0.4))
      : true;
    const unlocked = idx === 0 || freeExplore || unit.completedCount > 0 || prevStarted;
    const isCurrentFocus =
      !focusAssigned && unlocked && unit.progressPercent < 100 && unit.totalCount > 0;
    if (isCurrentFocus) focusAssigned = true;

    return {
      ...unit,
      unlocked,
      isCurrentFocus,
    };
  });
}

export function getFreeExploreKey(profileId: string): string {
  return `bp_free_explore_${profileId}`;
}

export interface UnitCheckpointQuestion {
  id: string;
  sourceLessonTitle: string;
  prompt: string;
  options: string[];
  correctIndex: number;
  explanationVi: string;
}

/** Builds up to 5 review questions directly from a Unit's listening, reading, and speaking lessons. */
export function buildUnitCheckpointQuestions(unitLessons: LessonRecord[]): UnitCheckpointQuestion[] {
  const out: UnitCheckpointQuestion[] = [];

  for (const lesson of unitLessons) {
    if (out.length >= 5) break;
    const content = lesson.content as Record<string, unknown>;
    if ((lesson.skill === "listening" || lesson.skill === "reading") && Array.isArray(content.questions)) {
      const qs = content.questions as Array<{
        question?: string;
        options?: string[];
        correctIndex?: number;
        explanationVi?: string;
      }>;
      const first = qs[0];
      if (first?.question && Array.isArray(first.options) && first.options.length >= 2) {
        out.push({
          id: `chk-${lesson.id}`,
          sourceLessonTitle: lesson.titleVi,
          prompt: first.question,
          options: first.options,
          correctIndex: first.correctIndex ?? 0,
          explanationVi: first.explanationVi ?? `Câu ôn tập từ bài "${lesson.titleVi}".`,
        });
      }
    }
  }

  // Fallback from speaking sentences if fewer than 3 MCQs found
  if (out.length < 4) {
    const speakingLessons = unitLessons.filter((l) => l.skill === "speaking");
    const meaningsPool = speakingLessons.flatMap((l) => {
      const sents = ((l.content as { sentences?: Array<{ text: string; meaningVi: string }> }).sentences ?? []);
      return sents.map((s) => ({ titleVi: l.titleVi, ...s }));
    });
    for (let i = 0; i < meaningsPool.length && out.length < 4; i++) {
      const target = meaningsPool[i];
      const distractors = meaningsPool
        .filter((m) => m.meaningVi !== target.meaningVi)
        .slice(0, 3)
        .map((m) => m.meaningVi);
      if (distractors.length >= 2) {
        const opts = [target.meaningVi, ...distractors];
        out.push({
          id: `chk-spk-${i}`,
          sourceLessonTitle: target.titleVi,
          prompt: `Chọn nghĩa tiếng Việt đúng của câu: "${target.text}"`,
          options: opts,
          correctIndex: 0,
          explanationVi: `"${target.text}" có nghĩa là "${target.meaningVi}".`,
        });
      }
    }
  }

  return out;
}


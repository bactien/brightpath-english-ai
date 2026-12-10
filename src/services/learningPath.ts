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
      titleVi: "Chặng 2: Gia đình, Bữa ăn & Tết sum vầy",
      subtitleVi: "Thói quen lành mạnh, món ăn yêu thích & chúc Tết ông bà",
      badgeEmoji: "🏮",
      lessonIds: ["c1-speak-2", "c1-listen-4", "c1-read-2", "c1-read-4", "c1-write-2", "c1-roleplay-4", "c1-roleplay-5"],
    },
    {
      unitNumber: 3,
      id: "c1-unit-3",
      titleVi: "Chặng 3: Thế giới Động vật & Bốn mùa Thiên nhiên",
      subtitleVi: "Thú cưng, sở thú, dự báo thời tiết & trang phục mưa nắng",
      badgeEmoji: "🦒",
      lessonIds: ["c1-speak-3", "c1-listen-2", "c1-listen-3", "c1-read-3", "c1-read-7", "c1-write-3", "c1-roleplay-2"],
    },
    {
      unitNumber: 4,
      id: "c1-unit-4",
      titleVi: "Chặng 4: Sinh nhật, Việc nhà & Chia sẻ cùng bạn",
      subtitleVi: "Cụm phụ âm đầu/cuối, môn học ở trường & thói quen giúp bố mẹ",
      badgeEmoji: "🎂",
      lessonIds: ["c1-speak-4", "c1-speak-5", "c1-speak-6", "c1-listen-5", "c1-listen-6", "c1-read-5", "c1-write-4", "c1-write-5", "c1-write-6", "c1-roleplay-3", "c1-roleplay-7"],
    },
    {
      unitNumber: 5,
      id: "c1-unit-5",
      titleVi: "Chặng 5: Phương tiện Giao thông & Truyện Rừng Xanh",
      subtitleVi: "Đi xe đạp an toàn, tàu điện & truyện tương tác chú thỏ Pip",
      badgeEmoji: "🚲",
      lessonIds: ["c1-listen-7", "c1-read-6", "c1-read-8", "c1-write-8"],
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
      titleVi: "Chặng 4: Khoa học Vũ trụ & Kỹ năng Sống học đường",
      subtitleVi: "Kính thiên văn, chống bắt nạt tích cực & phỏng vấn CLB Báo chí",
      badgeEmoji: "🔭",
      lessonIds: ["c2-speak-5", "c2-speak-6", "c2-listen-5", "c2-listen-7", "c2-read-6", "c2-read-7", "c2-write-4", "c2-write-5", "c2-write-6", "c2-roleplay-6"],
    },
    {
      unitNumber: 5,
      id: "c2-unit-5",
      titleVi: "Chặng 5: An toàn Mạng & Phát minh Khoa học",
      subtitleVi: "Cân bằng số Pomodoro, quy tắc bảo mật & review phim/nhạc",
      badgeEmoji: "🛡️",
      lessonIds: ["c2-speak-7", "c2-listen-8", "c2-write-7", "c2-write-8"],
    },
    {
      unitNumber: 6,
      id: "c2-unit-6",
      titleVi: "Chặng 6: Tinh thần Thể thao & Ẩm thực Đường phố Việt",
      subtitleVi: "Phở, bánh mì giòn & dẫn bạn quốc tế khám phá ẩm thực Việt",
      badgeEmoji: "🍜",
      lessonIds: ["c2-speak-8", "c2-read-8", "c2-roleplay-8"],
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
      titleVi: "Chặng 2: Đô thị Bền vững & Kinh tế Tuần hoàn",
      subtitleVi: "Năng lượng sạch, thiết kế mô-đun & gọi vốn dự án xanh",
      badgeEmoji: "🌍",
      lessonIds: ["c3-speak-2", "c3-speak-5", "c3-listen-2", "c3-listen-5", "c3-read-2", "c3-read-5", "c3-write-2", "c3-roleplay-3"],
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
      titleVi: "Chặng 5: Tâm lý Học & Tư duy Báo chí Chiều sâu",
      subtitleVi: "Bài giảng Behavioral Nudge, đọc hiểu suy luận & Paraphrasing B2",
      badgeEmoji: "📰",
      lessonIds: ["c3-speak-7", "c3-listen-8", "c3-read-8", "c3-write-7"],
    },
    {
      unitNumber: 6,
      id: "c3-unit-6",
      titleVi: "Chặng 6: Sáng kiến Thanh niên Toàn cầu & Viết luận B2+",
      subtitleVi: "Speaking Part 3, bài luận Problem-Solution & Diễn đàn Châu Á",
      badgeEmoji: "🎓",
      lessonIds: ["c3-speak-8", "c3-write-8", "c3-roleplay-8"],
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

export function getFreeExploreKey(profileId: string): string {
  return `bp_free_explore_${profileId}`;
}


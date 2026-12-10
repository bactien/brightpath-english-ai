import { useEffect, useMemo, useState } from "react";
import {
  Award,
  BookOpen,
  CheckCircle2,
  Compass,
  Headphones,
  Lock,
  Map as MapIcon,
  MessageCircle,
  Mic,
  PenTool,
  Play,
  Sparkles,
  Star,
  Unlock,
  X,
} from "lucide-react";
import { api } from "../services/api";
import {
  buildUnitCheckpointQuestions,
  computeGradeLearningPath,
  computeLearningPath,
  getFreeExploreKey,
  type ComputedLearningUnit,
  type UnitCheckpointQuestion,
} from "../services/learningPath";
import { getTierMeta } from "../services/curriculum";
import { playCelebrationChime, playClickPop, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { LessonProgressItem, LessonRecord, SchoolLevel, SkillKind, StudentProfile } from "../types";

interface LearningPathViewProps {
  profile: StudentProfile;
  onOpenLesson: (skill: SkillKind, lessonId: string) => void;
  onNavigateTab: (tab: "placement" | "assessment" | "grammar" | "vocab") => void;
  onProfileUpdated?: (p: StudentProfile) => void;
}

const SKILL_BADGE: Record<
  SkillKind,
  { label: string; icon: typeof Headphones; chipClass: string }
> = {
  speaking: { label: "Nói", icon: Mic, chipClass: "bg-rose-100 text-rose-800 border-rose-200" },
  listening: { label: "Nghe", icon: Headphones, chipClass: "bg-sky-100 text-sky-800 border-sky-200" },
  reading: { label: "Đọc", icon: BookOpen, chipClass: "bg-emerald-100 text-emerald-800 border-emerald-200" },
  writing: { label: "Viết", icon: PenTool, chipClass: "bg-amber-100 text-amber-800 border-amber-200" },
  roleplay: { label: "Giao tiếp", icon: MessageCircle, chipClass: "bg-violet-100 text-violet-800 border-violet-200" },
};

export function LearningPathView({
  profile,
  onOpenLesson,
  onNavigateTab,
  onProfileUpdated,
}: LearningPathViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [pathMode, setPathMode] = useState<"grade" | "level">(
    profile.grade >= 1 && profile.grade <= 9 ? "grade" : "level"
  );
  const [viewGrade, setViewGrade] = useState<number>(
    Math.min(9, Math.max(1, profile.grade))
  );
  const [viewLevel, setViewLevel] = useState<SchoolLevel>(profile.schoolLevel);
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [progress, setProgress] = useState<LessonProgressItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [checkpointUnit, setCheckpointUnit] = useState<ComputedLearningUnit | null>(null);
  const [checkpointQs, setCheckpointQs] = useState<UnitCheckpointQuestion[]>([]);
  const [checkpointAns, setCheckpointAns] = useState<Record<string, number>>({});
  const [checkpointSubmitted, setCheckpointSubmitted] = useState(false);
  const [checkpointScoreMsg, setCheckpointScoreMsg] = useState<string | null>(null);
  const [freeExplore, setFreeExplore] = useState<boolean>(() => {
    try {
      return localStorage.getItem(getFreeExploreKey(profile.id)) === "true";
    } catch {
      return false;
    }
  });

  useEffect(() => {
    setViewLevel(profile.schoolLevel);
    setViewGrade(Math.min(9, Math.max(1, profile.grade)));
    setPathMode(profile.grade >= 1 && profile.grade <= 9 ? "grade" : "level");
    try {
      setFreeExplore(localStorage.getItem(getFreeExploreKey(profile.id)) === "true");
    } catch {
      setFreeExplore(false);
    }
  }, [profile.id, profile.schoolLevel, profile.grade]);

  const effectiveFetchLevel: SchoolLevel =
    pathMode === "grade" ? (viewGrade <= 5 ? "cap1" : "cap2") : viewLevel;

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    Promise.all([api.listLessons(effectiveFetchLevel), api.listLessonProgress(profile.id)])
      .then(([ls, prog]) => {
        if (!cancelled) {
          setLessons(ls);
          setProgress(prog);
        }
      })
      .catch(console.error)
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [profile.id, effectiveFetchLevel]);

  const units = useMemo(
    () =>
      pathMode === "grade"
        ? computeGradeLearningPath(viewGrade, lessons, progress, freeExplore)
        : computeLearningPath(viewLevel, lessons, progress, freeExplore),
    [pathMode, viewGrade, viewLevel, lessons, progress, freeExplore]
  );

  const toggleFreeExplore = () => {
    playClickPop();
    const next = !freeExplore;
    setFreeExplore(next);
    try {
      localStorage.setItem(getFreeExploreKey(profile.id), next ? "true" : "false");
    } catch {
      // ignore storage errors
    }
  };

  const openUnitCheckpoint = (unit: ComputedLearningUnit) => {
    playClickPop();
    const qs = buildUnitCheckpointQuestions(unit.steps.map((s) => s.lesson));
    setCheckpointUnit(unit);
    setCheckpointQs(qs);
    setCheckpointAns({});
    setCheckpointSubmitted(false);
    setCheckpointScoreMsg(null);
  };

  const submitUnitCheckpoint = async () => {
    if (!checkpointUnit || checkpointQs.length === 0) return;
    setCheckpointSubmitted(true);
    const correct = checkpointQs.filter((q) => checkpointAns[q.id] === q.correctIndex).length;
    const pct = Math.round((correct / checkpointQs.length) * 100);
    const xp = Math.max(20, correct * 10);
    if (pct >= 75) playCelebrationChime();
    else playTryAgainTone();
    setCheckpointScoreMsg(
      `Bạn đạt ${correct}/${checkpointQs.length} câu (${pct}%) và nhận +${xp} XP cho ${checkpointUnit.titleVi}!`
    );
    try {
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "reading",
        lessonId: checkpointUnit.id,
        title: `Tốt nghiệp ${checkpointUnit.titleVi}`,
        score: pct,
        xpEarned: xp,
        durationSeconds: 180,
      });
      onProfileUpdated?.(updated);
    } catch (err) {
      console.error(err);
    }
  };

  const totalStars = units.reduce((acc, u) => acc + u.stars, 0);
  const maxStars = units.length * 3;
  const totalCompleted = units.reduce((acc, u) => acc + u.completedCount, 0);
  const totalLessons = units.reduce((acc, u) => acc + u.totalCount, 0);
  const overallPct = totalLessons > 0 ? Math.round((totalCompleted / totalLessons) * 100) : 0;

  return (
    <div className="space-y-5">
      {/* Header Banner */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
          <div>
            <div className="inline-flex items-center gap-1.5 rounded-full bg-indigo-100 px-3 py-1 text-xs font-bold text-indigo-800">
              <MapIcon className="h-3.5 w-3.5" />
              Bản đồ Hành trình K-12 • {totalLessons} bài theo Chặng
            </div>
            <h2 className="mt-2 text-xl font-extrabold text-slate-900">
              Lộ trình Học Tiếng Anh Từng Chặng (Skill Tree)
            </h2>
            <p className="mt-1 text-sm text-slate-600">
              Kết nối logic Ngữ âm/Nói → Nghe → Đọc → Viết → Giao tiếp theo chủ điểm, giúp học sinh đi từ nền tảng đến thành thạo không bị ngợp.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setPathMode("grade");
              }}
              className={`rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer transition ${
                pathMode === "grade"
                  ? `${theme.accentBg} text-white shadow-sm`
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
              }`}
            >
              🎯 Theo Khối Lớp (1–9)
            </button>
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setPathMode("level");
              }}
              className={`rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer transition ${
                pathMode === "level"
                  ? `${theme.accentBg} text-white shadow-sm`
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
              }`}
            >
              🗺️ Theo 6 Chặng Cấp học
            </button>
          </div>
        </div>

        {/* Grade 1-9 or Level Selector */}
        <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
          {pathMode === "grade" ? (
            <>
              <div className="flex flex-wrap items-center gap-1.5">
                {[1, 2, 3, 4, 5, 6, 7, 8, 9].map((g) => (
                  <button
                    key={g}
                    type="button"
                    onClick={() => {
                      playClickPop();
                      setViewGrade(g);
                    }}
                    className={`rounded-xl px-3 py-1.5 text-xs font-bold cursor-pointer transition ${
                      viewGrade === g
                        ? `${theme.accentBg} text-white shadow-sm`
                        : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                    }`}
                  >
                    Lớp {g}
                  </button>
                ))}
              </div>
              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  onClick={() => onNavigateTab("grammar")}
                  className="rounded-xl border border-amber-200 bg-amber-50 px-3 py-1.5 text-xs font-bold text-amber-900 hover:bg-amber-100 cursor-pointer"
                >
                  📘 Ngữ pháp Lớp {viewGrade}
                </button>
                <button
                  type="button"
                  onClick={() => onNavigateTab("vocab")}
                  className="rounded-xl border border-emerald-200 bg-emerald-50 px-3 py-1.5 text-xs font-bold text-emerald-900 hover:bg-emerald-100 cursor-pointer"
                >
                  🃏 Bộ từ SRS Lớp {viewGrade}
                </button>
              </div>
            </>
          ) : (
            <div className="flex flex-wrap items-center gap-2">
              {(["cap1", "cap2", "cap3"] as const).map((lv) => (
                <button
                  key={lv}
                  type="button"
                  onClick={() => {
                    playClickPop();
                    setViewLevel(lv);
                  }}
                  className={`rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer transition ${
                    viewLevel === lv
                      ? `${theme.accentBg} text-white shadow-sm`
                      : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                  }`}
                >
                  {lv === "cap1" ? "Cấp 1" : lv === "cap2" ? "Cấp 2" : "Cấp 3"}
                </button>
              ))}
            </div>
          )}
        </div>

        {/* Summary & Controls */}
        <div className="mt-4 flex flex-col gap-3 rounded-2xl border border-slate-200 bg-slate-50 p-4 sm:flex-row sm:items-center sm:justify-between">
          <div className="space-y-1 flex-1">
            <div className="flex items-center justify-between text-xs font-bold text-slate-700">
              <span>
                {pathMode === "grade"
                  ? `Tiến độ Lớp ${viewGrade} (Cơ bản → Nâng cao): ${totalCompleted}/${totalLessons} bài (${overallPct}%)`
                  : `Tiến độ cấp ${viewLevel.toUpperCase()}: ${totalCompleted}/${totalLessons} bài (${overallPct}%)`}
              </span>
              <span className="inline-flex items-center gap-1 text-amber-600">
                <Star className="h-4 w-4 fill-amber-400 text-amber-500" />
                {totalStars}/{maxStars} sao
              </span>
            </div>
            <div className="h-2.5 w-full overflow-hidden rounded-full bg-slate-200">
              <div
                className="h-full rounded-full bg-gradient-to-r from-sky-500 to-emerald-500 transition-all"
                style={{ width: `${overallPct}%` }}
              />
            </div>
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={toggleFreeExplore}
              className={`inline-flex min-h-[40px] items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-bold cursor-pointer transition ${
                freeExplore
                  ? "border-emerald-300 bg-emerald-50 text-emerald-800"
                  : "border-slate-300 bg-white text-slate-700 hover:bg-slate-100"
              }`}
            >
              {freeExplore ? <Unlock className="h-3.5 w-3.5" /> : <Lock className="h-3.5 w-3.5" />}
              {freeExplore ? "Đang bật: Mở tự do mọi chặng" : "Mở tuần tự (Bấm để mở tự do)"}
            </button>

            <button
              type="button"
              onClick={() => onNavigateTab("placement")}
              className="inline-flex min-h-[40px] items-center gap-1.5 rounded-xl border border-indigo-200 bg-indigo-50 px-3 py-1.5 text-xs font-bold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
            >
              <Compass className="h-3.5 w-3.5" />
              Kiểm tra xếp lớp
            </button>
          </div>
        </div>
      </div>

      {/* Units Timeline */}
      {loading ? (
        <div className={`border border-slate-200 bg-white p-8 text-center text-sm text-slate-500 ${theme.cardRadius}`}>
          Đang tải bản đồ lộ trình học tập...
        </div>
      ) : (
        <div className="space-y-4">
          {units.map((unit) => (
            <div
              key={unit.id}
              className={`border bg-white p-5 shadow-sm transition ${theme.cardRadius} ${
                unit.isCurrentFocus
                  ? "border-sky-400 ring-2 ring-sky-100"
                  : unit.unlocked
                    ? "border-slate-200"
                    : "border-slate-200 bg-slate-50/75 opacity-80"
              }`}
            >
              <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
                <div className="flex items-start gap-3">
                  <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-2xl bg-slate-100 text-2xl">
                    {unit.badgeEmoji}
                  </div>
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <h3 className="text-base font-extrabold text-slate-900">
                        {unit.titleVi}
                      </h3>
                      {unit.isCurrentFocus && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-sky-100 px-2.5 py-0.5 text-[11px] font-bold text-sky-800">
                          <Sparkles className="h-3 w-3" /> Đang khuyến nghị học
                        </span>
                      )}
                      {!unit.unlocked && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-slate-200 px-2.5 py-0.5 text-[11px] font-bold text-slate-700">
                          <Lock className="h-3 w-3" /> Học 40% chặng trước để mở
                        </span>
                      )}
                    </div>
                    <p className="mt-0.5 text-xs text-slate-600">{unit.subtitleVi}</p>
                  </div>
                </div>

                <div className="flex flex-wrap items-center gap-3">
                  <div className="flex items-center gap-0.5">
                    {[1, 2, 3].map((n) => (
                      <Star
                        key={n}
                        className={`h-4 w-4 ${
                          n <= unit.stars
                            ? "fill-amber-400 text-amber-500"
                            : "text-slate-300"
                        }`}
                      />
                    ))}
                  </div>
                  <span className="rounded-lg bg-slate-100 px-2.5 py-1 text-xs font-bold text-slate-700">
                    {unit.completedCount}/{unit.totalCount} bài ({unit.progressPercent}%)
                  </span>
                  {unit.unlocked && unit.nextLesson && (
                    <div className="flex flex-wrap gap-2">
                      <button
                        type="button"
                        onClick={() => openUnitCheckpoint(unit)}
                        className="inline-flex min-h-[38px] items-center gap-1 rounded-xl border border-amber-300 bg-amber-50 px-3 py-1.5 text-xs font-bold text-amber-900 hover:bg-amber-100 cursor-pointer"
                      >
                        <Award className="h-3.5 w-3.5 text-amber-600" />
                        Tốt nghiệp Chặng
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          playClickPop();
                          onOpenLesson(unit.nextLesson!.skill, unit.nextLesson!.id);
                        }}
                        className={`inline-flex min-h-[38px] items-center gap-1.5 rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-3.5 py-1.5 text-xs font-bold text-white cursor-pointer`}
                      >
                        <Play className="h-3.5 w-3.5" />
                        Học bài tiếp
                      </button>
                    </div>
                  )}
                </div>
              </div>

              {/* Lessons Grid inside Unit */}
              <div className="mt-4 grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
                {unit.steps.map((step) => {
                  const sk = SKILL_BADGE[step.lesson.skill];
                  const Icon = sk.icon;
                  return (
                    <button
                      key={step.lesson.id}
                      type="button"
                      disabled={!unit.unlocked}
                      onClick={() => {
                        playClickPop();
                        onOpenLesson(step.lesson.skill, step.lesson.id);
                      }}
                      className={`flex items-center justify-between gap-2.5 rounded-2xl border p-3 text-left transition ${
                        !unit.unlocked
                          ? "cursor-not-allowed border-slate-200 bg-slate-100/80 text-slate-400"
                          : step.completed
                            ? "border-emerald-200 bg-emerald-50/60 hover:bg-emerald-50 cursor-pointer"
                            : "border-slate-200 bg-white hover:border-sky-300 hover:bg-sky-50/40 cursor-pointer"
                      }`}
                    >
                      <div className="min-w-0 flex-1 space-y-1">
                        <div className="flex items-center gap-1.5">
                          <span
                            className={`inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[10px] font-bold ${sk.chipClass}`}
                          >
                            <Icon className="h-3 w-3" />
                            {sk.label}
                          </span>
                          <span className="text-[10px] font-semibold text-slate-400">
                            {step.lesson.cefr}
                          </span>
                          {step.lesson.difficultyTier && (
                            <span
                              className={`rounded-md border px-1.5 py-0.5 text-[10px] font-bold ${
                                getTierMeta(step.lesson.difficultyTier).badgeCls
                              }`}
                            >
                              {getTierMeta(step.lesson.difficultyTier).labelVi}
                            </span>
                          )}
                        </div>
                        <div className="truncate text-xs font-bold text-slate-900">
                          {step.lesson.titleVi}
                        </div>
                        <div className="truncate text-[11px] text-slate-500">
                          {step.lesson.title}
                        </div>
                      </div>
                      <div className="shrink-0">
                        {step.completed ? (
                          <div className="flex flex-col items-end">
                            <CheckCircle2 className="h-5 w-5 text-emerald-600" />
                            <span className="text-[10px] font-extrabold text-emerald-700">
                              {step.bestScore}%
                            </span>
                          </div>
                        ) : unit.unlocked ? (
                          <span className="inline-flex h-8 w-8 items-center justify-center rounded-full bg-slate-100 text-slate-700">
                            <Play className="h-3.5 w-3.5" />
                          </span>
                        ) : (
                          <Lock className="h-4 w-4 text-slate-400" />
                        )}
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>
          ))}

          {/* End-of-Path Benchmark CTA */}
          <div className={`border-2 border-indigo-200 bg-gradient-to-r from-indigo-50 to-sky-50 p-5 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between ${theme.cardRadius}`}>
            <div>
              <h4 className="text-base font-extrabold text-indigo-950">
                Sẵn sàng kiểm tra tổng hợp sau khi ôn xong các chặng?
              </h4>
              <p className="text-xs text-indigo-800">
                Làm bài Kiểm tra Đánh giá Năng lực 6 trục để xem biểu đồ tiến bộ và nhận gợi ý bài luyện bù thông minh!
              </p>
            </div>
            <button
              type="button"
              onClick={() => onNavigateTab("assessment")}
              className="inline-flex min-h-[42px] shrink-0 items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2 text-sm font-bold text-white hover:bg-indigo-700 cursor-pointer"
            >
              Mở Đánh giá Năng lực →
            </button>
          </div>
        </div>
      )}

      {/* Unit Checkpoint Modal */}
      {checkpointUnit && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-xs"
          onClick={() => setCheckpointUnit(null)}
        >
          <div
            className="max-h-[88vh] w-full max-w-2xl overflow-y-auto rounded-3xl bg-white p-6 shadow-2xl space-y-4"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-start justify-between gap-3 border-b border-slate-100 pb-3">
              <div>
                <div className="inline-flex items-center gap-1.5 text-xs font-bold uppercase text-amber-700">
                  <Award className="h-4 w-4" /> Thử thách Tốt nghiệp Chặng
                </div>
                <h3 className="mt-1 text-lg font-extrabold text-slate-900">
                  {checkpointUnit.titleVi}
                </h3>
              </div>
              <button
                type="button"
                onClick={() => setCheckpointUnit(null)}
                className="flex h-9 w-9 items-center justify-center rounded-full bg-slate-100 text-slate-700 cursor-pointer"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {checkpointScoreMsg && (
              <div className="rounded-2xl border border-emerald-200 bg-emerald-50 p-4 text-sm font-bold text-emerald-900">
                {checkpointScoreMsg}
              </div>
            )}

            <div className="space-y-4">
              {checkpointQs.map((q, qi) => (
                <div key={q.id} className="rounded-2xl border border-slate-200 bg-slate-50 p-4 space-y-2.5">
                  <div className="text-[11px] font-bold uppercase text-slate-400">
                    Câu {qi + 1}/{checkpointQs.length} • Từ bài: {q.sourceLessonTitle}
                  </div>
                  <div className="text-sm font-bold text-slate-900">{q.prompt}</div>
                  <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    {q.options.map((opt, oi) => {
                      const picked = checkpointAns[q.id] === oi;
                      let cls = "border-slate-200 bg-white hover:bg-slate-100";
                      if (checkpointSubmitted) {
                        if (oi === q.correctIndex) cls = "border-emerald-400 bg-emerald-50 text-emerald-900";
                        else if (picked) cls = "border-rose-400 bg-rose-50 text-rose-900";
                      } else if (picked) {
                        cls = "border-amber-500 bg-amber-50 text-amber-950";
                      }
                      return (
                        <button
                          key={oi}
                          type="button"
                          disabled={checkpointSubmitted}
                          onClick={() => {
                            playClickPop();
                            setCheckpointAns((prev) => ({ ...prev, [q.id]: oi }));
                          }}
                          className={`rounded-xl border p-2.5 text-left text-xs font-semibold cursor-pointer ${cls}`}
                        >
                          {opt}
                        </button>
                      );
                    })}
                  </div>
                  {checkpointSubmitted && (
                    <p className="text-xs text-slate-600">💡 {q.explanationVi}</p>
                  )}
                </div>
              ))}
            </div>

            {!checkpointSubmitted && checkpointQs.length > 0 && (
              <div className="flex justify-end gap-2 pt-2">
                <button
                  type="button"
                  disabled={Object.keys(checkpointAns).length < checkpointQs.length}
                  onClick={() => void submitUnitCheckpoint()}
                  className="min-h-[42px] rounded-xl bg-amber-500 px-5 py-2 text-sm font-bold text-white hover:bg-amber-600 disabled:opacity-50 cursor-pointer"
                >
                  Nộp Thử thách ({Object.keys(checkpointAns).length}/{checkpointQs.length})
                </button>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}


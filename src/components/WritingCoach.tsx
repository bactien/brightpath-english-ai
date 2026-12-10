import { useEffect, useState } from "react";
import { Check, History, PenTool, Sparkles } from "lucide-react";
import { api } from "../services/api";
import { filterLessonsByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { playCelebrationChime, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  LessonProgressItem,
  LessonRecord,
  SchoolLevel,
  StudentProfile,
  WritingFeedback,
  WritingSubmissionRecord,
} from "../types";
import { GradeTierFilter } from "./GradeTierFilter";

interface WritingContent {
  promptEn: string;
  promptVi: string;
  wordBank?: string[];
  starterTemplate?: string;
  minWords?: number;
  maxWords?: number;
}

interface WritingCoachProps {
  profile: StudentProfile;
  initialLessonId?: string | null;
  onProfileUpdated: (p: StudentProfile) => void;
}

export function WritingCoach({ profile, initialLessonId, onProfileUpdated }: WritingCoachProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [filterLevel, setFilterLevel] = useState<SchoolLevel>(profile.schoolLevel);
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [selected, setSelected] = useState<LessonRecord | null>(null);
  const [text, setText] = useState("");
  const [grading, setGrading] = useState(false);
  const [feedback, setFeedback] = useState<WritingFeedback | null>(null);
  const [history, setHistory] = useState<WritingSubmissionRecord[]>([]);
  const [focusMode, setFocusMode] = useState(false);
  const [savedMistakes, setSavedMistakes] = useState<Record<number, boolean>>({});
  const [gradeFilter, setGradeFilter] = useState<GradeFilter>("all");
  const [tierFilter, setTierFilter] = useState<TierFilter>("all");
  const [progressMap, setProgressMap] = useState<Record<string, LessonProgressItem>>({});

  const refreshProgress = () => {
    api
      .listLessonProgress(profile.id)
      .then((items) => {
        const next: Record<string, LessonProgressItem> = {};
        items.forEach((it) => {
          next[it.lessonId] = it;
        });
        setProgressMap(next);
      })
      .catch(console.error);
  };

  useEffect(() => {
    setFilterLevel(profile.schoolLevel);
    refreshProgress();
  }, [profile.id, profile.schoolLevel]);

  useEffect(() => {
    api
      .listLessons(filterLevel, "writing")
      .then((list) => {
        setLessons(list);
        const match = initialLessonId
          ? list.find((l) => l.id === initialLessonId)
          : undefined;
        setSelected(match ?? list[0] ?? null);
        setText("");
        setFeedback(null);
      })
      .catch(console.error);
  }, [filterLevel, initialLessonId]);

  useEffect(() => {
    api.listWritingSubmissions(profile.id).then(setHistory).catch(console.error);
  }, [profile.id]);

  const filteredLessons = filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter);

  useEffect(() => {
    if (filteredLessons.length === 0) return;
    if (!selected || !filteredLessons.some((l) => l.id === selected.id)) {
      setSelected(filteredLessons[0]);
      setText("");
      setFeedback(null);
    }
  }, [gradeFilter, tierFilter, lessons]);

  const content = (selected?.content ?? {}) as unknown as WritingContent;
  const wordCount = text.trim() ? text.trim().split(/\s+/).length : 0;

  const handleGrade = async () => {
    if (!selected || !text.trim()) return;
    setGrading(true);
    try {
      const fb = await api.gradeWriting({
        profileId: profile.id,
        lessonId: selected.id,
        schoolLevel: profile.schoolLevel,
        promptTitle: selected.title,
        submittedText: text,
      });
      setFeedback(fb);
      if (fb.overallScore >= 75) playCelebrationChime();
      else playTryAgainTone();
      const [updatedProfile, subs] = await Promise.all([
        api.getProgressOverview(profile.id).then((o) => o.profile),
        api.listWritingSubmissions(profile.id),
      ]);
      onProfileUpdated(updatedProfile);
      refreshProgress();
      setHistory(subs);
    } catch (e) {
      console.error(e);
    } finally {
      setGrading(false);
    }
  };

  return (
    <div className="space-y-5">
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <PenTool className="h-6 w-6 text-amber-500" />
              Gia sư Luyện Viết & Chấm Bài Rubric AI (Writing Coach)
            </h2>
            <p className="text-sm text-slate-600">
              Phân cấp từ viết câu ngắn (Cấp 1) → viết đoạn văn (Cấp 2) → viết luận (Cấp 3) kèm sửa lỗi chi tiết & gợi ý nâng cấp từ vựng.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={() => setFocusMode((v) => !v)}
              className={`rounded-lg border px-3 py-1.5 text-xs font-bold cursor-pointer ${
                focusMode
                  ? "border-amber-500 bg-amber-50 text-amber-900"
                  : "border-slate-300 bg-white text-slate-700 hover:bg-slate-50"
              }`}
            >
              {focusMode ? "Mở danh sách bài" : "🎯 Chế độ Tập trung"}
            </button>
            {(["cap1", "cap2", "cap3"] as const).map((lv) => (
              <button
                key={lv}
                onClick={() => setFilterLevel(lv)}
                className={`rounded-lg px-3 py-1.5 text-xs font-bold cursor-pointer ${
                  filterLevel === lv
                    ? `${theme.accentBg} text-white`
                    : "bg-slate-100 text-slate-600"
                }`}
              >
                {lv.toUpperCase()}
              </button>
            ))}
          </div>
        </div>

        {!focusMode && (
          <>
          <GradeTierFilter
            gradeFilter={gradeFilter}
            tierFilter={tierFilter}
            profileGrade={profile.grade}
            onChangeGrade={(g) => {
              setGradeFilter(g);
              if (typeof g === "number") {
                setFilterLevel(g <= 5 ? "cap1" : "cap2");
              }
            }}
            onChangeTier={setTierFilter}
          />
          <div className="mt-3 flex flex-wrap gap-2">
          {filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter).map((l) => {
            const done = progressMap[l.id];
            const tm = getTierMeta(l.difficultyTier);
            return (
              <button
                key={l.id}
                onClick={() => {
                  setSelected(l);
                  setFeedback(null);
                  setText("");
                }}
                className={`inline-flex items-center gap-1.5 rounded-xl border px-3.5 py-2 text-sm cursor-pointer ${
                  selected?.id === l.id
                    ? "border-amber-500 bg-amber-50 font-semibold text-amber-900"
                    : "border-slate-200 bg-slate-50 text-slate-700"
                }`}
              >
                <span>{l.titleVi}</span>
                <span className={`rounded border px-1.5 py-0 text-[10px] font-bold ${tm.badgeCls}`}>{tm.labelVi}</span>
                {done && (
                  <span className="rounded-full bg-emerald-100 px-1.5 py-0.5 text-[10px] font-bold text-emerald-800">
                    ✓ {done.bestScore}%
                  </span>
                )}
              </button>
            );
          })}
          </div>
          </>
        )}
      </div>

      {selected && (
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
          {/* Editor */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
            <div>
              <span className="rounded-full bg-amber-100 px-2.5 py-0.5 text-xs font-bold text-amber-800">
                {selected.cefr} • Mục tiêu {content.minWords ?? 10}–{content.maxWords ?? 150} từ
              </span>
              <h3 className="mt-2 text-lg font-bold text-slate-900">
                {selected.title}
              </h3>
              <p className="mt-1 text-sm text-slate-700">{content.promptEn}</p>
              <p className="mt-1 text-xs text-slate-500">{content.promptVi}</p>
            </div>

            {content.wordBank && content.wordBank.length > 0 && (
              <div>
                <span className="text-xs font-bold text-slate-500">
                  Từ khóa gợi ý (bấm để chèn nhanh):
                </span>
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {content.wordBank.map((w) => (
                    <button
                      key={w}
                      type="button"
                      onClick={() =>
                        setText((prev) =>
                          prev ? `${prev.trimEnd()} ${w} ` : `${w} `
                        )
                      }
                      className="rounded-lg border border-amber-200 bg-amber-50 px-2.5 py-1 text-xs font-semibold text-amber-900 hover:bg-amber-100 cursor-pointer"
                    >
                      + {w}
                    </button>
                  ))}
                </div>
              </div>
            )}

            <div className="space-y-2">
              <div className="flex items-center justify-between text-xs font-semibold text-slate-500">
                <span>Số từ hiện tại: {wordCount} từ</span>
                {content.starterTemplate && (
                  <button
                    type="button"
                    onClick={() => setText(content.starterTemplate || "")}
                    className="text-indigo-600 hover:underline cursor-pointer"
                  >
                    Dùng mẫu mở bài gợi ý
                  </button>
                )}
              </div>
              <textarea
                rows={9}
                value={text}
                onChange={(e) => setText(e.target.value)}
                placeholder="Viết câu trả lời hoặc bài luận tiếng Anh của bạn tại đây..."
                className="w-full rounded-2xl border border-slate-300 p-4 text-sm leading-relaxed focus:border-amber-500 focus:outline-none"
              />
            </div>

            <button
              onClick={handleGrade}
              disabled={grading || !text.trim()}
              className="flex w-full items-center justify-center gap-2 rounded-xl bg-amber-500 py-3 text-sm font-bold text-white shadow-sm hover:bg-amber-600 disabled:opacity-50 cursor-pointer"
            >
              <Sparkles className="h-4 w-4" />
              {grading ? "AI đang chấm bài & sửa lỗi..." : "Nộp bài để AI chấm & sửa lỗi"}
            </button>
          </div>

          {/* Feedback Panel */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
            <h3 className="text-base font-bold text-slate-900">
              Nhận xét & Sửa lỗi chi tiết
            </h3>
            {feedback ? (
              <div className="space-y-4">
                <div className="flex items-center justify-between rounded-2xl bg-gradient-to-r from-amber-50 to-emerald-50 p-4 border border-amber-200">
                  <div>
                    <div className="text-xs font-bold uppercase text-slate-500">
                      Điểm tổng thể
                    </div>
                    <div className="text-3xl font-extrabold text-slate-900">
                      {feedback.overallScore} / 100
                    </div>
                    <div className="text-[11px] text-slate-500">
                      Nguồn chấm: {feedback.providerUsed}
                    </div>
                  </div>
                  <div className="grid grid-cols-2 gap-2 text-xs">
                    <div className="rounded-lg bg-white px-2.5 py-1.5 font-semibold">
                      Đúng yêu cầu: {feedback.criteria.taskResponse}
                    </div>
                    <div className="rounded-lg bg-white px-2.5 py-1.5 font-semibold">
                      Mạch lạc: {feedback.criteria.coherence}
                    </div>
                    <div className="rounded-lg bg-white px-2.5 py-1.5 font-semibold">
                      Từ vựng: {feedback.criteria.vocabulary}
                    </div>
                    <div className="rounded-lg bg-white px-2.5 py-1.5 font-semibold">
                      Ngữ pháp: {feedback.criteria.grammar}
                    </div>
                  </div>
                </div>

                <p className="rounded-xl bg-slate-50 p-3.5 text-sm text-slate-800">
                  {feedback.summaryVi}
                </p>

                {feedback.corrections.length > 0 && (
                  <div className="space-y-2">
                    <h4 className="text-xs font-bold uppercase text-slate-500">
                      Điểm cần chỉnh sửa ({feedback.corrections.length})
                    </h4>
                    {feedback.corrections.map((c, idx) => (
                      <div
                        key={idx}
                        className="rounded-xl border border-rose-200 bg-rose-50/50 p-3 text-xs space-y-1.5"
                      >
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <div className="flex flex-wrap items-center gap-2">
                            <span className="rounded bg-rose-100 px-1.5 py-0.5 font-bold text-rose-800">
                              {c.errorType}
                            </span>
                            <span className="line-through text-rose-700 font-medium">
                              {c.original}
                            </span>
                            <span>→</span>
                            <span className="font-bold text-emerald-700">
                              {c.corrected}
                            </span>
                          </div>
                          <button
                            type="button"
                            disabled={Boolean(savedMistakes[idx])}
                            onClick={async () => {
                              await api.addMistakeNote({
                                profileId: profile.id,
                                sourceSkill: "writing",
                                itemText: c.original,
                                correctionText: c.corrected,
                                noteVi: `${c.errorType}: ${c.explanationVi}`,
                              });
                              setSavedMistakes((prev) => ({ ...prev, [idx]: true }));
                            }}
                            className="rounded-lg border border-rose-200 bg-white px-2 py-0.5 text-[11px] font-bold text-rose-800 hover:bg-rose-100 disabled:opacity-60 cursor-pointer"
                          >
                            {savedMistakes[idx] ? "✓ Đã lưu Lỗi" : "+ Lưu vào Sổ tay Lỗi"}
                          </button>
                        </div>
                        <p className="text-slate-700">{c.explanationVi}</p>
                      </div>
                    ))}
                  </div>
                )}

                {feedback.paraphrasedVersion && (
                  <div className="rounded-xl border border-emerald-200 bg-emerald-50/60 p-3.5 text-sm">
                    <div className="mb-1 flex items-center gap-1.5 text-xs font-bold uppercase text-emerald-800">
                      <Check className="h-4 w-4" />
                      Phiên bản gợi ý tự nhiên hơn
                    </div>
                    <p className="text-slate-900 leading-relaxed">
                      {feedback.paraphrasedVersion}
                    </p>
                  </div>
                )}

                {feedback.vocabularyUpgrades.length > 0 && (
                  <div>
                    <h4 className="text-xs font-bold uppercase text-slate-500">
                      Nâng cấp từ vựng (Vocabulary Upgrades)
                    </h4>
                    <ul className="mt-1.5 space-y-1 text-xs text-slate-700">
                      {feedback.vocabularyUpgrades.map((u, i) => (
                        <li key={i} className="rounded-lg bg-indigo-50 px-3 py-1.5 font-medium text-indigo-900">
                          ✨ {u}
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
              </div>
            ) : (
              <p className="mt-8 text-center text-sm text-slate-500">
                Viết bài bên trái rồi nhấn <strong>Nộp bài</strong> để nhận điểm theo 4 tiêu chí, chỉ ra lỗi sai và bản viết mẫu nâng cao.
              </p>
            )}

            {history.length > 0 && (
              <div className="border-t border-slate-200 pt-4">
                <h4 className="flex items-center gap-1.5 text-xs font-bold uppercase text-slate-500">
                  <History className="h-3.5 w-3.5" />
                  Bài viết đã lưu gần đây
                </h4>
                <div className="mt-2 space-y-1.5">
                  {history.slice(0, 3).map((sub) => (
                    <button
                      key={sub.id}
                      onClick={() => {
                        setText(sub.submittedText);
                        setFeedback(sub.feedback);
                      }}
                      className="flex w-full items-center justify-between rounded-xl bg-slate-50 px-3 py-2 text-left text-xs hover:bg-slate-100 cursor-pointer"
                    >
                      <span className="truncate font-semibold text-slate-800">
                        {sub.promptTitle}
                      </span>
                      <span className="ml-2 font-bold text-amber-700">
                        {sub.feedback.overallScore}/100
                      </span>
                    </button>
                  ))}
                </div>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}


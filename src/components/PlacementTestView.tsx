import { useEffect, useState } from "react";
import { CheckCircle2, Compass, RotateCcw, Sparkles, XCircle } from "lucide-react";
import { api } from "../services/api";
import { playCelebrationChime } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { PlacementQuestion, SchoolLevel, StudentProfile } from "../types";

interface PlacementTestViewProps {
  profile: StudentProfile;
  onProfileUpdated: (p: StudentProfile) => void;
}

export function PlacementTestView({
  profile,
  onProfileUpdated,
}: PlacementTestViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [questions, setQuestions] = useState<PlacementQuestion[]>([]);
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [submitted, setSubmitted] = useState(false);
  const [applying, setApplying] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    api.listPlacementQuestions().then(setQuestions).catch(console.error);
  }, []);

  const totalCorrect = questions.reduce((acc, q) => {
    return acc + (answers[q.id] === q.correctIndex ? 1 : 0);
  }, 0);

  const recommendLevel = (): { level: SchoolLevel; cefr: string; label: string } => {
    if (questions.length === 0) {
      return { level: profile.schoolLevel, cefr: profile.cefrLevel, label: "Giữ nguyên" };
    }
    const c1 = questions.filter((q) => q.targetLevel === "cap1" && answers[q.id] === q.correctIndex).length;
    const c2 = questions.filter((q) => q.targetLevel === "cap2" && answers[q.id] === q.correctIndex).length;
    const c3 = questions.filter((q) => q.targetLevel === "cap3" && answers[q.id] === q.correctIndex).length;

    if (c3 >= 3 && totalCorrect >= 10) {
      return { level: "cap3", cefr: "B2", label: "Cấp 3 • Trình độ B2" };
    }
    if ((c2 >= 3 && totalCorrect >= 7) || c3 >= 2) {
      return { level: "cap2", cefr: totalCorrect >= 9 ? "B1" : "A2", label: `Cấp 2 • Trình độ ${totalCorrect >= 9 ? "B1" : "A2"}` };
    }
    return {
      level: "cap1",
      cefr: c1 >= 3 ? "A1" : "Pre-A1",
      label: `Cấp 1 • Trình độ ${c1 >= 3 ? "A1" : "Pre-A1"}`,
    };
  };

  const handleSubmit = async () => {
    setSubmitted(true);
    playCelebrationChime();
    const score = questions.length > 0 ? Math.round((totalCorrect / questions.length) * 100) : 0;
    try {
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "reading",
        title: "Placement Test K-12",
        score,
        xpEarned: Math.max(15, totalCorrect * 8),
        durationSeconds: 180,
      });
      onProfileUpdated(updated);
    } catch (err) {
      console.error(err);
    }
  };

  const handleApplyRecommendation = async () => {
    const rec = recommendLevel();
    setApplying(true);
    try {
      const updated = await api.updateProfileLevel(profile.id, rec.level, rec.cefr);
      onProfileUpdated(updated);
      setMessage(`Đã cập nhật lộ trình của ${updated.name} sang ${rec.label}!`);
    } catch (err) {
      setMessage(String(err));
    } finally {
      setApplying(false);
    }
  };

  const reset = () => {
    setAnswers({});
    setSubmitted(false);
    setMessage(null);
  };

  const rec = recommendLevel();

  return (
    <div className="space-y-5">
      <div className={`border border-slate-200 bg-white p-6 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <Compass className="h-6 w-6 text-indigo-600" />
              Kiểm tra xếp lớp nhanh K-12 (Placement Test)
            </h2>
            <p className="mt-1 text-sm text-slate-600">
              {questions.length || 15} câu hỏi phân tầng từ Cấp 1 (Pre-A1/A1) → Cấp 2 (A2/B1) → Cấp 3 (B1/B2) giúp AI gợi ý lộ trình học chuẩn xác.
            </p>
          </div>
          {submitted && (
            <button
              onClick={reset}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 px-3.5 py-2 text-sm font-semibold text-slate-700 hover:bg-slate-50 cursor-pointer"
            >
              <RotateCcw className="h-4 w-4" />
              Làm lại
            </button>
          )}
        </div>
      </div>

      {submitted && (
        <div className={`border-2 border-indigo-200 bg-indigo-50 p-5 ${theme.cardRadius}`}>
          <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
            <div>
              <div className="text-sm font-semibold text-indigo-700">
                Kết quả: {totalCorrect} / {questions.length} câu đúng
              </div>
              <div className="mt-1 flex items-center gap-2 text-lg font-bold text-slate-900">
                <Sparkles className="h-5 w-5 text-amber-500" />
                Gợi ý lộ trình phù hợp: {rec.label}
              </div>
              {message && (
                <p className="mt-2 text-sm font-semibold text-emerald-700">{message}</p>
              )}
            </div>
            <button
              onClick={handleApplyRecommendation}
              disabled={applying}
              className="rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-bold text-white shadow-sm hover:bg-indigo-700 disabled:opacity-60 cursor-pointer"
            >
              {applying ? "Đang cập nhật..." : "Áp dụng lộ trình gợi ý"}
            </button>
          </div>
        </div>
      )}

      <div className="space-y-4">
        {questions.map((q, idx) => {
          const picked = answers[q.id];
          const isCorrect = picked === q.correctIndex;
          return (
            <div
              key={q.id}
              className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="rounded-full bg-slate-100 px-2.5 py-0.5 text-xs font-bold uppercase text-slate-600">
                  Câu {idx + 1} • {q.targetLevel.toUpperCase()} • {q.skillTag}
                </span>
                {submitted && (
                  <span
                    className={`inline-flex items-center gap-1 text-xs font-bold ${
                      isCorrect ? "text-emerald-600" : "text-rose-600"
                    }`}
                  >
                    {isCorrect ? (
                      <>
                        <CheckCircle2 className="h-4 w-4" /> Đúng
                      </>
                    ) : (
                      <>
                        <XCircle className="h-4 w-4" /> Chưa đúng
                      </>
                    )}
                  </span>
                )}
              </div>

              <p className="mt-2.5 text-base font-semibold text-slate-900">
                {q.promptEn}
              </p>
              <p className="text-sm text-slate-500">{q.promptVi}</p>

              <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
                {q.options.map((opt, oIdx) => {
                  const selected = picked === oIdx;
                  let cls =
                    "border-slate-200 bg-slate-50 text-slate-800 hover:border-indigo-300 hover:bg-indigo-50/50";
                  if (submitted) {
                    if (oIdx === q.correctIndex) {
                      cls = "border-emerald-500 bg-emerald-50 text-emerald-900 font-semibold";
                    } else if (selected) {
                      cls = "border-rose-400 bg-rose-50 text-rose-900";
                    }
                  } else if (selected) {
                    cls = "border-indigo-600 bg-indigo-50 text-indigo-900 font-semibold";
                  }
                  return (
                    <button
                      key={oIdx}
                      disabled={submitted}
                      onClick={() => setAnswers((prev) => ({ ...prev, [q.id]: oIdx }))}
                      className={`rounded-xl border px-4 py-2.5 text-left text-sm transition cursor-pointer ${cls}`}
                    >
                      <span className="mr-2 font-bold text-slate-400">
                        {String.fromCharCode(65 + oIdx)}.
                      </span>
                      {opt}
                    </button>
                  );
                })}
              </div>

              {submitted && (
                <div className="mt-3 rounded-xl bg-amber-50/80 px-3.5 py-2 text-xs text-amber-900">
                  <strong>Giải thích:</strong> {q.explanationVi}
                </div>
              )}
            </div>
          );
        })}
      </div>

      {!submitted && questions.length > 0 && (
        <div className="flex justify-end">
          <button
            onClick={handleSubmit}
            className={`rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-6 py-3 text-sm font-bold text-white shadow-md cursor-pointer`}
          >
            Nộp bài & Xem trình độ gợi ý ({Object.keys(answers).length}/{questions.length})
          </button>
        </div>
      )}
    </div>
  );
}


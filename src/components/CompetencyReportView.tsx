import { useEffect, useMemo, useState } from "react";
import {
  Award,
  CheckCircle2,
  ClipboardCheck,
  Download,
  Radar,
  RotateCcw,
  Sparkles,
  Volume2,
  XCircle,
} from "lucide-react";
import { api } from "../services/api";
import { speakEnglish, stopSpeaking } from "../services/audio";
import { buildParentReportHtml } from "../services/reportExport";
import { playCelebrationChime, playClickPop, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  AssessmentAttemptRecord,
  BenchmarkAssessment,
  CompetencyReport,
  SkillKind,
  SkillStat,
  StudentProfile,
} from "../types";

interface CompetencyReportViewProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: (p: StudentProfile) => void;
  onOpenRecommendedLesson: (skill: SkillKind | "vocab", lessonId: string | null) => void;
}

function SkillRadarSvg({
  axes,
}: {
  axes: Array<{ labelVi: string; score: number }>;
}) {
  const size = 280;
  const cx = size / 2;
  const cy = size / 2;
  const maxR = 92;
  const count = Math.max(3, axes.length);

  const pointAt = (idx: number, ratio: number) => {
    const angle = -Math.PI / 2 + (idx * 2 * Math.PI) / count;
    return {
      x: cx + Math.cos(angle) * maxR * ratio,
      y: cy + Math.sin(angle) * maxR * ratio,
    };
  };

  const rings = [0.25, 0.5, 0.75, 1];
  const dataPoints = axes
    .map((ax, i) => {
      const pt = pointAt(i, Math.max(0.08, Math.min(1, ax.score / 100)));
      return `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`;
    })
    .join(" ");

  return (
    <svg viewBox={`0 0 ${size} ${size}`} className="mx-auto w-full max-w-[290px]" aria-label="Biểu đồ Radar năng lực 6 trục">
      {rings.map((r) => {
        const pts = axes
          .map((_, i) => {
            const pt = pointAt(i, r);
            return `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`;
          })
          .join(" ");
        return (
          <polygon
            key={r}
            points={pts}
            fill="none"
            stroke="#e2e8f0"
            strokeWidth="1.2"
          />
        );
      })}

      {axes.map((ax, i) => {
        const edge = pointAt(i, 1);
        const labelPt = pointAt(i, 1.24);
        return (
          <g key={ax.labelVi}>
            <line x1={cx} y1={cy} x2={edge.x} y2={edge.y} stroke="#cbd5e1" strokeWidth="1" />
            <text
              x={labelPt.x}
              y={labelPt.y}
              textAnchor="middle"
              dominantBaseline="middle"
              className="fill-slate-700 text-[10px] font-bold"
            >
              {ax.labelVi}
            </text>
          </g>
        );
      })}

      <polygon
        points={dataPoints}
        fill="rgba(37, 99, 235, 0.22)"
        stroke="#2563eb"
        strokeWidth="2.4"
      />
      {axes.map((ax, i) => {
        const pt = pointAt(i, Math.max(0.08, Math.min(1, ax.score / 100)));
        return <circle key={ax.labelVi} cx={pt.x} cy={pt.y} r="4" fill="#1d4ed8" />;
      })}
    </svg>
  );
}

export function CompetencyReportView({
  profile,
  defaultAccent,
  onProfileUpdated,
  onOpenRecommendedLesson,
}: CompetencyReportViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [subTab, setSubTab] = useState<"report" | "benchmark">("report");
  const [report, setReport] = useState<CompetencyReport | null>(null);
  const [benchmarks, setBenchmarks] = useState<BenchmarkAssessment[]>([]);
  const [selectedBenchId, setSelectedBenchId] = useState<string>("");
  const [answers, setAnswers] = useState<Record<string, number>>({});
  const [submittedAttempt, setSubmittedAttempt] = useState<AssessmentAttemptRecord | null>(null);
  const [saving, setSaving] = useState(false);
  const [exportMsg, setExportMsg] = useState<string | null>(null);

  const loadData = async () => {
    try {
      const [rep, bList] = await Promise.all([
        api.getCompetencyReport(profile.id),
        api.listBenchmarkAssessments(),
      ]);
      setReport(rep);
      setBenchmarks(bList);
      const preferred =
        bList.find((b) => b.schoolLevel === profile.schoolLevel) ?? bList[0];
      if (preferred) setSelectedBenchId(preferred.id);
    } catch (err) {
      console.error(err);
    }
  };

  useEffect(() => {
    void loadData();
    setAnswers({});
    setSubmittedAttempt(null);
    return () => stopSpeaking();
  }, [profile.id, profile.schoolLevel]);

  const activeBenchmark = useMemo(
    () => benchmarks.find((b) => b.id === selectedBenchId) ?? benchmarks[0] ?? null,
    [benchmarks, selectedBenchId]
  );

  const handleSubmitBenchmark = async () => {
    if (!activeBenchmark || saving) return;
    setSaving(true);
    try {
      const totalQuestions = activeBenchmark.questions.length;
      const correctCount = activeBenchmark.questions.reduce(
        (acc, q) => acc + (answers[q.id] === q.correctIndex ? 1 : 0),
        0
      );
      const score = totalQuestions > 0 ? Math.round((correctCount / totalQuestions) * 100) : 0;

      const bySkill = new Map<string, { total: number; right: number }>();
      for (const q of activeBenchmark.questions) {
        const entry = bySkill.get(q.skill) ?? { total: 0, right: 0 };
        entry.total += 1;
        if (answers[q.id] === q.correctIndex) entry.right += 1;
        bySkill.set(q.skill, entry);
      }

      const skillBreakdown: SkillStat[] = Array.from(bySkill.entries()).map(
        ([skill, st]) => ({
          skill,
          completedCount: st.total,
          averageScore: Math.round((st.right / Math.max(1, st.total)) * 100),
        })
      );
      const weakSkills = skillBreakdown
        .filter((s) => s.averageScore < 70)
        .map((s) => s.skill);

      const summaryVi =
        score >= 85
          ? `Xuất sắc (${correctCount}/${totalQuestions} câu)! Học sinh nắm rất vững chuẩn ${activeBenchmark.cefrTarget}.`
          : score >= 60
            ? `Khá tốt (${correctCount}/${totalQuestions} câu). Cần củng cố thêm phần: ${weakSkills.join(", ") || "ôn đều các kỹ năng"}.`
            : `Đạt ${correctCount}/${totalQuestions} câu — nên ôn lại Lộ trình các chặng đầu để vững nền tảng hơn.`;

      const saved = await api.submitAssessment({
        profileId: profile.id,
        assessmentId: activeBenchmark.id,
        title: activeBenchmark.titleVi,
        schoolLevel: activeBenchmark.schoolLevel,
        totalQuestions,
        correctCount,
        score,
        skillBreakdown,
        weakSkills,
        summaryVi,
        durationSeconds: 300,
      });
      setSubmittedAttempt(saved);
      if (score >= 75) playCelebrationChime();
      else playTryAgainTone();

      const updatedReport = await api.getCompetencyReport(profile.id);
      setReport(updatedReport);
      onProfileUpdated(updatedReport.profile);
    } catch (err) {
      console.error(err);
    } finally {
      setSaving(false);
    }
  };

  const handleDownloadHtmlReport = () => {
    if (!report) return;
    playClickPop();
    const html = buildParentReportHtml(report);
    const blob = new Blob([html], { type: "text/html;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    const safeName = profile.name.replace(/[^\w\u00C0-\u024F-]+/g, "_");
    a.href = url;
    a.download = `BrightPath-BaoCao-${safeName}-${new Date().toISOString().slice(0, 10)}.html`;
    a.click();
    URL.revokeObjectURL(url);
    setExportMsg("Đã tải file Báo cáo HTML (mở bằng trình duyệt và chọn In → Lưu PDF cực đẹp)!");
  };

  const mapAxisSkillToTarget = (skill: string): SkillKind | "vocab" => {
    if (skill === "listening" || skill === "speaking" || skill === "reading" || skill === "writing" || skill === "roleplay") {
      return skill;
    }
    return "vocab";
  };

  return (
    <div className="space-y-5">
      {/* Header & Mode Switch */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-extrabold text-slate-900">
              <Radar className="h-6 w-6 text-indigo-600" />
              Theo dõi & Đánh giá Năng lực Học sinh
            </h2>
            <p className="mt-1 text-sm text-slate-600">
              Phân tích 6 trục năng lực, chẩn đoán kỹ năng cần bù, làm đề đánh giá tổng hợp và xuất báo cáo cho phụ huynh.
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setSubTab("report");
              }}
              className={`min-h-[40px] rounded-xl px-4 py-2 text-xs font-bold cursor-pointer ${
                subTab === "report"
                  ? `${theme.accentBg} text-white`
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
              }`}
            >
              📊 Phân tích Năng lực
            </button>
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setSubTab("benchmark");
              }}
              className={`min-h-[40px] rounded-xl px-4 py-2 text-xs font-bold cursor-pointer ${
                subTab === "benchmark"
                  ? "bg-violet-600 text-white"
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
              }`}
            >
              📝 Đề Kiểm tra Tổng hợp
            </button>
          </div>
        </div>
      </div>

      {subTab === "report" && report && (
        <>
          {/* Summary KPI + Export */}
          <div className={`border border-indigo-200 bg-gradient-to-r from-indigo-50 via-white to-sky-50 p-5 shadow-sm ${theme.cardRadius}`}>
            <div className="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
              <div className="space-y-2 max-w-2xl">
                <div className="flex flex-wrap items-center gap-2 text-xs font-bold">
                  <span className="rounded-full bg-indigo-100 px-3 py-1 text-indigo-900">
                    Điểm năng lực: {report.overallScore}/100
                  </span>
                  <span className="rounded-full bg-emerald-100 px-3 py-1 text-emerald-900">
                    CEFR ước tính: {report.estimatedCefr}
                  </span>
                  <span className="rounded-full bg-amber-100 px-3 py-1 text-amber-900">
                    Tuần qua: {report.weeklyMinutes} phút • {report.totalLessonsCompleted} bài
                  </span>
                </div>
                <p className="text-sm font-medium text-slate-700 leading-relaxed">
                  {report.parentSummaryVi}
                </p>
              </div>
              <button
                type="button"
                onClick={handleDownloadHtmlReport}
                className="inline-flex min-h-[44px] shrink-0 items-center justify-center gap-2 rounded-xl bg-indigo-600 px-4 py-2.5 text-sm font-bold text-white hover:bg-indigo-700 cursor-pointer"
              >
                <Download className="h-4 w-4" />
                Xuất Báo cáo Phụ huynh (.html)
              </button>
            </div>
            {exportMsg && (
              <p className="mt-3 text-xs font-semibold text-emerald-700">{exportMsg}</p>
            )}
          </div>

          {/* Radar Chart + Skill Diagnostics */}
          <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
            <div className={`lg:col-span-5 border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
              <h3 className="text-base font-bold text-slate-900">
                Biểu đồ Radar 6 Trục Năng lực
              </h3>
              <p className="mt-0.5 text-xs text-slate-500">
                Thể hiện độ cân bằng giữa Nghe, Nói, Đọc, Viết, Giao tiếp và Vốn từ vựng SRS.
              </p>
              <div className="mt-4">
                <SkillRadarSvg axes={report.radarAxes} />
              </div>
              <div className="mt-3 space-y-2 border-t border-slate-100 pt-3 text-xs">
                <div>
                  <strong className="text-emerald-700">Điểm mạnh nổi bật:</strong>
                  <ul className="mt-1 list-disc pl-4 text-slate-600 space-y-0.5">
                    {report.strengthsVi.map((s) => (
                      <li key={s}>{s}</li>
                    ))}
                  </ul>
                </div>
                <div>
                  <strong className="text-amber-700">Kỹ năng cần ưu tiên:</strong>
                  <ul className="mt-1 list-disc pl-4 text-slate-600 space-y-0.5">
                    {report.skillGapsVi.map((g) => (
                      <li key={g}>{g}</li>
                    ))}
                  </ul>
                </div>
              </div>
            </div>

            <div className={`lg:col-span-7 border border-slate-200 bg-white p-5 shadow-sm space-y-3 ${theme.cardRadius}`}>
              <h3 className="text-base font-bold text-slate-900">
                Chẩn đoán từng Kỹ năng & Gợi ý Luyện bù Mục tiêu
              </h3>
              <div className="space-y-3">
                {report.radarAxes.map((axis) => (
                  <div
                    key={axis.skill}
                    className="rounded-2xl border border-slate-200 bg-slate-50 p-3.5"
                  >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="flex items-center gap-2">
                        <span className="text-sm font-extrabold text-slate-900">
                          {axis.labelVi}
                        </span>
                        <span
                          className={`rounded-full px-2 py-0.5 text-[11px] font-bold ${
                            axis.status === "strong"
                              ? "bg-emerald-100 text-emerald-800"
                              : axis.status === "steady"
                                ? "bg-sky-100 text-sky-800"
                                : "bg-amber-100 text-amber-800"
                          }`}
                        >
                          {axis.status === "strong"
                            ? "Vững vàng"
                            : axis.status === "steady"
                              ? "Đang tiến bộ"
                              : "Cần ưu tiên"}
                        </span>
                      </div>
                      <span className="text-sm font-extrabold text-indigo-700">
                        {axis.score}/100
                      </span>
                    </div>

                    <div className="mt-2 h-2 w-full overflow-hidden rounded-full bg-slate-200">
                      <div
                        className={`h-full transition-all ${
                          axis.status === "strong"
                            ? "bg-emerald-500"
                            : axis.status === "steady"
                              ? "bg-sky-500"
                              : "bg-amber-500"
                        }`}
                        style={{ width: `${Math.min(100, Math.max(4, axis.score))}%` }}
                      />
                    </div>

                    <div className="mt-2 flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
                      <p className="text-xs text-slate-600">{axis.weaknessNoteVi}</p>
                      <button
                        type="button"
                        onClick={() => {
                          playClickPop();
                          onOpenRecommendedLesson(
                            mapAxisSkillToTarget(axis.skill),
                            axis.recommendedLessonId
                          );
                        }}
                        className="inline-flex shrink-0 items-center gap-1 rounded-xl border border-indigo-200 bg-white px-3 py-1.5 text-xs font-bold text-indigo-700 hover:bg-indigo-50 cursor-pointer"
                      >
                        <Sparkles className="h-3.5 w-3.5" />
                        Luyện bù ngay →
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {/* Recent Assessment Attempts */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
            <div className="flex items-center justify-between gap-2">
              <h3 className="flex items-center gap-2 text-base font-bold text-slate-900">
                <Award className="h-5 w-5 text-amber-500" />
                Lịch sử Bài Kiểm tra Đánh giá Tổng hợp ({report.recentAssessments.length})
              </h3>
              <button
                type="button"
                onClick={() => setSubTab("benchmark")}
                className="text-xs font-bold text-indigo-600 hover:underline cursor-pointer"
              >
                Làm bài kiểm tra mới →
              </button>
            </div>
            {report.recentAssessments.length > 0 ? (
              <div className="mt-3 space-y-2">
                {report.recentAssessments.map((att) => (
                  <div
                    key={att.id}
                    className="flex flex-col gap-2 rounded-xl border border-slate-200 bg-slate-50 p-3 sm:flex-row sm:items-center sm:justify-between"
                  >
                    <div>
                      <div className="text-sm font-bold text-slate-900">{att.title}</div>
                      <div className="text-xs text-slate-600">{att.summaryVi}</div>
                    </div>
                    <div className="shrink-0 text-right">
                      <div className="text-sm font-extrabold text-emerald-700">
                        {att.correctCount}/{att.totalQuestions} câu ({att.score}/100)
                      </div>
                      <div className="text-[11px] text-slate-400">
                        {att.createdAt.slice(0, 10)}
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <p className="mt-3 text-sm text-slate-500">
                Chưa có bài kiểm tra tổng hợp nào. Hãy chuyển sang tab{" "}
                <strong>Đề Kiểm tra Tổng hợp</strong> để đo năng lực toàn diện!
              </p>
            )}
          </div>
        </>
      )}

      {subTab === "benchmark" && activeBenchmark && (
        <div className="space-y-4">
          <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-3 ${theme.cardRadius}`}>
            <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
              <div>
                <h3 className="flex items-center gap-2 text-lg font-extrabold text-slate-900">
                  <ClipboardCheck className="h-5 w-5 text-violet-600" />
                  {activeBenchmark.titleVi}
                </h3>
                <p className="mt-1 text-xs text-slate-600">
                  Mục tiêu: <strong>{activeBenchmark.cefrTarget}</strong> • {activeBenchmark.descriptionVi}
                </p>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {benchmarks.map((b) => (
                  <button
                    key={b.id}
                    type="button"
                    onClick={() => {
                      stopSpeaking();
                      setSelectedBenchId(b.id);
                      setAnswers({});
                      setSubmittedAttempt(null);
                    }}
                    className={`rounded-xl px-3 py-1.5 text-xs font-bold cursor-pointer ${
                      b.id === activeBenchmark.id
                        ? "bg-violet-600 text-white"
                        : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                    }`}
                  >
                    Đề {b.schoolLevel.toUpperCase()}
                  </button>
                ))}
              </div>
            </div>
          </div>

          {submittedAttempt && (
            <div className={`border-2 border-emerald-200 bg-emerald-50 p-5 ${theme.cardRadius}`}>
              <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                <div>
                  <div className="text-lg font-extrabold text-emerald-950">
                    Kết quả: {submittedAttempt.correctCount}/{submittedAttempt.totalQuestions} câu ({submittedAttempt.score}/100 điểm)
                  </div>
                  <p className="mt-1 text-sm text-emerald-900">{submittedAttempt.summaryVi}</p>
                </div>
                <div className="flex gap-2">
                  <button
                    type="button"
                    onClick={() => {
                      setAnswers({});
                      setSubmittedAttempt(null);
                    }}
                    className="inline-flex items-center gap-1.5 rounded-xl border border-emerald-300 bg-white px-3.5 py-2 text-xs font-bold text-emerald-900 cursor-pointer"
                  >
                    <RotateCcw className="h-3.5 w-3.5" /> Làm lại đề này
                  </button>
                  <button
                    type="button"
                    onClick={() => setSubTab("report")}
                    className="rounded-xl bg-emerald-600 px-3.5 py-2 text-xs font-bold text-white hover:bg-emerald-700 cursor-pointer"
                  >
                    Xem Biểu đồ Radar →
                  </button>
                </div>
              </div>
            </div>
          )}

          <div className="space-y-4">
            {activeBenchmark.questions.map((q, idx) => {
              const chosen = answers[q.id];
              const isRight = chosen === q.correctIndex;
              return (
                <div
                  key={q.id}
                  className={`border border-slate-200 bg-white p-5 shadow-sm space-y-3 ${theme.cardRadius}`}
                >
                  <div className="flex items-center justify-between gap-2 text-xs">
                    <span className="rounded-full bg-slate-100 px-2.5 py-0.5 font-bold uppercase text-slate-700">
                      Câu {idx + 1} • {q.skill}
                    </span>
                    {q.audioScript && (
                      <button
                        type="button"
                        onClick={() =>
                          void speakEnglish(
                            q.audioScript!,
                            defaultAccent,
                            theme.defaultSpeechRate,
                            profile.schoolLevel === "cap1" ? "kid_friendly" : "teacher"
                          )
                        }
                        className="inline-flex items-center gap-1.5 rounded-xl bg-sky-100 px-3 py-1.5 font-bold text-sky-900 hover:bg-sky-200 cursor-pointer"
                      >
                        <Volume2 className="h-4 w-4" />
                        Nghe Audio câu hỏi
                      </button>
                    )}
                  </div>

                  {q.passage && (
                    <div className="rounded-xl border border-emerald-200 bg-emerald-50/60 p-3 text-sm text-slate-800 leading-relaxed">
                      {q.passage}
                    </div>
                  )}

                  <div>
                    <div className="text-sm font-bold text-slate-900">{q.promptEn}</div>
                    <div className="text-xs text-slate-500">{q.promptVi}</div>
                  </div>

                  <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    {q.options.map((opt, oIdx) => {
                      const picked = chosen === oIdx;
                      let cls = "border-slate-200 bg-slate-50 hover:bg-slate-100";
                      if (submittedAttempt) {
                        if (oIdx === q.correctIndex) {
                          cls = "border-emerald-400 bg-emerald-50 text-emerald-900";
                        } else if (picked) {
                          cls = "border-rose-400 bg-rose-50 text-rose-900";
                        }
                      } else if (picked) {
                        cls = "border-violet-500 bg-violet-50 text-violet-950";
                      }
                      return (
                        <button
                          key={oIdx}
                          type="button"
                          disabled={Boolean(submittedAttempt)}
                          onClick={() => {
                            playClickPop();
                            setAnswers((prev) => ({ ...prev, [q.id]: oIdx }));
                          }}
                          className={`rounded-xl border p-3 text-left text-xs font-semibold transition cursor-pointer ${cls}`}
                        >
                          {String.fromCharCode(65 + oIdx)}. {opt}
                        </button>
                      );
                    })}
                  </div>

                  {submittedAttempt && (
                    <div
                      className={`flex items-start gap-2 rounded-xl p-3 text-xs ${
                        isRight ? "bg-emerald-50 text-emerald-900" : "bg-amber-50 text-amber-900"
                      }`}
                    >
                      {isRight ? (
                        <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-600" />
                      ) : (
                        <XCircle className="h-4 w-4 shrink-0 text-rose-600" />
                      )}
                      <span>{q.explanationVi}</span>
                    </div>
                  )}
                </div>
              );
            })}
          </div>

          {!submittedAttempt && (
            <div className="flex justify-end">
              <button
                type="button"
                disabled={saving || Object.keys(answers).length < activeBenchmark.questions.length}
                onClick={handleSubmitBenchmark}
                className="min-h-[46px] rounded-xl bg-violet-600 px-6 py-2.5 text-sm font-bold text-white shadow-sm hover:bg-violet-700 disabled:opacity-50 cursor-pointer"
              >
                {saving
                  ? "Đang chấm bài & lưu kết quả..."
                  : `Nộp Đề Kiểm tra (${Object.keys(answers).length}/${activeBenchmark.questions.length} câu)`}
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}


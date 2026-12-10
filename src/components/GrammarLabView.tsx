import { useCallback, useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Award,
  BookOpen,
  BookmarkPlus,
  CheckCircle2,
  Clock,
  Eraser,
  GraduationCap,
  HelpCircle,
  Lightbulb,
  Play,
  RotateCcw,
  Sparkles,
  Trophy,
  Volume2,
  XCircle,
} from "lucide-react";
import { api } from "../services/api";
import { speakMixedText, speakText, stopSpeaking } from "../services/audio";
import {
  buildGrammarAttemptPayload,
  formatCountdownMmSs,
  isGrammarAnswerCorrect,
  scoreGrammarSession,
  summarizeGradeProgress,
  type GrammarScoreSummary,
} from "../services/grammar";
import {
  playCelebrationChime,
  playClickPop,
  playCorrectChime,
  playTryAgainTone,
} from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  GrammarExercise,
  GrammarMistakeExplainResponse,
  GrammarProgressItem,
  GrammarTopic,
  StudentProfile,
} from "../types";

interface GrammarLabViewProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: () => void;
}

type GrammarTab = "theory" | "practice" | "exam";

const GRADES = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;

export function GrammarLabView({
  profile,
  defaultAccent,
  onProfileUpdated,
}: GrammarLabViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;

  const [selectedGrade, setSelectedGrade] = useState<number>(() =>
    Math.min(9, Math.max(1, profile.grade || 1))
  );
  const [topics, setTopics] = useState<GrammarTopic[]>([]);
  const [progress, setProgress] = useState<GrammarProgressItem[]>([]);
  const [selectedTopicId, setSelectedTopicId] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<GrammarTab>("theory");
  const [loading, setLoading] = useState(true);

  // Interactive practice state
  const [practiceExercises, setPracticeExercises] = useState<GrammarExercise[]>([]);
  const [isCustomDrill, setIsCustomDrill] = useState(false);
  const [practiceIdx, setPracticeIdx] = useState(0);
  const [practiceAnswers, setPracticeAnswers] = useState<Record<string, string>>({});
  const [practiceChecked, setPracticeChecked] = useState<Record<string, boolean>>({});
  const [practiceFinishedSummary, setPracticeFinishedSummary] =
    useState<GrammarScoreSummary | null>(null);

  // Exam timer mode state
  const [examStarted, setExamStarted] = useState(false);
  const [examAnswers, setExamAnswers] = useState<Record<string, string>>({});
  const [examRemainingSec, setExamRemainingSec] = useState(0);
  const [examSummary, setExamSummary] = useState<GrammarScoreSummary | null>(null);
  const [submitting, setSubmitting] = useState(false);

  // AI Explain & Custom Drill
  const [aiExplanations, setAiExplanations] = useState<
    Record<string, GrammarMistakeExplainResponse>
  >({});
  const [explainingId, setExplainingId] = useState<string | null>(null);
  const [customDrillInput, setCustomDrillInput] = useState("");
  const [drillLoading, setDrillLoading] = useState(false);
  const [drillError, setDrillError] = useState<string | null>(null);
  const [savedNoticeMap, setSavedNoticeMap] = useState<Record<string, string>>({});

  useEffect(() => {
    setSelectedGrade(Math.min(9, Math.max(1, profile.grade || 1)));
    setSelectedTopicId(null);
  }, [profile.id, profile.grade]);

  const loadData = useCallback(async () => {
    setLoading(true);
    try {
      const [allTopics, prog] = await Promise.all([
        api.listGrammarTopics(),
        api.listGrammarProgress(profile.id),
      ]);
      setTopics(allTopics);
      setProgress(prog);
    } finally {
      setLoading(false);
    }
  }, [profile.id]);

  useEffect(() => {
    void loadData();
    return () => {
      stopSpeaking();
    };
  }, [loadData]);

  const gradeTopics = useMemo(
    () => topics.filter((t) => t.grade === selectedGrade),
    [topics, selectedGrade]
  );

  const selectedTopic = useMemo(() => {
    if (gradeTopics.length === 0) return undefined;
    return gradeTopics.find((t) => t.id === selectedTopicId) ?? gradeTopics[0];
  }, [gradeTopics, selectedTopicId]);

  useEffect(() => {
    if (!selectedTopic) return;
    setSelectedTopicId(selectedTopic.id);
    setPracticeExercises(selectedTopic.exercises);
    setIsCustomDrill(false);
    setPracticeIdx(0);
    setPracticeAnswers({});
    setPracticeChecked({});
    setPracticeFinishedSummary(null);
    setExamStarted(false);
    setExamAnswers({});
    setExamRemainingSec(selectedTopic.durationMinutes * 60);
    setExamSummary(null);
    setAiExplanations({});
    setDrillError(null);
    setActiveTab(selectedTopic.isExam ? "exam" : "theory");
  }, [selectedTopic?.id]);

  const progressMap = useMemo(
    () => new Map(progress.map((p) => [p.topicId, p])),
    [progress]
  );

  const gradeStats = useMemo(
    () => summarizeGradeProgress(topics, progress, selectedGrade),
    [topics, progress, selectedGrade]
  );

  const finishExam = useCallback(
    async (topic: GrammarTopic, answersSnapshot: Record<string, string>) => {
      if (examSummary || submitting) return;
      setSubmitting(true);
      try {
        const summary = scoreGrammarSession(topic.exercises, answersSnapshot);
        setExamSummary(summary);
        setExamStarted(false);
        const totalDuration = topic.durationMinutes * 60;
        const spent = Math.max(30, totalDuration - examRemainingSec);
        await api.submitGrammarAttempt(
          buildGrammarAttemptPayload(profile.id, topic, summary, spent)
        );
        if (summary.percentScore >= 75) playCelebrationChime();
        else playClickPop();
        await loadData();
        onProfileUpdated();
      } finally {
        setSubmitting(false);
      }
    },
    [examRemainingSec, examSummary, loadData, onProfileUpdated, profile.id, submitting]
  );

  // Countdown tick for Exam mode
  useEffect(() => {
    if (!examStarted || examSummary || !selectedTopic) return;
    if (examRemainingSec <= 0) {
      void finishExam(selectedTopic, examAnswers);
      return;
    }
    const timer = window.setInterval(() => {
      setExamRemainingSec((prev) => prev - 1);
    }, 1000);
    return () => window.clearInterval(timer);
  }, [examAnswers, examRemainingSec, examStarted, examSummary, finishExam, selectedTopic]);

  const voiceRole =
    selectedGrade <= 5 ? "kid_friendly" : selectedGrade <= 9 ? "teacher" : "academic";
  const speechRate = selectedGrade <= 3 ? 0.85 : selectedGrade <= 5 ? 0.92 : 1.0;

  const handleCheckPracticeQuestion = (ex: GrammarExercise) => {
    const val = (practiceAnswers[ex.id] ?? "").trim();
    if (!val) return;
    setPracticeChecked((prev) => ({ ...prev, [ex.id]: true }));
    if (isGrammarAnswerCorrect(val, ex)) {
      playCorrectChime();
    } else {
      playTryAgainTone();
    }
  };

  const handleFinishPractice = async () => {
    if (!selectedTopic || submitting) return;
    setSubmitting(true);
    try {
      const checkedAll: Record<string, boolean> = {};
      for (const ex of practiceExercises) checkedAll[ex.id] = true;
      setPracticeChecked(checkedAll);

      const summary = scoreGrammarSession(practiceExercises, practiceAnswers);
      setPracticeFinishedSummary(summary);

      const targetTopic: GrammarTopic = isCustomDrill
        ? {
          ...selectedTopic,
          id: `${selectedTopic.id}-ai`,
          title: customDrillInput.trim() || selectedTopic.title,
          titleVi: `AI Drill: ${customDrillInput.trim() || selectedTopic.titleVi}`,
          isExam: false,
        }
        : selectedTopic;

      await api.submitGrammarAttempt(
        buildGrammarAttemptPayload(
          profile.id,
          targetTopic,
          summary,
          Math.max(45, practiceExercises.length * 25)
        )
      );
      if (summary.percentScore >= 80) playCelebrationChime();
      else playClickPop();
      await loadData();
      onProfileUpdated();
    } finally {
      setSubmitting(false);
    }
  };

  const handleExplainMistake = async (ex: GrammarExercise, userAnswer: string) => {
    if (!selectedTopic) return;
    setExplainingId(ex.id);
    try {
      const res = await api.explainGrammarMistake({
        schoolLevel: selectedTopic.schoolLevel,
        topicId: selectedTopic.id,
        prompt: ex.prompt,
        userAnswer,
        correctAnswer: ex.correctAnswer,
        baseExplanationVi: ex.explanationVi,
      });
      setAiExplanations((prev) => ({ ...prev, [ex.id]: res }));
    } finally {
      setExplainingId(null);
    }
  };

  const handleSaveToMistakeAndSrs = async (ex: GrammarExercise) => {
    try {
      await api.addMistakeNote({
        profileId: profile.id,
        sourceSkill: "writing",
        itemText: `${ex.grammarPoint}: ${ex.correctAnswer}`,
        correctionText: ex.correctAnswer,
        noteVi: `${ex.prompt} — ${ex.explanationVi}`,
      });
      await api.addVocabCard({
        profileId: profile.id,
        word: ex.correctAnswer,
        phonetic: ex.grammarPoint,
        meaningVi: ex.explanationVi,
        partOfSpeech: "grammar",
        exampleEn: ex.prompt.replace("___", ex.correctAnswer),
        exampleVi: `Ngữ pháp Lớp ${selectedGrade} (${ex.grammarPoint})`,
        schoolLevel: selectedGrade <= 5 ? "cap1" : "cap2",
      });
      playCorrectChime();
      setSavedNoticeMap((prev) => ({
        ...prev,
        [ex.id]: "Đã lưu vào Sổ tay lỗi & Thẻ SRS!",
      }));
    } catch {
      setSavedNoticeMap((prev) => ({
        ...prev,
        [ex.id]: "Đã có sẵn trong Sổ tay!",
      }));
    }
  };

  const handleGenerateCustomDrill = async () => {
    const focus =
      customDrillInput.trim() || selectedTopic?.titleVi || `Ngữ pháp Lớp ${selectedGrade}`;
    setDrillLoading(true);
    setDrillError(null);
    try {
      const items = await api.generateCustomGrammarDrill(selectedGrade, focus);
      setPracticeExercises(items);
      setIsCustomDrill(true);
      setPracticeIdx(0);
      setPracticeAnswers({});
      setPracticeChecked({});
      setPracticeFinishedSummary(null);
      setActiveTab("practice");
      playClickPop();
    } catch (err) {
      setDrillError(err instanceof Error ? err.message : String(err));
    } finally {
      setDrillLoading(false);
    }
  };

  const appendWordChip = (
    exId: string,
    word: string,
    setter: React.Dispatch<React.SetStateAction<Record<string, string>>>
  ) => {
    playClickPop();
    setter((prev) => {
      const cur = (prev[exId] ?? "").trim();
      const next = cur ? `${cur} ${word}` : word;
      return { ...prev, [exId]: next };
    });
  };

  const renderExerciseInput = (
    ex: GrammarExercise,
    answers: Record<string, string>,
    setAnswers: React.Dispatch<React.SetStateAction<Record<string, string>>>,
    locked: boolean
  ) => {
    const current = answers[ex.id] ?? "";
    if (ex.kind === "mcq" || ex.kind === "error_spot") {
      return (
        <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
          {ex.options.map((opt, oIdx) => {
            const picked = current === opt;
            const correct = isGrammarAnswerCorrect(opt, ex);
            let cls =
              "border-slate-200 bg-white text-slate-800 hover:border-indigo-300";
            if (locked) {
              if (correct) cls = "border-emerald-400 bg-emerald-50 text-emerald-900 font-bold";
              else if (picked) cls = "border-rose-400 bg-rose-50 text-rose-800";
              else cls = "border-slate-200 bg-slate-50 text-slate-400";
            } else if (picked) {
              cls = "border-indigo-500 bg-indigo-50 text-indigo-900 font-bold";
            }
            const label = String.fromCharCode(65 + oIdx);
            return (
              <button
                key={`${ex.id}-${opt}`}
                type="button"
                disabled={locked}
                onClick={() => {
                  playClickPop();
                  setAnswers((prev) => ({ ...prev, [ex.id]: opt }));
                }}
                className={`flex items-center gap-2.5 rounded-xl border px-3.5 py-2.5 text-left text-sm transition cursor-pointer disabled:cursor-default ${cls}`}
              >
                <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-slate-100 text-xs font-extrabold text-slate-700">
                  {label}
                </span>
                <span className="flex-1">{opt}</span>
              </button>
            );
          })}
        </div>
      );
    }

    return (
      <div className="mt-3 space-y-2.5">
        {ex.wordBank && ex.wordBank.length > 0 && !locked && (
          <div className="flex flex-wrap items-center gap-1.5 rounded-xl border border-indigo-100 bg-indigo-50/50 p-2.5">
            <span className="mr-1 text-[11px] font-bold text-indigo-700">
              Chạm ghép từ:
            </span>
            {ex.wordBank.map((w, idx) => (
              <button
                key={`${ex.id}-wb-${idx}`}
                type="button"
                onClick={() => appendWordChip(ex.id, w, setAnswers)}
                className="rounded-lg border border-indigo-200 bg-white px-2.5 py-1 text-xs font-bold text-slate-800 shadow-xs hover:bg-indigo-100 cursor-pointer"
              >
                {w}
              </button>
            ))}
            {current && (
              <button
                type="button"
                onClick={() => setAnswers((prev) => ({ ...prev, [ex.id]: "" }))}
                className="ml-auto inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1 text-[11px] font-semibold text-slate-600 hover:bg-slate-100 cursor-pointer"
              >
                <Eraser className="h-3 w-3" /> Xóa
              </button>
            )}
          </div>
        )}
        <input
          type="text"
          disabled={locked}
          value={current}
          onChange={(e) =>
            setAnswers((prev) => ({ ...prev, [ex.id]: e.target.value }))
          }
          placeholder={
            ex.kind === "rewrite"
              ? "Chạm các mảnh từ phía trên hoặc gõ câu hoàn chỉnh..."
              : "Nhập đáp án (chấp nhận cả viết tắt như don't / do not)..."
          }
          className="w-full rounded-xl border border-slate-300 bg-white px-3.5 py-2.5 text-sm font-medium text-slate-900 focus:border-indigo-500 focus:outline-none disabled:bg-slate-50"
        />
      </div>
    );
  };

  const renderFeedbackBox = (ex: GrammarExercise, userAnswer: string) => {
    const ok = isGrammarAnswerCorrect(userAnswer, ex);
    const aiExp = aiExplanations[ex.id];
    const savedNotice = savedNoticeMap[ex.id];

    return (
      <div
        className={`mt-3 rounded-xl border p-3.5 text-xs space-y-2 ${ok
            ? "border-emerald-200 bg-emerald-50/80 text-emerald-950"
            : "border-rose-200 bg-rose-50/80 text-rose-950"
          }`}
      >
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1.5 font-extrabold text-sm">
            {ok ? (
              <>
                <CheckCircle2 className="h-4 w-4 text-emerald-600" />
                Chính xác!
              </>
            ) : (
              <>
                <XCircle className="h-4 w-4 text-rose-600" />
                Chưa đúng — Đáp án chuẩn:{" "}
                <span className="underline">{ex.correctAnswer}</span>
              </>
            )}
          </div>
          <span className="rounded-full bg-white/90 px-2.5 py-0.5 text-[11px] font-bold text-slate-700">
            Điểm ngữ pháp: {ex.grammarPoint}
          </span>
        </div>

        <p className="leading-relaxed text-slate-800">{ex.explanationVi}</p>

        {!ok && (
          <div className="flex flex-wrap items-center gap-2 pt-1">
            <button
              type="button"
              disabled={explainingId === ex.id}
              onClick={() => handleExplainMistake(ex, userAnswer)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-200 bg-white px-2.5 py-1.5 font-bold text-indigo-700 hover:bg-indigo-50 cursor-pointer disabled:opacity-50"
            >
              <HelpCircle className="h-3.5 w-3.5" />
              {explainingId === ex.id ? "AI đang phân tích..." : "Hỏi AI giải thích cặn kẽ"}
            </button>
            <button
              type="button"
              onClick={() => handleSaveToMistakeAndSrs(ex)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-amber-200 bg-white px-2.5 py-1.5 font-bold text-amber-800 hover:bg-amber-50 cursor-pointer"
            >
              <BookmarkPlus className="h-3.5 w-3.5" />
              {savedNotice ?? "+ Lưu Sổ tay lỗi & SRS"}
            </button>
          </div>
        )}

        {aiExp && (
          <div className="rounded-lg border border-indigo-200 bg-white p-3 space-y-1.5 text-slate-800">
            <div className="flex items-center justify-between text-[11px] font-extrabold text-indigo-700">
              <span>Giải thích sư phạm AI ({aiExp.providerUsed})</span>
              <button
                type="button"
                onClick={() =>
                  void speakMixedText(
                    `${aiExp.explanationVi} Mẹo nhớ: ${aiExp.memoryTrickVi}`,
                    { accent: defaultAccent, rate: 0.95, voiceRole }
                  )
                }
                className="inline-flex items-center gap-1 rounded bg-indigo-50 px-2 py-0.5 text-indigo-700 hover:bg-indigo-100 cursor-pointer"
              >
                <Volume2 className="h-3 w-3" /> Nghe
              </button>
            </div>
            <p>{aiExp.explanationVi}</p>
            <p className="text-[11px] text-slate-600">
              <strong>Công thức:</strong> {aiExp.formulaTipVi}
            </p>
            <p className="text-[11px] text-emerald-700">
              <strong>Mẹo nhớ nhanh:</strong> {aiExp.memoryTrickVi}
            </p>
          </div>
        )}
      </div>
    );
  };

  if (loading && topics.length === 0) {
    return (
      <div className="rounded-2xl border border-slate-200 bg-white p-8 text-center text-sm text-slate-500">
        Đang tải kho Ngữ pháp & Ôn thi Lớp 1 → Lớp 9...
      </div>
    );
  }

  return (
    <div className="space-y-5 pb-6">
      {/* Header + Grade 1-9 Selector */}
      <div
        className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <div className="inline-flex items-center gap-1.5 rounded-full bg-indigo-100 px-3 py-0.5 text-xs font-extrabold text-indigo-800">
              <GraduationCap className="h-3.5 w-3.5" />
              CHƯƠNG TRÌNH GDPT 2018 • LỚP 1 → LỚP 9
            </div>
            <h1 className="mt-1.5 text-xl font-extrabold text-slate-900">
              Học & Ôn Thi Ngữ Pháp Tiếng Anh
            </h1>
            <p className="text-xs text-slate-600">
              Công thức nhớ nhanh, ví dụ đọc giọng bản xứ, 4 dạng bài tương tác & Bộ đề Thi chuyển cấp / vào Lớp 10.
            </p>
          </div>

          <div className="flex items-center gap-3 rounded-2xl border border-slate-200 bg-slate-50 px-4 py-2.5 text-xs">
            <div>
              <div className="font-semibold text-slate-500">Tiến độ Lớp {selectedGrade}</div>
              <div className="text-sm font-extrabold text-slate-900">
                {gradeStats.completedTopicsCount}/{gradeStats.gradeTopicsCount} chuyên đề
                {gradeStats.avgBestScore > 0 ? ` • TB ${gradeStats.avgBestScore}%` : ""}
              </div>
            </div>
          </div>
        </div>

        {/* Grade 1-9 Strip */}
        <div className="mt-4 flex flex-wrap items-center gap-1.5">
          {GRADES.map((g) => {
            const active = selectedGrade === g;
            const isPrimary = g <= 5;
            const isProfileGrade = profile.grade === g;
            return (
              <button
                key={g}
                type="button"
                onClick={() => {
                  playClickPop();
                  setSelectedGrade(g);
                  setSelectedTopicId(null);
                }}
                className={`relative rounded-xl border px-3 py-2 text-xs font-extrabold transition cursor-pointer ${active
                    ? `${theme.accentBg} border-transparent text-white shadow-sm`
                    : isPrimary
                      ? "border-amber-200 bg-amber-50/60 text-amber-900 hover:bg-amber-100/70"
                      : "border-sky-200 bg-sky-50/60 text-sky-900 hover:bg-sky-100/70"
                  }`}
              >
                Lớp {g}
                {g === 5 && (
                  <span className="ml-1 text-[10px] opacity-85">(Cấp 1)</span>
                )}
                {g === 9 && (
                  <span className="ml-1 text-[10px] opacity-85">(Thi 10)</span>
                )}
                {isProfileGrade && !active && (
                  <span
                    className="ml-1 inline-block h-1.5 w-1.5 rounded-full bg-emerald-500"
                    title="Lớp hiện tại của em"
                  />
                )}
              </button>
            );
          })}
        </div>

        {/* AI Custom Drill Quick Bar */}
        <div className="mt-4 flex flex-col gap-2 rounded-2xl border border-indigo-100 bg-indigo-50/50 p-3 sm:flex-row sm:items-center">
          <div className="flex items-center gap-2 text-xs font-bold text-indigo-900 shrink-0">
            <Sparkles className="h-4 w-4 text-indigo-600" />
            Luyện thêm 5 câu theo chủ điểm yếu:
          </div>
          <input
            type="text"
            value={customDrillInput}
            onChange={(e) => setCustomDrillInput(e.target.value)}
            placeholder={`VD: Thì quá khứ đơn, Bị động, Mệnh đề quan hệ (Lớp ${selectedGrade})...`}
            className="flex-1 rounded-xl border border-indigo-200 bg-white px-3 py-1.5 text-xs text-slate-900 focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="button"
            disabled={drillLoading}
            onClick={handleGenerateCustomDrill}
            className="inline-flex items-center justify-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-bold text-white hover:bg-indigo-700 cursor-pointer disabled:opacity-50"
          >
            <Sparkles className="h-3.5 w-3.5" />
            {drillLoading ? "Đang tạo đề..." : "Tạo 5 câu luyện tập"}
          </button>
        </div>
        {drillError && (
          <p className="mt-2 text-xs font-semibold text-rose-600">{drillError}</p>
        )}
      </div>

      {/* Main Layout: Topic Cards + Active Workspace */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
        {/* Left: Grade Topics & Exam Cards */}
        <div className="lg:col-span-4 space-y-2.5">
          {gradeTopics.map((topic) => {
            const active = selectedTopic?.id === topic.id;
            const prog = progressMap.get(topic.id);
            return (
              <button
                key={topic.id}
                type="button"
                onClick={() => {
                  playClickPop();
                  setSelectedTopicId(topic.id);
                }}
                className={`w-full rounded-2xl border p-3.5 text-left transition cursor-pointer ${active
                    ? "border-indigo-500 bg-indigo-50/70 shadow-sm"
                    : topic.isExam
                      ? "border-amber-300 bg-gradient-to-r from-amber-50 to-orange-50/60 hover:border-amber-400"
                      : "border-slate-200 bg-white hover:border-slate-300"
                  }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="space-y-0.5">
                    <div className="flex items-center gap-1.5">
                      {topic.isExam ? (
                        <span className="inline-flex items-center gap-1 rounded-full bg-amber-500 px-2 py-0.5 text-[10px] font-extrabold text-white">
                          <Trophy className="h-3 w-3" /> ĐỀ ÔN THI
                        </span>
                      ) : (
                        <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-bold text-slate-600">
                          Lớp {topic.grade}
                        </span>
                      )}
                      <span className="text-[10px] font-semibold text-slate-500">
                        {topic.exercises.length} câu • {topic.durationMinutes}p
                      </span>
                    </div>
                    <div className="text-sm font-extrabold text-slate-900">
                      {topic.titleVi}
                    </div>
                    <div className="text-[11px] font-medium text-slate-500">
                      {topic.title}
                    </div>
                  </div>
                  {prog && (
                    <span
                      className={`shrink-0 rounded-full px-2 py-0.5 text-[11px] font-extrabold ${prog.bestScore >= 80
                          ? "bg-emerald-100 text-emerald-800"
                          : "bg-amber-100 text-amber-800"
                        }`}
                    >
                      {prog.bestScore}%
                    </span>
                  )}
                </div>
              </button>
            );
          })}
        </div>

        {/* Right: Active Topic Workspace */}
        {selectedTopic && (
          <div className="lg:col-span-8 space-y-4">
            {/* Topic Header & 3 Mode Tabs */}
            <div
              className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}
            >
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div>
                  <h2 className="text-lg font-extrabold text-slate-900">
                    {selectedTopic.titleVi}
                  </h2>
                  <p className="text-xs font-medium text-slate-500">
                    {selectedTopic.title} • Thời lượng gợi ý {selectedTopic.durationMinutes} phút
                  </p>
                </div>
                <div className="flex flex-wrap gap-1.5">
                  <button
                    type="button"
                    onClick={() => setActiveTab("theory")}
                    className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-bold transition cursor-pointer ${activeTab === "theory"
                        ? "bg-indigo-600 text-white"
                        : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                      }`}
                  >
                    <BookOpen className="h-3.5 w-3.5" /> Lý thuyết & Công thức
                  </button>
                  <button
                    type="button"
                    onClick={() => setActiveTab("practice")}
                    className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-bold transition cursor-pointer ${activeTab === "practice"
                        ? "bg-indigo-600 text-white"
                        : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                      }`}
                  >
                    <Lightbulb className="h-3.5 w-3.5" /> Luyện tập ({practiceExercises.length})
                  </button>
                  <button
                    type="button"
                    onClick={() => setActiveTab("exam")}
                    className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-2 text-xs font-bold transition cursor-pointer ${activeTab === "exam"
                        ? "bg-amber-600 text-white"
                        : "bg-amber-50 text-amber-800 hover:bg-amber-100"
                      }`}
                  >
                    <Clock className="h-3.5 w-3.5" /> Thi thử đếm ngược
                  </button>
                </div>
              </div>
            </div>

            {/* TAB 1: THEORY */}
            {activeTab === "theory" && (
              <div
                className={`border border-slate-200 bg-white p-5 shadow-sm space-y-5 ${theme.cardRadius}`}
              >
                <div className="rounded-2xl border border-indigo-200 bg-gradient-to-r from-indigo-50 to-sky-50 p-4">
                  <div className="text-xs font-extrabold uppercase tracking-wide text-indigo-700">
                    Công thức cốt lõi nhớ nhanh
                  </div>
                  <div className="mt-1.5 text-sm font-extrabold text-slate-900 leading-relaxed">
                    {selectedTopic.formulaSummary}
                  </div>
                </div>

                <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                  <div className="rounded-2xl border border-slate-200 bg-slate-50/70 p-4 space-y-2">
                    <h3 className="text-xs font-extrabold uppercase text-slate-700">
                      Cách dùng & Quy tắc vàng
                    </h3>
                    <ul className="space-y-1.5 text-xs text-slate-700 list-disc pl-4">
                      {selectedTopic.usageRulesVi.map((r, i) => (
                        <li key={i} className="leading-relaxed">
                          {r}
                        </li>
                      ))}
                    </ul>
                  </div>

                  <div className="space-y-3">
                    <div className="rounded-2xl border border-emerald-200 bg-emerald-50/60 p-4">
                      <h3 className="text-xs font-extrabold uppercase text-emerald-800">
                        Dấu hiệu nhận biết
                      </h3>
                      <div className="mt-2 flex flex-wrap gap-1.5">
                        {selectedTopic.signalWords.map((w) => (
                          <span
                            key={w}
                            className="rounded-full border border-emerald-200 bg-white px-2.5 py-0.5 text-xs font-bold text-emerald-800"
                          >
                            {w}
                          </span>
                        ))}
                      </div>
                    </div>

                    <div className="rounded-2xl border border-amber-200 bg-amber-50/70 p-4 space-y-1.5">
                      <h3 className="flex items-center gap-1.5 text-xs font-extrabold uppercase text-amber-900">
                        <AlertTriangle className="h-3.5 w-3.5 text-amber-600" />
                        Cảnh báo bẫy hay sai của học sinh Việt Nam
                      </h3>
                      <ul className="space-y-1 text-xs text-amber-950 list-disc pl-4">
                        {selectedTopic.commonMistakesVi.map((m, i) => (
                          <li key={i}>{m}</li>
                        ))}
                      </ul>
                    </div>
                  </div>
                </div>

                {/* Bilingual Examples with Dual-Engine TTS */}
                <div className="space-y-2.5">
                  <h3 className="text-xs font-extrabold uppercase text-slate-700">
                    Ví dụ minh họa (Bấm nghe giọng Bản xứ hoặc Song ngữ)
                  </h3>
                  <div className="space-y-2">
                    {selectedTopic.examples.map((item, idx) => (
                      <div
                        key={idx}
                        className="flex flex-col gap-2 rounded-2xl border border-slate-200 bg-white p-3.5 sm:flex-row sm:items-center sm:justify-between"
                      >
                        <div>
                          <div className="text-sm font-bold text-slate-900">
                            {item.en}
                          </div>
                          <div className="text-xs text-slate-600">{item.vi}</div>
                        </div>
                        <div className="flex flex-wrap gap-1.5 shrink-0">
                          <button
                            type="button"
                            onClick={() =>
                              void speakText(item.en, {
                                lang: "en",
                                accent: defaultAccent,
                                rate: speechRate,
                                voiceRole,
                              })
                            }
                            className="inline-flex items-center gap-1 rounded-lg bg-indigo-50 px-2.5 py-1.5 text-xs font-bold text-indigo-700 hover:bg-indigo-100 cursor-pointer"
                          >
                            <Volume2 className="h-3.5 w-3.5" /> Nghe EN
                          </button>
                          <button
                            type="button"
                            onClick={() =>
                              void speakText(item.en, {
                                lang: "en",
                                accent: defaultAccent,
                                rate: 0.75,
                                voiceRole,
                              })
                            }
                            className="inline-flex items-center gap-1 rounded-lg bg-slate-100 px-2.5 py-1.5 text-xs font-bold text-slate-700 hover:bg-slate-200 cursor-pointer"
                          >
                            0.75x
                          </button>
                          <button
                            type="button"
                            onClick={() =>
                              void speakMixedText(
                                `${item.vi}. Ví dụ: ${item.en}`,
                                { accent: defaultAccent, rate: speechRate, voiceRole }
                              )
                            }
                            className="inline-flex items-center gap-1 rounded-lg bg-emerald-50 px-2.5 py-1.5 text-xs font-bold text-emerald-700 hover:bg-emerald-100 cursor-pointer"
                          >
                            Song ngữ
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="flex justify-end">
                  <button
                    type="button"
                    onClick={() => {
                      playClickPop();
                      setActiveTab("practice");
                    }}
                    className={`rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-5 py-2.5 text-sm font-extrabold text-white cursor-pointer`}
                  >
                    Bắt đầu Luyện tập ngay →
                  </button>
                </div>
              </div>
            )}

            {/* TAB 2: INTERACTIVE PRACTICE (4 TYPES) */}
            {activeTab === "practice" && (
              <div
                className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span className="rounded-full bg-indigo-100 px-3 py-1 text-xs font-extrabold text-indigo-800">
                      Câu {Math.min(practiceIdx + 1, practiceExercises.length)}/
                      {practiceExercises.length}
                    </span>
                    {isCustomDrill && (
                      <span className="rounded-full bg-purple-100 px-2.5 py-0.5 text-[11px] font-bold text-purple-800">
                        Đề luyện riêng AI
                      </span>
                    )}
                  </div>

                  <button
                    type="button"
                    onClick={() => {
                      setPracticeExercises(selectedTopic.exercises);
                      setIsCustomDrill(false);
                      setPracticeIdx(0);
                      setPracticeAnswers({});
                      setPracticeChecked({});
                      setPracticeFinishedSummary(null);
                    }}
                    className="inline-flex items-center gap-1 text-xs font-bold text-slate-600 hover:text-slate-900 cursor-pointer"
                  >
                    <RotateCcw className="h-3.5 w-3.5" /> Làm lại từ đầu
                  </button>
                </div>

                {/* Question Stepper Pills */}
                <div className="flex flex-wrap gap-1.5">
                  {practiceExercises.map((q, idx) => {
                    const checked = practiceChecked[q.id];
                    const ok = checked && isGrammarAnswerCorrect(practiceAnswers[q.id] ?? "", q);
                    return (
                      <button
                        key={q.id}
                        type="button"
                        onClick={() => setPracticeIdx(idx)}
                        className={`h-8 w-8 rounded-lg text-xs font-extrabold transition cursor-pointer ${idx === practiceIdx
                            ? "bg-indigo-600 text-white"
                            : checked
                              ? ok
                                ? "bg-emerald-100 text-emerald-800"
                                : "bg-rose-100 text-rose-800"
                              : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                          }`}
                      >
                        {idx + 1}
                      </button>
                    );
                  })}
                </div>

                {practiceExercises[practiceIdx] && (() => {
                  const ex = practiceExercises[practiceIdx];
                  const isChecked = !!practiceChecked[ex.id];
                  const kindLabel =
                    ex.kind === "mcq"
                      ? "Trắc nghiệm"
                      : ex.kind === "fill_blank"
                        ? "Điền từ / Chia thì"
                        : ex.kind === "error_spot"
                          ? "Tìm lỗi sai"
                          : "Viết lại / Sắp xếp câu";

                  return (
                    <div className="rounded-2xl border border-slate-200 bg-slate-50/60 p-4 space-y-3">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <span className="rounded-full bg-white px-2.5 py-0.5 text-[11px] font-bold text-indigo-700 border border-indigo-100">
                          Dạng bài: {kindLabel}
                        </span>
                        <button
                          type="button"
                          onClick={() =>
                            void speakText(ex.prompt.replace(/___/g, "blank"), {
                              lang: "en",
                              accent: defaultAccent,
                              rate: speechRate,
                              voiceRole,
                            })
                          }
                          className="inline-flex items-center gap-1 rounded-lg bg-white px-2.5 py-1 text-xs font-bold text-slate-700 border border-slate-200 hover:bg-slate-100 cursor-pointer"
                        >
                          <Volume2 className="h-3.5 w-3.5" /> Đọc đề
                        </button>
                      </div>

                      <div className="text-base font-bold text-slate-900 leading-relaxed">
                        {ex.prompt}
                      </div>

                      {renderExerciseInput(ex, practiceAnswers, setPracticeAnswers, isChecked)}

                      {isChecked && renderFeedbackBox(ex, practiceAnswers[ex.id] ?? "")}

                      <div className="flex flex-wrap items-center justify-between gap-2 pt-2">
                        <div className="flex gap-2">
                          <button
                            type="button"
                            disabled={practiceIdx === 0}
                            onClick={() => setPracticeIdx((i) => Math.max(0, i - 1))}
                            className="rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs font-bold text-slate-700 disabled:opacity-40 cursor-pointer"
                          >
                            ← Câu trước
                          </button>
                          <button
                            type="button"
                            disabled={practiceIdx >= practiceExercises.length - 1}
                            onClick={() =>
                              setPracticeIdx((i) =>
                                Math.min(practiceExercises.length - 1, i + 1)
                              )
                            }
                            className="rounded-xl border border-slate-200 bg-white px-3 py-2 text-xs font-bold text-slate-700 disabled:opacity-40 cursor-pointer"
                          >
                            Câu tiếp →
                          </button>
                        </div>

                        <div className="flex gap-2">
                          {!isChecked && (
                            <button
                              type="button"
                              disabled={!(practiceAnswers[ex.id] ?? "").trim()}
                              onClick={() => handleCheckPracticeQuestion(ex)}
                              className="rounded-xl bg-indigo-600 px-4 py-2 text-xs font-extrabold text-white hover:bg-indigo-700 disabled:opacity-40 cursor-pointer"
                            >
                              Kiểm tra câu này
                            </button>
                          )}
                          <button
                            type="button"
                            disabled={submitting}
                            onClick={handleFinishPractice}
                            className="rounded-xl bg-emerald-600 px-4 py-2 text-xs font-extrabold text-white hover:bg-emerald-700 disabled:opacity-50 cursor-pointer"
                          >
                            {submitting ? "Đang chấm..." : "Nộp & Lưu điểm"}
                          </button>
                        </div>
                      </div>
                    </div>
                  );
                })()}

                {practiceFinishedSummary && (
                  <div className="rounded-2xl border border-emerald-300 bg-gradient-to-r from-emerald-50 to-teal-50 p-4 space-y-1.5">
                    <div className="flex items-center gap-2 text-base font-extrabold text-emerald-900">
                      <Award className="h-5 w-5 text-emerald-600" />
                      Hoàn thành Luyện tập: {practiceFinishedSummary.correctCount}/
                      {practiceFinishedSummary.total} câu đúng (
                      {practiceFinishedSummary.tenPointScore}/10 điểm •{" "}
                      {practiceFinishedSummary.percentScore}%)
                    </div>
                    <p className="text-xs font-semibold text-emerald-800">
                      {practiceFinishedSummary.gradeLabelVi}
                    </p>
                  </div>
                )}
              </div>
            )}

            {/* TAB 3: TIMED EXAM MODE */}
            {activeTab === "exam" && (
              <div
                className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}
              >
                <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-amber-200 bg-amber-50/70 p-4">
                  <div>
                    <div className="text-sm font-extrabold text-amber-950">
                      Chế độ Thi Thử Đếm Ngược ({selectedTopic.exercises.length} câu •{" "}
                      {selectedTopic.durationMinutes} phút)
                    </div>
                    <p className="text-xs text-amber-800">
                      Làm trọn bộ như kỳ thi thật trên trường, chấm thang 10 & 100 điểm và phân tích câu sai.
                    </p>
                  </div>

                  {examStarted && !examSummary ? (
                    <div className="flex items-center gap-2 rounded-xl bg-white px-3.5 py-2 border border-amber-300 font-mono text-base font-extrabold text-rose-600">
                      <Clock className="h-4 w-4" />
                      {formatCountdownMmSs(examRemainingSec)}
                    </div>
                  ) : (
                    <button
                      type="button"
                      onClick={() => {
                        playClickPop();
                        setExamAnswers({});
                        setExamSummary(null);
                        setExamRemainingSec(selectedTopic.durationMinutes * 60);
                        setExamStarted(true);
                      }}
                      className="inline-flex items-center gap-1.5 rounded-xl bg-amber-600 px-4 py-2.5 text-xs font-extrabold text-white hover:bg-amber-700 cursor-pointer"
                    >
                      <Play className="h-3.5 w-3.5" />
                      {examSummary ? "Thi lại đề này" : "Bắt đầu tính giờ"}
                    </button>
                  )}
                </div>

                {examSummary && (
                  <div className="rounded-2xl border border-indigo-200 bg-gradient-to-r from-indigo-50 via-white to-emerald-50 p-4 space-y-2">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="flex items-center gap-2 text-lg font-extrabold text-slate-900">
                        <Trophy className="h-5 w-5 text-amber-500" />
                        Kết quả: {examSummary.tenPointScore}/10 điểm ({examSummary.percentScore}%)
                      </div>
                      <span className="rounded-full bg-indigo-100 px-3 py-1 text-xs font-extrabold text-indigo-800">
                        Đúng {examSummary.correctCount}/{examSummary.total} câu
                      </span>
                    </div>
                    <p className="text-xs font-semibold text-slate-700">
                      {examSummary.gradeLabelVi}
                    </p>
                    {examSummary.wrongPoints.length > 0 && (
                      <p className="text-xs text-rose-700">
                        <strong>Điểm cần ôn kỹ thêm:</strong>{" "}
                        {examSummary.wrongPoints.join(", ")}
                      </p>
                    )}
                  </div>
                )}

                {(examStarted || examSummary) && (
                  <div className="space-y-3.5">
                    {selectedTopic.exercises.map((ex, idx) => (
                      <div
                        key={ex.id}
                        className="rounded-2xl border border-slate-200 bg-slate-50/60 p-4"
                      >
                        <div className="text-sm font-bold text-slate-900">
                          Câu {idx + 1}. {ex.prompt}
                        </div>
                        {renderExerciseInput(ex, examAnswers, setExamAnswers, !!examSummary)}
                        {examSummary && renderFeedbackBox(ex, examAnswers[ex.id] ?? "")}
                      </div>
                    ))}

                    {examStarted && !examSummary && (
                      <div className="flex justify-end pt-2">
                        <button
                          type="button"
                          disabled={submitting}
                          onClick={() => void finishExam(selectedTopic, examAnswers)}
                          className="rounded-xl bg-emerald-600 px-6 py-3 text-sm font-extrabold text-white hover:bg-emerald-700 disabled:opacity-50 cursor-pointer"
                        >
                          {submitting ? "Đang nộp bài..." : "Nộp bài Thi Thử"}
                        </button>
                      </div>
                    )}
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}


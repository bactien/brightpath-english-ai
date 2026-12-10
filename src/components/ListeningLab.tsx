import { useEffect, useState } from "react";
import {
  CheckCircle2,
  Eye,
  EyeOff,
  Headphones,
  Square,
  Volume2,
} from "lucide-react";
import { api } from "../services/api";
import { prefetchTtsBatch, speakEnglish, speakNativeDialogue, speakText, stopSpeaking } from "../services/audio";
import { collectPrewarmItems, filterLessonsByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { playCelebrationChime, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { LessonProgressItem, LessonRecord, SchoolLevel, StudentProfile } from "../types";
import { GradeTierFilter } from "./GradeTierFilter";

interface ListeningQuestion {
  type: string;
  question: string;
  options: string[];
  correctIndex: number;
  explanationVi: string;
}

interface ListeningContent {
  script: string;
  translationVi: string;
  recommendedSpeed?: number;
  questions: ListeningQuestion[];
  fillBlank?: {
    sentence: string;
    answer: string;
    hintVi: string;
  };
  dictation?: string;
}

interface ListeningLabProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  initialLessonId?: string | null;
  onProfileUpdated: (p: StudentProfile) => void;
}

export function ListeningLab({
  profile,
  defaultAccent,
  initialLessonId,
  onProfileUpdated,
}: ListeningLabProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [filterLevel, setFilterLevel] = useState<SchoolLevel | "all">(
    profile.schoolLevel
  );
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [selected, setSelected] = useState<LessonRecord | null>(null);
  const [accent, setAccent] = useState<"en-US" | "en-GB">(defaultAccent);
  const [speed, setSpeed] = useState<number>(theme.defaultSpeechRate);
  const [showScript, setShowScript] = useState(false);
  const [mcqAnswers, setMcqAnswers] = useState<Record<number, number>>({});
  const [fillInput, setFillInput] = useState("");
  const [dictationInput, setDictationInput] = useState("");
  const [checked, setChecked] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [activeSpeaker, setActiveSpeaker] = useState<string | null>(null);
  const [gradeFilter, setGradeFilter] = useState<GradeFilter>("all");
  const [tierFilter, setTierFilter] = useState<TierFilter>("all");
  const [prewarmStatus, setPrewarmStatus] = useState<string | null>(null);
  const [prewarming, setPrewarming] = useState(false);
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
    setSpeed(LEVEL_THEMES[profile.schoolLevel].defaultSpeechRate);
    refreshProgress();
  }, [profile.id, profile.schoolLevel]);

  useEffect(() => {
    const lv = filterLevel === "all" ? undefined : filterLevel;
    api
      .listLessons(lv, "listening")
      .then((list) => {
        setLessons(list);
        const match = initialLessonId
          ? list.find((l) => l.id === initialLessonId)
          : undefined;
        if (match) {
          selectLesson(match);
        } else if (list.length > 0) {
          selectLesson(list[0]);
        } else {
          setSelected(null);
        }
      })
      .catch(console.error);
    return () => stopSpeaking();
  }, [filterLevel, initialLessonId]);

  const filteredLessons = filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter);

  useEffect(() => {
    if (filteredLessons.length === 0) return;
    if (!selected || !filteredLessons.some((l) => l.id === selected.id)) {
      selectLesson(filteredLessons[0]);
    }
  }, [gradeFilter, tierFilter, lessons]);

  const selectLesson = (lesson: LessonRecord) => {
    stopSpeaking();
    setSelected(lesson);
    setMcqAnswers({});
    setFillInput("");
    setDictationInput("");
    setChecked(false);
    setShowScript(false);
    setStatusMsg(null);
    const content = lesson.content as unknown as ListeningContent;
    if (content.recommendedSpeed) {
      setSpeed(content.recommendedSpeed);
    }
  };

  const content = (selected?.content ?? {}) as unknown as ListeningContent;

  const normalize = (s: string) =>
    s
      .toLowerCase()
      .replace(/[.,!?;:'"()-]/g, "")
      .replace(/\s+/g, " ")
      .trim();

  const calculateScore = () => {
    let points = 0;
    let total = 0;
    const qs = content.questions ?? [];
    qs.forEach((q, i) => {
      total++;
      if (mcqAnswers[i] === q.correctIndex) points++;
    });
    if (content.fillBlank) {
      total++;
      if (normalize(fillInput) === normalize(content.fillBlank.answer)) points++;
    }
    if (content.dictation) {
      total++;
      if (normalize(dictationInput) === normalize(content.dictation)) {
        points += 1;
      } else {
        const expWords = normalize(content.dictation).split(" ");
        const gotWords = normalize(dictationInput).split(" ");
        const matches = expWords.filter((w, i) => gotWords[i] === w).length;
        points += matches / Math.max(1, expWords.length);
      }
    }
    return total > 0 ? Math.round((points / total) * 100) : 100;
  };

  const handleCheckAndSave = async () => {
    if (!selected) return;
    setChecked(true);
    const score = calculateScore();
    if (score >= 70) playCelebrationChime();
    else playTryAgainTone();
    const xp = Math.max(15, Math.round(score / 3));
    try {
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "listening",
        lessonId: selected.id,
        title: selected.titleVi,
        score,
        xpEarned: xp,
        durationSeconds: selected.durationMinutes * 60,
      });
      onProfileUpdated(updated);
      refreshProgress();
      setStatusMsg(`Đã lưu kết quả ${score}/100 (+${xp} XP)!`);
    } catch (e) {
      setStatusMsg(String(e));
    }
  };

  return (
    <div className="space-y-5">
      {/* Header & Filter */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <Headphones className="h-6 w-6 text-sky-500" />
              Phòng luyện Nghe thông minh (Listening Lab)
            </h2>
            <p className="text-sm text-slate-600">
              Nghe chuẩn giọng Anh-Mỹ / Anh-Anh với tốc độ tùy chỉnh, làm trắc nghiệm, điền từ và chép chính tả.
            </p>
          </div>
          <div className="flex items-center gap-2">
            {(["cap1", "cap2", "cap3", "all"] as const).map((lv) => (
              <button
                key={lv}
                onClick={() => setFilterLevel(lv)}
                className={`rounded-lg px-3 py-1.5 text-xs font-bold transition cursor-pointer ${filterLevel === lv
                    ? `${theme.accentBg} text-white`
                    : "bg-slate-100 text-slate-600 hover:bg-slate-200"
                  }`}
              >
                {lv === "all" ? "Tất cả" : lv.toUpperCase()}
              </button>
            ))}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2">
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
          <button
            type="button"
            disabled={prewarming}
            onClick={async () => {
              const targetList = filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter);
              const items = collectPrewarmItems(targetList, accent, 14);
              if (items.length === 0) return;
              setPrewarming(true);
              setPrewarmStatus("Đang nạp sẵn giọng bản xứ...");
              try {
                await prefetchTtsBatch(items);
                setPrewarmStatus(`Đã nạp sẵn ${items.length} câu bản xứ!`);
              } finally {
                setPrewarming(false);
              }
            }}
            className="mt-3 rounded-xl border border-sky-200 bg-sky-50 px-3 py-2 text-xs font-bold text-sky-800 hover:bg-sky-100 cursor-pointer disabled:opacity-50"
          >
            ⚡ {prewarming ? "Đang nạp..." : prewarmStatus ?? "Nạp sẵn Audio Bản xứ"}
          </button>
        </div>

        {/* Lesson Tabs */}
        <div className="mt-4 flex flex-wrap gap-2">
          {filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter).map((l) => {
            const done = progressMap[l.id];
            const tm = getTierMeta(l.difficultyTier);
            return (
              <button
                key={l.id}
                onClick={() => selectLesson(l)}
                className={`rounded-xl border px-3.5 py-2 text-left text-sm transition cursor-pointer ${selected?.id === l.id
                    ? "border-sky-500 bg-sky-50 font-semibold text-sky-900"
                    : "border-slate-200 bg-slate-50 text-slate-700 hover:bg-slate-100"
                  }`}
              >
                <div className="flex items-center gap-1.5">
                  <span>{l.titleVi}</span>
                  {done && (
                    <span className="rounded-full bg-emerald-100 px-1.5 py-0.5 text-[10px] font-bold text-emerald-800">
                      ✓ {done.bestScore}%
                    </span>
                  )}
                </div>
                <div className="mt-0.5 flex flex-wrap items-center gap-1 text-[11px] text-slate-500">
                  {l.grade && <span className="font-bold text-slate-700">Lớp {l.grade}</span>}
                  <span>•</span>
                  <span className={`rounded border px-1.5 py-0 text-[10px] font-bold ${tm.badgeCls}`}>{tm.labelVi}</span>
                  <span>• {l.cefr}</span>
                </div>
              </button>
            );
          })}
        </div>
      </div>

      {selected && (
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-3">
          {/* Audio Player & Script */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm lg:col-span-1 ${theme.cardRadius}`}>
            <span className="rounded-full bg-sky-100 px-2.5 py-0.5 text-xs font-bold text-sky-800">
              {selected.cefr} • {selected.topic}
            </span>
            <h3 className="mt-2 text-lg font-bold text-slate-900">
              {selected.title}
            </h3>
            <p className="text-sm text-slate-500">{selected.titleVi}</p>

            {/* Voice & Speed Controls */}
            <div className="mt-4 space-y-3 rounded-xl bg-slate-50 p-3.5">
              <div>
                <label className="text-xs font-semibold text-slate-600">
                  Giọng đọc (Accent)
                </label>
                <div className="mt-1 grid grid-cols-2 gap-2">
                  {(["en-US", "en-GB"] as const).map((a) => (
                    <button
                      key={a}
                      onClick={() => setAccent(a)}
                      className={`rounded-lg py-1.5 text-xs font-bold cursor-pointer ${accent === a
                          ? "bg-sky-600 text-white"
                          : "bg-white border border-slate-200 text-slate-700"
                        }`}
                    >
                      {a === "en-US" ? "🇺🇸 Anh - Mỹ" : "🇬🇧 Anh - Anh"}
                    </button>
                  ))}
                </div>
              </div>

              <div>
                <label className="text-xs font-semibold text-slate-600">
                  Tốc độ nghe ({speed.toFixed(2)}x)
                </label>
                <div className="mt-1 grid grid-cols-3 gap-1.5">
                  {[0.75, 1.0, 1.25].map((sp) => (
                    <button
                      key={sp}
                      onClick={() => setSpeed(sp)}
                      className={`rounded-lg py-1.5 text-xs font-bold cursor-pointer ${Math.abs(speed - sp) < 0.05
                          ? "bg-sky-600 text-white"
                          : "bg-white border border-slate-200 text-slate-700"
                        }`}
                    >
                      {sp === 0.75 ? "0.75x Chậm" : sp === 1.0 ? "1.0x Chuẩn" : "1.25x Nhanh"}
                    </button>
                  ))}
                </div>
              </div>

              <div className="flex gap-2 pt-1">
                <button
                  onClick={() =>
                    void speakNativeDialogue(content.script || "", {
                      accent,
                      rate: speed,
                      voicePreset: selected.voicePreset ?? undefined,
                      onSpeakerChange: (sp) => setActiveSpeaker(sp),
                    })
                  }
                  className="flex flex-1 items-center justify-center gap-2 rounded-xl bg-sky-600 py-2.5 text-sm font-bold text-white hover:bg-sky-700 cursor-pointer"
                >
                  <Volume2 className="h-4 w-4" />
                  Nghe bài đọc
                </button>
                <button
                  onClick={() => {
                    setActiveSpeaker(null);
                    stopSpeaking();
                  }}
                  className="rounded-xl border border-slate-300 bg-white px-3 py-2.5 text-slate-700 hover:bg-slate-100 cursor-pointer"
                  title="Dừng phát"
                >
                  <Square className="h-4 w-4" />
                </button>
              </div>
              {activeSpeaker && (
                <div className="rounded-lg bg-sky-50 px-3 py-1.5 text-xs font-bold text-sky-800">
                  🔊 Giọng bản xứ đang nói: {activeSpeaker}
                </div>
              )}
            </div>

            <button
              onClick={() => setShowScript((v) => !v)}
              className="mt-4 flex w-full items-center justify-center gap-2 rounded-xl border border-slate-200 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
            >
              {showScript ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
              {showScript ? "Ẩn lời thoại (Transcript)" : "Xem lời thoại & dịch nghĩa"}
            </button>

            {showScript && (
              <div className="mt-3 space-y-2 rounded-xl bg-amber-50 p-3.5 text-sm">
                <p className="font-medium text-slate-900">{content.script}</p>
                <div className="flex items-start justify-between gap-2 border-t border-amber-200 pt-2 text-xs text-slate-600">
                  <p>{content.translationVi}</p>
                  <button
                    type="button"
                    onClick={() =>
                      void speakText(content.translationVi, {
                        lang: "vi",
                        rate: speed,
                        voiceRole: profile.schoolLevel === "cap1" ? "kid_friendly" : "teacher",
                        kidEmotionCue: profile.schoolLevel === "cap1",
                      })
                    }
                    className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-white px-2 py-1 text-[11px] font-bold text-amber-900 border border-amber-200 hover:bg-amber-100 cursor-pointer"
                    title="Nghe bản dịch tiếng Việt"
                  >
                    <Volume2 className="h-3.5 w-3.5" /> Nghe dịch
                  </button>
                </div>
              </div>
            )}
          </div>

          {/* Interactive Exercises */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm lg:col-span-2 space-y-5 ${theme.cardRadius}`}>
            {/* 1. MCQ */}
            <div className="space-y-3">
              <h4 className="text-sm font-bold uppercase tracking-wide text-slate-500">
                Phần 1 • Nghe hiểu trắc nghiệm
              </h4>
              {(content.questions ?? []).map((q, qIdx) => (
                <div key={qIdx} className="rounded-xl border border-slate-200 p-4">
                  <p className="font-semibold text-slate-900">
                    {qIdx + 1}. {q.question}
                  </p>
                  <div className="mt-2.5 grid grid-cols-1 gap-2 sm:grid-cols-2">
                    {q.options.map((opt, oIdx) => {
                      const picked = mcqAnswers[qIdx] === oIdx;
                      let cls = "border-slate-200 bg-slate-50 hover:bg-slate-100";
                      if (checked) {
                        if (oIdx === q.correctIndex) {
                          cls = "border-emerald-500 bg-emerald-50 font-semibold text-emerald-900";
                        } else if (picked) {
                          cls = "border-rose-400 bg-rose-50 text-rose-900";
                        }
                      } else if (picked) {
                        cls = "border-sky-600 bg-sky-50 font-semibold text-sky-900";
                      }
                      return (
                        <button
                          key={oIdx}
                          disabled={checked}
                          onClick={() =>
                            setMcqAnswers((prev) => ({ ...prev, [qIdx]: oIdx }))
                          }
                          className={`rounded-xl border px-3 py-2 text-left text-sm cursor-pointer ${cls}`}
                        >
                          {opt}
                        </button>
                      );
                    })}
                  </div>
                  {checked && (
                    <div className="mt-2 flex items-center justify-between gap-2 text-xs text-amber-800">
                      <p>💡 {q.explanationVi}</p>
                      <button
                        type="button"
                        onClick={() =>
                          void speakText(q.explanationVi, {
                            lang: "vi",
                            rate: speed,
                            kidEmotionCue: profile.schoolLevel === "cap1",
                          })
                        }
                        className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-amber-50 px-2 py-1 text-[11px] font-bold text-amber-900 border border-amber-200 hover:bg-amber-100 cursor-pointer"
                      >
                        <Volume2 className="h-3.5 w-3.5" /> Nghe
                      </button>
                    </div>
                  )}
                </div>
              ))}
            </div>

            {/* 2. Fill in the blank */}
            {content.fillBlank && (
              <div className="rounded-xl border border-slate-200 p-4">
                <h4 className="text-sm font-bold uppercase tracking-wide text-slate-500">
                  Phần 2 • Nghe & Điền từ còn thiếu
                </h4>
                <p className="mt-2 text-sm font-medium text-slate-900">
                  {content.fillBlank.sentence}
                </p>
                <p className="text-xs text-slate-500">
                  Gợi ý: {content.fillBlank.hintVi}
                </p>
                <input
                  value={fillInput}
                  onChange={(e) => setFillInput(e.target.value)}
                  disabled={checked}
                  placeholder="Gõ từ còn thiếu..."
                  className="mt-2.5 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm focus:border-sky-500 focus:outline-none"
                />
                {checked && (
                  <p className="mt-2 text-xs font-semibold text-emerald-700">
                    Đáp án đúng: {content.fillBlank.answer}
                  </p>
                )}
              </div>
            )}

            {/* 3. Dictation */}
            {content.dictation && (
              <div className="rounded-xl border border-slate-200 p-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <h4 className="text-sm font-bold uppercase tracking-wide text-slate-500">
                    Phần 3 • Nghe chép chính tả (Dictation)
                  </h4>
                  <button
                    onClick={() =>
                      speakEnglish(content.dictation || "", accent, Math.min(speed, 0.9))
                    }
                    className="inline-flex items-center gap-1.5 rounded-lg bg-sky-50 px-3 py-1.5 text-xs font-bold text-sky-700 hover:bg-sky-100 cursor-pointer"
                  >
                    <Volume2 className="h-3.5 w-3.5" />
                    Nghe câu chép chính tả
                  </button>
                </div>
                <textarea
                  rows={2}
                  value={dictationInput}
                  onChange={(e) => setDictationInput(e.target.value)}
                  disabled={checked}
                  placeholder="Nghe kỹ và gõ lại chính xác câu tiếng Anh vừa nghe..."
                  className="mt-2.5 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm focus:border-sky-500 focus:outline-none"
                />
                {checked && (
                  <p className="mt-2 text-xs font-semibold text-emerald-700">
                    Câu chuẩn: "{content.dictation}"
                  </p>
                )}
              </div>
            )}

            <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
              {statusMsg ? (
                <div className="inline-flex items-center gap-2 rounded-xl bg-emerald-50 px-4 py-2 text-sm font-bold text-emerald-800">
                  <CheckCircle2 className="h-4 w-4" />
                  {statusMsg}
                </div>
              ) : (
                <div />
              )}

              {!checked ? (
                <button
                  onClick={handleCheckAndSave}
                  className={`rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-5 py-2.5 text-sm font-bold text-white shadow-sm cursor-pointer`}
                >
                  Kiểm tra đáp án & Lưu điểm
                </button>
              ) : (
                <button
                  onClick={() => selectLesson(selected)}
                  className="rounded-xl border border-slate-300 px-4 py-2 text-sm font-semibold text-slate-700 hover:bg-slate-50 cursor-pointer"
                >
                  Luyện lại bài này
                </button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}


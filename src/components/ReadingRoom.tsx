import { useEffect, useState } from "react";
import {
  BookOpen,
  BookmarkPlus,
  CheckCircle2,
  Eye,
  EyeOff,
  Plus,
  Sparkles,
  Volume2,
} from "lucide-react";
import { api } from "../services/api";
import { speakEnglish, speakNativeDialogue, speakText } from "../services/audio";
import { filterLessonsByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { playCelebrationChime, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  LessonProgressItem,
  LessonRecord,
  ReadingWordLookup,
  SchoolLevel,
  StudentProfile,
} from "../types";
import { GradeTierFilter } from "./GradeTierFilter";

interface ReadingQuestion {
  question: string;
  options: string[];
  correctIndex: number;
  explanationVi: string;
}

interface ReadingContent {
  passage: string;
  translationVi: string;
  glossary?: Record<string, Omit<ReadingWordLookup, "word">>;
  questions: ReadingQuestion[];
}

interface ReadingRoomProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  initialLessonId?: string | null;
  onProfileUpdated: (p: StudentProfile) => void;
}

export function ReadingRoom({
  profile,
  defaultAccent,
  initialLessonId,
  onProfileUpdated,
}: ReadingRoomProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [filterLevel, setFilterLevel] = useState<SchoolLevel>(profile.schoolLevel);
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [selected, setSelected] = useState<LessonRecord | null>(null);
  const [showTranslation, setShowTranslation] = useState(false);

  const [clickedWord, setClickedWord] = useState<ReadingWordLookup | null>(null);
  const [lookingUp, setLookingUp] = useState(false);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  const [answers, setAnswers] = useState<Record<number, number>>({});
  const [checked, setChecked] = useState(false);
  const [aiExplanations, setAiExplanations] = useState<Record<number, string>>({});

  const [newTopic, setNewTopic] = useState("");
  const [generating, setGenerating] = useState(false);
  const [genError, setGenError] = useState<string | null>(null);
  const [focusMode, setFocusMode] = useState(false);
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

  const loadLessons = (lv: SchoolLevel) => {
    api
      .listLessons(lv, "reading")
      .then((list) => {
        setLessons(list);
        const match = initialLessonId
          ? list.find((l) => l.id === initialLessonId)
          : undefined;
        if (match) {
          chooseLesson(match);
        } else if (list.length > 0) {
          chooseLesson(list[0]);
        } else {
          setSelected(null);
        }
      })
      .catch(console.error);
  };

  useEffect(() => {
    loadLessons(filterLevel);
  }, [filterLevel, initialLessonId]);

  const filteredLessons = filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter);

  useEffect(() => {
    if (filteredLessons.length === 0) return;
    if (!selected || !filteredLessons.some((l) => l.id === selected.id)) {
      chooseLesson(filteredLessons[0]);
    }
  }, [gradeFilter, tierFilter, lessons]);

  const chooseLesson = (lesson: LessonRecord) => {
    setSelected(lesson);
    setClickedWord(null);
    setSavedNotice(null);
    setAnswers({});
    setChecked(false);
    setAiExplanations({});
    setShowTranslation(false);
  };

  const content = (selected?.content ?? {}) as unknown as ReadingContent;

  const handleWordClick = async (rawToken: string) => {
    const clean = rawToken.replace(/[^a-zA-Z'-]/g, "").trim();
    if (!clean) return;
    speakEnglish(clean, defaultAccent, theme.defaultSpeechRate);
    setLookingUp(true);
    setSavedNotice(null);

    const glossaryEntry = content.glossary?.[clean.toLowerCase()];
    const hint: ReadingWordLookup | undefined = glossaryEntry
      ? { word: clean, ...glossaryEntry }
      : undefined;

    try {
      const res = await api.lookupReadingWord({
        word: clean,
        contextSentence: content.passage || "",
        schoolLevel: profile.schoolLevel,
        glossaryHint: hint,
      });
      setClickedWord(res);
    } catch (e) {
      console.error(e);
    } finally {
      setLookingUp(false);
    }
  };

  const handleSaveToSrs = async () => {
    if (!clickedWord) return;
    try {
      await api.addVocabCard({
        profileId: profile.id,
        word: clickedWord.word,
        phonetic: clickedWord.phonetic,
        meaningVi: clickedWord.meaningVi,
        partOfSpeech: clickedWord.partOfSpeech,
        exampleEn: clickedWord.exampleEn,
        exampleVi: clickedWord.exampleVi,
        schoolLevel: profile.schoolLevel,
      });
      setSavedNotice(`Đã lưu "${clickedWord.word}" vào sổ tay SRS!`);
    } catch (e) {
      setSavedNotice(String(e));
    }
  };

  const handleCheckQuiz = async () => {
    if (!selected) return;
    setChecked(true);
    const qs = content.questions ?? [];
    const correctCount = qs.filter((q, idx) => answers[idx] === q.correctIndex).length;
    const score = qs.length > 0 ? Math.round((correctCount / qs.length) * 100) : 100;
    if (score >= 70) playCelebrationChime();
    else playTryAgainTone();
    try {
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "reading",
        lessonId: selected.id,
        title: selected.titleVi,
        score,
        xpEarned: Math.max(15, correctCount * 15),
        durationSeconds: selected.durationMinutes * 60,
      });
      onProfileUpdated(updated);
      refreshProgress();
    } catch (e) {
      console.error(e);
    }
  };

  const handleExplainWithAi = async (qIdx: number, q: ReadingQuestion) => {
    const chosenIdx = answers[qIdx];
    const chosenText = chosenIdx !== undefined ? q.options[chosenIdx] : "Chưa chọn";
    const correctText = q.options[q.correctIndex] ?? "";
    try {
      const exp = await api.explainReadingAnswer({
        schoolLevel: profile.schoolLevel,
        passage: content.passage || "",
        question: q.question,
        chosenOption: chosenText,
        correctOption: correctText,
        fallbackExplanation: q.explanationVi,
      });
      setAiExplanations((prev) => ({ ...prev, [qIdx]: exp }));
    } catch (e) {
      setAiExplanations((prev) => ({ ...prev, [qIdx]: String(e) }));
    }
  };

  const handleGenerateCustom = async () => {
    if (!newTopic.trim()) return;
    setGenerating(true);
    setGenError(null);
    try {
      const created = await api.generateCustomReadingLesson(
        filterLevel,
        newTopic.trim()
      );
      setLessons((prev) => [created, ...prev]);
      chooseLesson(created);
      setNewTopic("");
    } catch (e) {
      setGenError(String(e));
    } finally {
      setGenerating(false);
    }
  };

  return (
    <div className="space-y-5">
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <BookOpen className="h-6 w-6 text-emerald-600" />
              Phòng Đọc hiểu Tương tác (Interactive Reading Room)
            </h2>
            <p className="text-sm text-slate-600">
              Nhấp vào <strong>bất kỳ từ tiếng Anh nào</strong> trong đoạn văn để nghe phát âm, tra nghĩa và lưu ngay vào sổ tay SRS.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={() => setFocusMode((v) => !v)}
              className={`rounded-lg border px-3 py-1.5 text-xs font-bold cursor-pointer ${
                focusMode
                  ? "border-emerald-500 bg-emerald-50 text-emerald-800"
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
                    : "bg-slate-100 text-slate-600 hover:bg-slate-200"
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
                onClick={() => chooseLesson(l)}
                className={`inline-flex items-center gap-1.5 rounded-xl border px-3.5 py-2 text-sm cursor-pointer ${
                  selected?.id === l.id
                    ? "border-emerald-500 bg-emerald-50 font-semibold text-emerald-900"
                    : "border-slate-200 bg-slate-50 text-slate-700"
                }`}
              >
                <span>
                  {l.isCustom && "✨ "}
                  {l.titleVi}
                </span>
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

        {/* AI Custom Lesson Generator */}
        <div className="mt-4 flex flex-col gap-2 rounded-xl bg-slate-50 p-3 sm:flex-row sm:items-center">
          <input
            value={newTopic}
            onChange={(e) => setNewTopic(e.target.value)}
            placeholder="Nhập chủ đề muốn AI viết bài đọc mới (VD: Space Exploration, Tet Holiday)..."
            className="flex-1 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-sm focus:border-emerald-500 focus:outline-none"
          />
          <button
            onClick={handleGenerateCustom}
            disabled={generating || !newTopic.trim()}
            className="inline-flex items-center justify-center gap-1.5 rounded-xl bg-emerald-600 px-4 py-2 text-sm font-bold text-white hover:bg-emerald-700 disabled:opacity-50 cursor-pointer"
          >
            <Plus className="h-4 w-4" />
            {generating ? "AI đang biên soạn..." : "AI tạo bài đọc mới"}
          </button>
        </div>
        {genError && (
          <p className="mt-2 text-xs font-medium text-amber-700">{genError}</p>
        )}
          </>
        )}
      </div>

      {selected && (
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-3">
          {/* Passage + Clickable Words */}
          <div className={`border border-slate-200 bg-white p-6 shadow-sm lg:col-span-2 space-y-4 ${theme.cardRadius}`}>
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div>
                <span className="rounded-full bg-emerald-100 px-2.5 py-0.5 text-xs font-bold text-emerald-800">
                  {selected.cefr} • {selected.topic}
                </span>
                <h3 className="mt-1.5 text-xl font-bold text-slate-900">
                  {selected.title}
                </h3>
              </div>
              <div className="flex gap-2">
                <button
                  onClick={() =>
                    void speakNativeDialogue(content.passage || "", {
                      accent: defaultAccent,
                      rate: theme.defaultSpeechRate,
                      voicePreset: selected.voicePreset ?? undefined,
                    })
                  }
                  className="inline-flex items-center gap-1.5 rounded-xl bg-emerald-50 px-3 py-2 text-xs font-bold text-emerald-800 hover:bg-emerald-100 cursor-pointer"
                >
                  <Volume2 className="h-4 w-4" />
                  Đọc cả bài
                </button>
                <button
                  onClick={() => setShowTranslation((v) => !v)}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 px-3 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
                >
                  {showTranslation ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                  Dịch tiếng Việt
                </button>
              </div>
            </div>

            <div className="rounded-2xl bg-slate-50/80 p-5 leading-8 text-slate-900 text-base md:text-lg">
              {(content.passage || "").split(/(\s+)/).map((part, idx) => {
                if (/^\s+$/.test(part)) return <span key={idx}>{part}</span>;
                const clean = part.replace(/[^a-zA-Z'-]/g, "").toLowerCase();
                const inGlossary = Boolean(content.glossary?.[clean]);
                return (
                  <button
                    key={idx}
                    type="button"
                    onClick={() => handleWordClick(part)}
                    className={`inline rounded px-0.5 transition hover:bg-emerald-200/70 hover:text-emerald-950 cursor-pointer ${
                      inGlossary ? "underline decoration-emerald-400 decoration-dotted underline-offset-4 font-medium" : ""
                    }`}
                  >
                    {part}
                  </button>
                );
              })}
            </div>

            {showTranslation && (
              <div className="rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-slate-800">
                <div className="mb-1 flex items-center justify-between gap-2">
                  <strong className="text-amber-900">Bản dịch tham khảo:</strong>
                  <button
                    type="button"
                    onClick={() =>
                      void speakText(content.translationVi, {
                        lang: "vi",
                        rate: theme.defaultSpeechRate,
                        kidEmotionCue: profile.schoolLevel === "cap1",
                      })
                    }
                    className="inline-flex items-center gap-1 rounded-lg bg-white px-2.5 py-1 text-xs font-bold text-amber-900 border border-amber-200 hover:bg-amber-100 cursor-pointer"
                  >
                    <Volume2 className="h-3.5 w-3.5" /> Nghe dịch tiếng Việt
                  </button>
                </div>
                {content.translationVi}
              </div>
            )}

            {/* Comprehension Quiz */}
            <div className="space-y-3 pt-2">
              <h4 className="text-sm font-bold uppercase tracking-wide text-slate-500">
                Câu hỏi đọc hiểu
              </h4>
              {(content.questions ?? []).map((q, qIdx) => (
                <div key={qIdx} className="rounded-xl border border-slate-200 p-4 space-y-2.5">
                  <p className="font-semibold text-slate-900">
                    {qIdx + 1}. {q.question}
                  </p>
                  <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    {q.options.map((opt, oIdx) => {
                      const picked = answers[qIdx] === oIdx;
                      let cls = "border-slate-200 bg-slate-50 hover:bg-slate-100";
                      if (checked) {
                        if (oIdx === q.correctIndex) {
                          cls = "border-emerald-500 bg-emerald-50 font-semibold text-emerald-900";
                        } else if (picked) {
                          cls = "border-rose-400 bg-rose-50 text-rose-900";
                        }
                      } else if (picked) {
                        cls = "border-emerald-600 bg-emerald-50 font-semibold text-emerald-900";
                      }
                      return (
                        <button
                          key={oIdx}
                          disabled={checked}
                          onClick={() =>
                            setAnswers((prev) => ({ ...prev, [qIdx]: oIdx }))
                          }
                          className={`rounded-xl border px-3 py-2 text-left text-sm cursor-pointer ${cls}`}
                        >
                          {opt}
                        </button>
                      );
                    })}
                  </div>
                  {checked && (
                    <div className="flex flex-col gap-2 rounded-xl bg-amber-50 p-3 text-xs text-amber-950">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div>
                          <strong>Giải thích:</strong> {aiExplanations[qIdx] || q.explanationVi}
                        </div>
                        <button
                          type="button"
                          onClick={() =>
                            void speakText(aiExplanations[qIdx] || q.explanationVi, {
                              lang: "vi",
                              rate: theme.defaultSpeechRate,
                              kidEmotionCue: profile.schoolLevel === "cap1",
                            })
                          }
                          className="inline-flex items-center gap-1 rounded-lg bg-white px-2.5 py-1 font-bold text-amber-900 border border-amber-200 hover:bg-amber-100 cursor-pointer"
                        >
                          <Volume2 className="h-3.5 w-3.5" /> Nghe giải thích
                        </button>
                      </div>
                      {!aiExplanations[qIdx] && (
                        <button
                          onClick={() => handleExplainWithAi(qIdx, q)}
                          className="self-start inline-flex items-center gap-1 rounded-lg bg-white px-2.5 py-1 font-bold text-indigo-700 border border-indigo-200 hover:bg-indigo-50 cursor-pointer"
                        >
                          <Sparkles className="h-3.5 w-3.5" />
                          Hỏi AI giải thích sâu hơn
                        </button>
                      )}
                    </div>
                  )}
                </div>
              ))}

              {!checked ? (
                <button
                  onClick={handleCheckQuiz}
                  className={`rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-5 py-2.5 text-sm font-bold text-white cursor-pointer`}
                >
                  Kiểm tra đáp án đọc hiểu
                </button>
              ) : (
                <div className="inline-flex items-center gap-2 rounded-xl bg-emerald-50 px-4 py-2 text-sm font-bold text-emerald-800">
                  <CheckCircle2 className="h-4 w-4" />
                  Đã ghi nhận kết quả đọc hiểu vào hồ sơ!
                </div>
              )}
            </div>
          </div>

          {/* Dictionary Popover Panel */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm lg:col-span-1 h-fit sticky top-4 ${theme.cardRadius}`}>
            <h3 className="text-base font-bold text-slate-900">
              Từ điển ngữ cảnh tại chỗ
            </h3>
            {lookingUp ? (
              <p className="mt-4 text-sm text-slate-500">Đang tra từ & ngữ cảnh...</p>
            ) : clickedWord ? (
              <div className="mt-3 space-y-3">
                <div className="flex items-start justify-between gap-2">
                  <div>
                    <div className="text-xl font-extrabold text-emerald-700">
                      {clickedWord.word}
                    </div>
                    <div className="text-xs text-slate-500">
                      <span className="font-mono">{clickedWord.phonetic}</span> •{" "}
                      <span className="italic">{clickedWord.partOfSpeech}</span>
                    </div>
                  </div>
                  <button
                    onClick={() =>
                      speakEnglish(clickedWord.word, defaultAccent, 0.85)
                    }
                    className="rounded-xl bg-emerald-100 p-2 text-emerald-800 hover:bg-emerald-200 cursor-pointer"
                    title="Phát âm từ này"
                  >
                    <Volume2 className="h-4 w-4" />
                  </button>
                </div>

                <div className="flex items-center justify-between gap-2 rounded-xl bg-emerald-50 p-3 text-sm font-bold text-emerald-950">
                  <span>Nghĩa: {clickedWord.meaningVi}</span>
                  <button
                    type="button"
                    onClick={() =>
                      void speakText(`${clickedWord.meaningVi}. ${clickedWord.explanationVi}`, {
                        lang: "vi",
                        kidEmotionCue: profile.schoolLevel === "cap1",
                      })
                    }
                    className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-white px-2 py-1 text-xs font-bold text-emerald-800 border border-emerald-200 hover:bg-emerald-100 cursor-pointer"
                    title="Nghe giải thích tiếng Việt"
                  >
                    <Volume2 className="h-3.5 w-3.5" /> Nghe nghĩa
                  </button>
                </div>
                <p className="text-sm text-slate-700">{clickedWord.explanationVi}</p>

                <div className="rounded-xl bg-slate-50 p-3 text-xs space-y-1">
                  <div className="font-semibold text-slate-800">
                    "{clickedWord.exampleEn}"
                  </div>
                  <div className="text-slate-500">{clickedWord.exampleVi}</div>
                </div>

                <button
                  onClick={handleSaveToSrs}
                  className="flex w-full items-center justify-center gap-2 rounded-xl bg-sky-600 py-2.5 text-sm font-bold text-white hover:bg-sky-700 cursor-pointer"
                >
                  <BookmarkPlus className="h-4 w-4" />
                  Lưu vào Sổ tay SRS
                </button>
                {savedNotice && (
                  <p className="text-center text-xs font-bold text-emerald-700">
                    {savedNotice}
                  </p>
                )}
              </div>
            ) : (
              <p className="mt-3 text-sm text-slate-500 leading-relaxed">
                Hãy bấm vào bất kỳ từ nào trong đoạn văn bên trái. Các từ có gạch chân nét đứt đã có giải thích ngữ cảnh sẵn kể cả khi ngoại tuyến!
              </p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}


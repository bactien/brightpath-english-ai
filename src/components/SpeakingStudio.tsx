import { useEffect, useRef, useState } from "react";
import {
  AudioWaveform,
  Mic,
  Play,
  Sparkles,
  Square,
  Volume2,
} from "lucide-react";
import { api } from "../services/api";
import {
  isWebSpeechRecognitionSupported,
  listenOnceWithWebSpeech,
  prefetchTtsBatch,
  speakEnglish,
  speakText,
  WavMicRecorder,
} from "../services/audio";
import { filterLessonsByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { playCelebrationChime, playTryAgainTone } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  LessonProgressItem,
  LessonRecord,
  PronunciationFeedback,
  SchoolLevel,
  StudentProfile,
} from "../types";
import { GradeTierFilter } from "./GradeTierFilter";

interface SpeakingSentence {
  text: string;
  ipa: string;
  meaningVi: string;
  focusTipVi: string;
}

interface SpeakingStudioProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  initialLessonId?: string | null;
  onProfileUpdated: (p: StudentProfile) => void;
}

export function SpeakingStudio({
  profile,
  defaultAccent,
  initialLessonId,
  onProfileUpdated,
}: SpeakingStudioProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [filterLevel, setFilterLevel] = useState<SchoolLevel>(profile.schoolLevel);
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [selectedLesson, setSelectedLesson] = useState<LessonRecord | null>(null);
  const [sentenceIdx, setSentenceIdx] = useState(0);

  const [isRecording, setIsRecording] = useState(false);
  const [waveBars, setWaveBars] = useState<number[]>(Array(20).fill(8));
  const [recordedWavB64, setRecordedWavB64] = useState<string | null>(null);
  const [recordedUrl, setRecordedUrl] = useState<string | null>(null);
  const [transcriptInput, setTranscriptInput] = useState("");
  const [sttListening, setSttListening] = useState(false);
  const [analyzing, setAnalyzing] = useState(false);
  const [feedback, setFeedback] = useState<PronunciationFeedback | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [savedWeakMsg, setSavedWeakMsg] = useState<string | null>(null);

  const recorderRef = useRef<WavMicRecorder | null>(null);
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
      .listLessons(filterLevel, "speaking")
      .then((list) => {
        setLessons(list);
        const match = initialLessonId
          ? list.find((l) => l.id === initialLessonId)
          : undefined;
        setSelectedLesson(match ?? list[0] ?? null);
        setSentenceIdx(0);
        setFeedback(null);
      })
      .catch(console.error);
  }, [filterLevel, initialLessonId]);

  const filteredLessons = filterLessonsByGradeAndTier(lessons, gradeFilter, tierFilter);

  useEffect(() => {
    if (filteredLessons.length === 0) return;
    if (!selectedLesson || !filteredLessons.some((l) => l.id === selectedLesson.id)) {
      setSelectedLesson(filteredLessons[0]);
      setSentenceIdx(0);
      setFeedback(null);
    }
  }, [gradeFilter, tierFilter, lessons]);

  const sentences =
    ((selectedLesson?.content as { sentences?: SpeakingSentence[] })?.sentences ??
      []) as SpeakingSentence[];
  const currentSentence = sentences[sentenceIdx];

  useEffect(() => {
    const cur = sentences[sentenceIdx];
    const nxt = sentences[sentenceIdx + 1];
    const items: Array<{ text: string; lang: "en" | "vi"; accent: "en-US" | "en-GB" }> = [];
    if (cur?.text) items.push({ text: cur.text, lang: "en", accent: defaultAccent });
    if (nxt?.text) items.push({ text: nxt.text, lang: "en", accent: defaultAccent });
    if (items.length > 0) void prefetchTtsBatch(items);
  }, [selectedLesson?.id, sentenceIdx, defaultAccent]);

  const handleToggleRecord = async () => {
    setErrorMsg(null);
    if (!isRecording) {
      try {
        const rec = new WavMicRecorder();
        recorderRef.current = rec;
        await rec.start((bars) => setWaveBars(bars));
        setIsRecording(true);
        setFeedback(null);
      } catch (e) {
        setErrorMsg(
          `Không mở được micro: ${e instanceof Error ? e.message : String(e)}. Bạn vẫn có thể dùng nút "Nhận diện giọng nói nhanh" hoặc nhập câu vừa đọc để kiểm tra!`
        );
      }
    } else if (recorderRef.current) {
      const res = await recorderRef.current.stop();
      setIsRecording(false);
      setWaveBars(Array(20).fill(8));
      setRecordedWavB64(res.wavBase64);
      setRecordedUrl(res.blobUrl);
    }
  };

  const handleQuickStt = async () => {
    setErrorMsg(null);
    setSttListening(true);
    try {
      const txt = await listenOnceWithWebSpeech(defaultAccent);
      setTranscriptInput(txt);
    } catch (e) {
      setErrorMsg(
        `Web Speech STT chưa khả dụng trên máy này (${
          e instanceof Error ? e.message : String(e)
        }). Hãy dùng nút Ghi âm (hoạt động với Gemini/Whisper) hoặc gõ câu bạn vừa đọc.`
      );
    } finally {
      setSttListening(false);
    }
  };

  const handleAnalyze = async () => {
    if (!currentSentence) return;
    setAnalyzing(true);
    setErrorMsg(null);
    try {
      const fb = await api.evaluatePronunciation({
        schoolLevel: profile.schoolLevel,
        expectedText: currentSentence.text,
        spokenTranscript: transcriptInput.trim() || undefined,
        audioBase64: recordedWavB64 ?? undefined,
      });
      setFeedback(fb);
      if (fb.accuracyScore >= 75) playCelebrationChime();
      else playTryAgainTone();

      const weakWords = fb.wordScores
        .filter((w) => w.status === "missing" || w.status === "close")
        .slice(0, 2);
      for (const w of weakWords) {
        api
          .addMistakeNote({
            profileId: profile.id,
            sourceSkill: "speaking",
            itemText: w.word,
            correctionText: currentSentence.ipa,
            noteVi: w.tipVi ?? currentSentence.focusTipVi,
          })
          .catch(() => undefined);
      }
      if (fb.transcript && !transcriptInput.trim()) {
        setTranscriptInput(fb.transcript);
      }
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "speaking",
        lessonId: selectedLesson?.id,
        title: `Phát âm: ${currentSentence.text.slice(0, 32)}...`,
        score: fb.accuracyScore,
        xpEarned: Math.max(10, Math.round(fb.accuracyScore / 4)),
        durationSeconds: 60,
      });
      onProfileUpdated(updated);
      refreshProgress();
    } catch (e) {
      setErrorMsg(String(e));
    } finally {
      setAnalyzing(false);
    }
  };

  return (
    <div className="space-y-5">
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <Mic className="h-6 w-6 text-rose-500" />
              Studio Luyện Nói & Chỉnh Phát Âm AI (Speaking & Shadowing)
            </h2>
            <p className="text-sm text-slate-600">
              Nghe mẫu chậm/chuẩn để đọc đuổi (Shadowing), ghi âm giọng nói và nhận phân tích lỗi âm cuối dành riêng cho học sinh Việt Nam.
            </p>
          </div>
          <div className="flex items-center gap-1.5">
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
                  setSelectedLesson(l);
                  setSentenceIdx(0);
                  setFeedback(null);
                }}
                className={`inline-flex items-center gap-1.5 rounded-xl border px-3.5 py-2 text-sm cursor-pointer ${
                  selectedLesson?.id === l.id
                    ? "border-rose-400 bg-rose-50 font-semibold text-rose-900"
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
      </div>

      {currentSentence && (
        <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
          {/* Practice Card */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
            <div className="flex items-center justify-between">
              <span className="text-xs font-bold uppercase text-slate-500">
                Mẫu câu {sentenceIdx + 1} / {sentences.length}
              </span>
              <div className="flex gap-1.5">
                {sentences.map((_, i) => (
                  <button
                    key={i}
                    onClick={() => {
                      setSentenceIdx(i);
                      setFeedback(null);
                      setTranscriptInput("");
                      setRecordedWavB64(null);
                      setRecordedUrl(null);
                    }}
                    className={`h-7 w-7 rounded-lg text-xs font-bold cursor-pointer ${
                      i === sentenceIdx
                        ? "bg-rose-500 text-white"
                        : "bg-slate-100 text-slate-600"
                    }`}
                  >
                    {i + 1}
                  </button>
                ))}
              </div>
            </div>

            <div className="rounded-2xl bg-gradient-to-br from-rose-50 to-amber-50 p-4 border border-rose-100">
              <p className="text-lg font-bold text-slate-900 leading-relaxed">
                {currentSentence.text}
              </p>
              <p className="mt-1 font-mono text-xs text-slate-600">
                {currentSentence.ipa}
              </p>
              <p className="mt-2 text-sm text-slate-700">
                {currentSentence.meaningVi}
              </p>
              <div className="mt-2 flex items-start justify-between gap-2 rounded-lg bg-white/80 px-3 py-1.5 text-xs text-rose-800">
                <p>
                  🎯 <strong>Mẹo phát âm:</strong> {currentSentence.focusTipVi}
                </p>
                <button
                  type="button"
                  onClick={() =>
                    void speakText(currentSentence.focusTipVi, {
                      lang: "vi",
                      kidEmotionCue: profile.schoolLevel === "cap1",
                    })
                  }
                  className="shrink-0 inline-flex items-center gap-1 rounded-md bg-rose-50 px-2 py-0.5 text-[11px] font-bold text-rose-800 border border-rose-200 hover:bg-rose-100 cursor-pointer"
                  title="Nghe mẹo phát âm bằng tiếng Việt"
                >
                  <Volume2 className="h-3.5 w-3.5" /> Nghe mẹo
                </button>
              </div>
            </div>

            {/* Shadowing Model Audio */}
            <div className="flex flex-wrap gap-2">
              <button
                onClick={() =>
                  speakEnglish(
                    currentSentence.text,
                    defaultAccent,
                    0.75,
                    selectedLesson?.voicePreset ?? undefined
                  )
                }
                className="inline-flex items-center gap-1.5 rounded-xl bg-amber-100 px-3.5 py-2 text-xs font-bold text-amber-900 hover:bg-amber-200 cursor-pointer"
              >
                <Volume2 className="h-4 w-4" />
                Nghe chậm 0.75x (Shadowing)
              </button>
              <button
                onClick={() =>
                  speakEnglish(
                    currentSentence.text,
                    defaultAccent,
                    1.0,
                    selectedLesson?.voicePreset ?? undefined
                  )
                }
                className="inline-flex items-center gap-1.5 rounded-xl bg-sky-100 px-3.5 py-2 text-xs font-bold text-sky-900 hover:bg-sky-200 cursor-pointer"
              >
                <Volume2 className="h-4 w-4" />
                Nghe tốc độ chuẩn 1.0x
              </button>
            </div>

            {/* Recorder + Waveform */}
            <div className="rounded-2xl border border-slate-200 bg-slate-50 p-4 space-y-3">
              <div className="flex items-center justify-between">
                <span className="flex items-center gap-1.5 text-xs font-bold text-slate-600">
                  <AudioWaveform className="h-4 w-4 text-rose-500" />
                  Ghi âm giọng đọc của bạn
                </span>
                {isRecording && (
                  <span className="animate-pulse rounded-full bg-rose-500 px-2 py-0.5 text-[11px] font-bold text-white">
                    Đang ghi âm...
                  </span>
                )}
              </div>

              {/* Waveform Bars */}
              <div className="flex h-12 items-end justify-center gap-1 rounded-xl bg-white px-3 py-2 border border-slate-200">
                {waveBars.map((h, i) => (
                  <div
                    key={i}
                    className={`w-2 rounded-full transition-all duration-75 ${
                      isRecording ? "bg-rose-500" : "bg-slate-300"
                    }`}
                    style={{ height: `${Math.max(12, h)}%` }}
                  />
                ))}
              </div>

              <div className="flex flex-wrap gap-2">
                <button
                  onClick={handleToggleRecord}
                  className={`inline-flex flex-1 items-center justify-center gap-2 rounded-xl py-2.5 text-sm font-bold text-white shadow-sm cursor-pointer ${
                    isRecording
                      ? "bg-slate-800 hover:bg-slate-900"
                      : "bg-rose-500 hover:bg-rose-600"
                  }`}
                >
                  {isRecording ? (
                    <>
                      <Square className="h-4 w-4" /> Dừng ghi âm
                    </>
                  ) : (
                    <>
                      <Mic className="h-4 w-4" /> Bắt đầu ghi âm
                    </>
                  )}
                </button>

                {isWebSpeechRecognitionSupported() && (
                  <button
                    onClick={handleQuickStt}
                    disabled={sttListening}
                    className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2.5 text-xs font-bold text-slate-700 hover:bg-slate-100 cursor-pointer"
                  >
                    <Play className="h-3.5 w-3.5 text-indigo-600" />
                    {sttListening ? "Đang nghe..." : "STT nhanh"}
                  </button>
                )}
              </div>

              {recordedUrl && (
                <div className="pt-1">
                  <p className="mb-1 text-xs font-semibold text-slate-500">
                    Nghe lại giọng đọc vừa thu:
                  </p>
                  <audio controls src={recordedUrl} className="w-full h-9" />
                </div>
              )}

              <div>
                <label className="text-xs font-semibold text-slate-600">
                  Nội dung nhận diện / Hoặc gõ lại những gì bạn vừa đọc để đối chiếu Offline:
                </label>
                <input
                  value={transcriptInput}
                  onChange={(e) => setTranscriptInput(e.target.value)}
                  placeholder="Tự động điền khi dùng Gemini/Whisper/STT, hoặc gõ thủ công..."
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm focus:border-rose-400 focus:outline-none"
                />
              </div>

              {errorMsg && (
                <p className="rounded-xl bg-rose-50 p-2.5 text-xs font-medium text-rose-700">
                  {errorMsg}
                </p>
              )}

              <button
                onClick={handleAnalyze}
                disabled={analyzing || (!recordedWavB64 && !transcriptInput.trim())}
                className="flex w-full items-center justify-center gap-2 rounded-xl bg-indigo-600 py-2.5 text-sm font-bold text-white hover:bg-indigo-700 disabled:opacity-50 cursor-pointer"
              >
                <Sparkles className="h-4 w-4" />
                {analyzing ? "AI đang phân tích phát âm..." : "Chấm điểm & Phân tích phát âm"}
              </button>
            </div>
          </div>

          {/* Feedback Panel */}
          <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
            <h3 className="text-base font-bold text-slate-900">
              Kết quả phân tích phát âm
            </h3>
            {feedback ? (
              <div className="mt-4 space-y-4">
                <div className="grid grid-cols-2 gap-3">
                  <div className="rounded-2xl bg-emerald-50 p-3.5 text-center border border-emerald-200">
                    <div className="text-xs font-semibold text-emerald-700">
                      Độ chính xác
                    </div>
                    <div className="mt-1 text-3xl font-extrabold text-emerald-800">
                      {feedback.accuracyScore}%
                    </div>
                  </div>
                  <div className="rounded-2xl bg-sky-50 p-3.5 text-center border border-sky-200">
                    <div className="text-xs font-semibold text-sky-700">
                      Độ trôi chảy
                    </div>
                    <div className="mt-1 text-3xl font-extrabold text-sky-800">
                      {feedback.fluencyScore}%
                    </div>
                  </div>
                </div>

                {feedback.transcript && (
                  <div className="rounded-xl bg-slate-50 p-3 text-sm">
                    <span className="text-xs font-semibold text-slate-500">
                      Hệ thống nghe được:
                    </span>
                    <p className="mt-0.5 font-medium text-slate-800">
                      "{feedback.transcript}"
                    </p>
                  </div>
                )}

                <div>
                  <span className="text-xs font-bold uppercase text-slate-500">
                    Chi tiết từng từ (Xanh = Chuẩn • Vàng = Gần đúng • Đỏ = Thiếu/Sai)
                  </span>
                  <div className="mt-2 flex flex-wrap gap-2">
                    {feedback.wordScores.map((ws, i) => {
                      const cls =
                        ws.status === "exact"
                          ? "bg-emerald-100 text-emerald-900 border-emerald-300"
                          : ws.status === "close"
                          ? "bg-amber-100 text-amber-900 border-amber-300"
                          : "bg-rose-100 text-rose-900 border-rose-300";
                      return (
                        <div
                          key={i}
                          title={ws.tipVi ?? "Phát âm chuẩn"}
                          className={`rounded-xl border px-3 py-1 text-sm font-bold ${cls}`}
                        >
                          {ws.word}
                        </div>
                      );
                    })}
                  </div>
                </div>

                <div className="space-y-2 rounded-xl bg-amber-50 p-4 border border-amber-200">
                  <div className="text-xs font-bold uppercase text-amber-800">
                    Gợi ý sửa lỗi cho học sinh Việt Nam
                  </div>
                  <ul className="list-disc pl-4 space-y-1 text-sm text-amber-950">
                    {feedback.vietnameseTips.map((tip, i) => (
                      <li key={i}>{tip}</li>
                    ))}
                  </ul>
                </div>

                <div className="flex items-start justify-between gap-2 rounded-xl bg-indigo-50 p-3.5 text-sm font-semibold text-indigo-900">
                  <div>
                    💬 {feedback.encouragementVi}
                    <span className="ml-2 text-xs font-normal text-indigo-600">
                      ({feedback.providerUsed})
                    </span>
                  </div>
                  <div className="flex shrink-0 flex-wrap gap-1.5">
                    {feedback.wordScores.some((w) => w.status !== "exact") && (
                      <button
                        type="button"
                        onClick={async () => {
                          const targetWord = feedback.wordScores.find((w) => w.status !== "exact");
                          if (!targetWord || !currentSentence) return;
                          try {
                            await api.addVocabCard({
                              profileId: profile.id,
                              word: targetWord.word,
                              phonetic: currentSentence.ipa,
                              meaningVi: currentSentence.meaningVi,
                              partOfSpeech: "phrase",
                              exampleEn: currentSentence.text,
                              exampleVi: currentSentence.meaningVi,
                              schoolLevel: profile.schoolLevel,
                            });
                            setSavedWeakMsg(`Đã lưu "${targetWord.word}" vào Sổ tay SRS!`);
                          } catch (err) {
                            setSavedWeakMsg(String(err));
                          }
                        }}
                        className="inline-flex items-center gap-1 rounded-lg bg-emerald-600 px-2.5 py-1 text-xs font-bold text-white hover:bg-emerald-700 cursor-pointer"
                      >
                        + Lưu từ khó vào SRS
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() =>
                        void speakText(
                          `${feedback.encouragementVi}. ${feedback.vietnameseTips.join(". ")}`,
                          {
                            lang: "vi",
                            kidEmotionCue: profile.schoolLevel === "cap1",
                          }
                        )
                      }
                      className="inline-flex items-center gap-1 rounded-lg bg-white px-2.5 py-1 text-xs font-bold text-indigo-800 border border-indigo-200 hover:bg-indigo-100 cursor-pointer"
                    >
                      <Volume2 className="h-3.5 w-3.5" /> Nghe nhận xét
                    </button>
                  </div>
                </div>
                {savedWeakMsg && (
                  <p className="text-xs font-bold text-emerald-700">{savedWeakMsg}</p>
                )}
              </div>
            ) : (
              <div className="mt-10 text-center text-sm text-slate-500 space-y-2">
                <p>Hãy bấm <strong>Bắt đầu ghi âm</strong> và đọc to câu mẫu bên trái.</p>
                <p className="text-xs text-slate-400">
                  Hỗ trợ đánh giá âm thanh trực tiếp qua Gemini Multimodal, Whisper STT, hoặc đối chiếu ngữ âm Offline.
                </p>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}


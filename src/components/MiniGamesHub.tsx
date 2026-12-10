import { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  Flame,
  Gamepad2,
  Headphones,
  Puzzle,
  RotateCcw,
  Sparkles,
  Timer,
  Volume2,
  XCircle,
} from "lucide-react";
import { api } from "../services/api";
import { speakEnglish, stopSpeaking } from "../services/audio";
import {
  buildListeningLightningDeck,
  buildSentencePuzzles,
  buildWordMatchPairs,
  checkSentenceOrder,
  computeMiniGameXp,
} from "../services/miniGames";
import {
  playCelebrationChime,
  playClickPop,
  playCorrectChime,
  playTryAgainTone,
} from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { LessonRecord, StudentProfile, VocabCard } from "../types";

interface MiniGamesHubProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: (p: StudentProfile) => void;
}

type GameMode = "match" | "sentence" | "lightning";

export function MiniGamesHub({
  profile,
  defaultAccent,
  onProfileUpdated,
}: MiniGamesHubProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [mode, setMode] = useState<GameMode>("match");
  const [cards, setCards] = useState<VocabCard[]>([]);
  const [lessons, setLessons] = useState<LessonRecord[]>([]);
  const [statusNotice, setStatusNotice] = useState<string | null>(null);

  // Word Match state
  const [selectedWordId, setSelectedWordId] = useState<string | null>(null);
  const [matchedIds, setMatchedIds] = useState<string[]>([]);
  const [matchWrongPair, setMatchWrongPair] = useState(false);
  const [matchCombo, setMatchCombo] = useState(0);
  const [matchMaxCombo, setMatchMaxCombo] = useState(0);

  // Sentence Builder state
  const [puzzleIdx, setPuzzleIdx] = useState(0);
  const [pickedIndices, setPickedIndices] = useState<number[]>([]);
  const [puzzleChecked, setPuzzleChecked] = useState<"ok" | "wrong" | null>(null);

  // 60s Listening Lightning state
  const [lightningIdx, setLightningIdx] = useState(0);
  const [lightningStarted, setLightningStarted] = useState(false);
  const [secondsLeft, setSecondsLeft] = useState(60);
  const [lightningScore, setLightningScore] = useState(0);
  const [lightningCombo, setLightningCombo] = useState(0);
  const [lightningMaxCombo, setLightningMaxCombo] = useState(0);
  const [lightningFinished, setLightningFinished] = useState(false);

  useEffect(() => {
    Promise.all([
      api.listVocabCards(profile.id, false),
      api.listLessons(profile.schoolLevel, "speaking"),
    ])
      .then(([c, l]) => {
        setCards(c);
        setLessons(l);
      })
      .catch(console.error);
    return () => stopSpeaking();
  }, [profile.id, profile.schoolLevel]);

  const matchPairs = useMemo(() => buildWordMatchPairs(cards, 6), [cards]);
  const scrambledMeanings = useMemo(() => {
    const arr = [...matchPairs];
    return arr.sort((a, b) => a.meaningVi.localeCompare(b.meaningVi));
  }, [matchPairs]);

  const puzzles = useMemo(
    () => buildSentencePuzzles(lessons, profile.schoolLevel, 8),
    [lessons, profile.schoolLevel]
  );
  const activePuzzle = puzzles[puzzleIdx];

  const lightningDeck = useMemo(() => buildListeningLightningDeck(cards, 10), [cards]);
  const activeLightning = lightningDeck[lightningIdx];

  // Countdown timer for Listening Lightning
  useEffect(() => {
    if (!lightningStarted || lightningFinished) return;
    if (secondsLeft <= 0) {
      setLightningFinished(true);
      void finishGameActivity(
        "Phản xạ Nghe 60s",
        Math.min(100, lightningScore * 12),
        lightningMaxCombo
      );
      return;
    }
    const id = window.setTimeout(() => setSecondsLeft((s) => s - 1), 1000);
    return () => window.clearTimeout(id);
  }, [lightningStarted, lightningFinished, secondsLeft]);

  const finishGameActivity = async (title: string, score: number, maxCombo: number) => {
    const xp = computeMiniGameXp(score, maxCombo);
    try {
      const updated = await api.recordActivity({
        profileId: profile.id,
        skill: "listening",
        title: `Mini-Game: ${title}`,
        score,
        xpEarned: xp,
        durationSeconds: 60,
      });
      onProfileUpdated(updated);
      setStatusNotice(`🎉 Tuyệt vời! Ghi nhận ${score}/100 điểm (+${xp} XP • Max Combo ${maxCombo}x)!`);
      playCelebrationChime();
    } catch (e) {
      setStatusNotice(String(e));
    }
  };

  const handlePickMeaning = (meaningCardId: string) => {
    if (!selectedWordId || matchedIds.includes(meaningCardId)) return;
    if (selectedWordId === meaningCardId) {
      playCorrectChime();
      const nextMatched = [...matchedIds, meaningCardId];
      const nextCombo = matchCombo + 1;
      const nextMax = Math.max(matchMaxCombo, nextCombo);
      setMatchedIds(nextMatched);
      setSelectedWordId(null);
      setMatchWrongPair(false);
      setMatchCombo(nextCombo);
      setMatchMaxCombo(nextMax);

      if (nextMatched.length === matchPairs.length && matchPairs.length > 0) {
        void finishGameActivity("Ghép Cặp Từ – Nghĩa", 100, nextMax);
      }
    } else {
      playTryAgainTone();
      setMatchWrongPair(true);
      setMatchCombo(0);
    }
  };

  const resetMatch = () => {
    playClickPop();
    setSelectedWordId(null);
    setMatchedIds([]);
    setMatchWrongPair(false);
    setMatchCombo(0);
    setMatchMaxCombo(0);
    setStatusNotice(null);
  };

  const handleCheckPuzzle = async () => {
    if (!activePuzzle) return;
    const pickedWords = pickedIndices.map((idx) => activePuzzle.shuffledTokens[idx]);
    const ok = checkSentenceOrder(pickedWords, activePuzzle.answerWords);
    if (ok) {
      setPuzzleChecked("ok");
      playCelebrationChime();
      const xp = computeMiniGameXp(95, 2);
      try {
        const updated = await api.recordActivity({
          profileId: profile.id,
          skill: "writing",
          title: `Xếp câu: ${activePuzzle.lessonTitle}`,
          score: 95,
          xpEarned: xp,
          durationSeconds: 45,
        });
        onProfileUpdated(updated);
        setStatusNotice(`✨ Chính xác! Bạn vừa nhận +${xp} XP!`);
      } catch (e) {
        setStatusNotice(String(e));
      }
    } else {
      setPuzzleChecked("wrong");
      playTryAgainTone();
    }
  };

  const startLightning = () => {
    playClickPop();
    setLightningIdx(0);
    setSecondsLeft(60);
    setLightningScore(0);
    setLightningCombo(0);
    setLightningMaxCombo(0);
    setLightningFinished(false);
    setLightningStarted(true);
    setStatusNotice(null);
    if (lightningDeck[0]) {
      void speakEnglish(lightningDeck[0].word, defaultAccent, theme.defaultSpeechRate);
    }
  };

  const handlePickLightningOption = (opt: string) => {
    if (!activeLightning || lightningFinished) return;
    const isRight = opt === activeLightning.correctMeaningVi;
    if (isRight) {
      playCorrectChime();
      const nextCombo = lightningCombo + 1;
      const nextMax = Math.max(lightningMaxCombo, nextCombo);
      const nextScore = lightningScore + 1;
      setLightningScore(nextScore);
      setLightningCombo(nextCombo);
      setLightningMaxCombo(nextMax);
      if (lightningIdx + 1 >= lightningDeck.length) {
        setLightningFinished(true);
        const pct = Math.round((nextScore / Math.max(1, lightningDeck.length)) * 100);
        void finishGameActivity("Phản xạ Nghe 60s", pct, nextMax);
      } else {
        const nextIdx = lightningIdx + 1;
        setLightningIdx(nextIdx);
        void speakEnglish(lightningDeck[nextIdx].word, defaultAccent, theme.defaultSpeechRate);
      }
    } else {
      playTryAgainTone();
      setLightningCombo(0);
    }
  };

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-extrabold text-slate-900">
              <Gamepad2 className="h-6 w-6 text-violet-600" />
              Khu Trò chơi Học Tiếng Anh (Mini-Games Hub)
            </h2>
            <p className="mt-1 text-sm text-slate-600">
              Vừa chơi vừa nhớ từ vựng SRS và trật tự câu tiếng Anh tự nhiên — tích điểm XP mở khóa phụ kiện Mascot!
            </p>
          </div>
          <div className="flex flex-wrap gap-1.5">
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setMode("match");
                setStatusNotice(null);
              }}
              className={`min-h-[40px] rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer ${mode === "match"
                  ? `${theme.accentBg} text-white`
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                }`}
            >
              🧩 Ghép Cặp Từ – Nghĩa
            </button>
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setMode("sentence");
                setStatusNotice(null);
              }}
              className={`min-h-[40px] rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer ${mode === "sentence"
                  ? "bg-amber-500 text-white"
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                }`}
            >
              🧱 Xếp Câu Thông Minh
            </button>
            <button
              type="button"
              onClick={() => {
                playClickPop();
                setMode("lightning");
                setStatusNotice(null);
              }}
              className={`min-h-[40px] rounded-xl px-3.5 py-2 text-xs font-bold cursor-pointer ${mode === "lightning"
                  ? "bg-violet-600 text-white"
                  : "bg-slate-100 text-slate-700 hover:bg-slate-200"
                }`}
            >
              ⚡ Phản Xạ Nghe 60s
            </button>
          </div>
        </div>
      </div>

      {statusNotice && (
        <div className={`border border-emerald-200 bg-emerald-50 px-4 py-3 text-sm font-bold text-emerald-900 ${theme.cardRadius}`}>
          {statusNotice}
        </div>
      )}

      {/* Mode 1: Word Tap & Match */}
      {mode === "match" && (
        <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 className="text-base font-extrabold text-slate-900">
                Chạm Từ tiếng Anh (nghe phát âm) → chạm Nghĩa tiếng Việt tương ứng
              </h3>
              <p className="text-xs text-slate-500">
                Đã ghép: {matchedIds.length}/{matchPairs.length} • Combo hiện tại: {matchCombo}x
              </p>
            </div>
            <button
              type="button"
              onClick={resetMatch}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 px-3 py-1.5 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
            >
              <RotateCcw className="h-3.5 w-3.5" /> Chơi lại
            </button>
          </div>

          {matchWrongPair && (
            <p className="text-xs font-bold text-rose-600">
              Chưa khớp rồi! Nghe lại phát âm rồi thử cặp khác nhé.
            </p>
          )}

          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <div className="space-y-2">
              <div className="text-xs font-bold uppercase text-slate-400">Cột Tiếng Anh</div>
              {matchPairs.map((pair) => {
                const done = matchedIds.includes(pair.id);
                const active = selectedWordId === pair.id;
                return (
                  <button
                    key={pair.id}
                    type="button"
                    disabled={done}
                    onClick={() => {
                      setMatchWrongPair(false);
                      setSelectedWordId(pair.id);
                      void speakEnglish(pair.word, defaultAccent, theme.defaultSpeechRate);
                    }}
                    className={`flex w-full min-h-[50px] items-center justify-between rounded-2xl border px-4 py-2.5 text-left text-sm font-bold transition cursor-pointer ${done
                        ? "border-emerald-200 bg-emerald-50 text-emerald-800 opacity-70"
                        : active
                          ? "border-sky-500 bg-sky-50 text-sky-900 ring-2 ring-sky-200"
                          : "border-slate-200 bg-slate-50 text-slate-900 hover:border-sky-300"
                      }`}
                  >
                    <span>
                      {pair.word}{" "}
                      <span className="ml-1 font-mono text-xs font-normal text-slate-500">
                        {pair.phonetic}
                      </span>
                    </span>
                    <Volume2 className="h-4 w-4 text-sky-600 shrink-0" />
                  </button>
                );
              })}
            </div>

            <div className="space-y-2">
              <div className="text-xs font-bold uppercase text-slate-400">Cột Nghĩa Tiếng Việt</div>
              {scrambledMeanings.map((pair) => {
                const done = matchedIds.includes(pair.id);
                return (
                  <button
                    key={`vi-${pair.id}`}
                    type="button"
                    disabled={done || !selectedWordId}
                    onClick={() => handlePickMeaning(pair.id)}
                    className={`flex w-full min-h-[50px] items-center justify-between rounded-2xl border px-4 py-2.5 text-left text-sm font-semibold transition cursor-pointer ${done
                        ? "border-emerald-200 bg-emerald-50 text-emerald-800 opacity-70"
                        : selectedWordId
                          ? "border-slate-200 bg-white text-slate-800 hover:border-amber-400 hover:bg-amber-50/40"
                          : "border-slate-200 bg-slate-50 text-slate-400"
                      }`}
                  >
                    <span>{pair.meaningVi}</span>
                    {done && <CheckCircle2 className="h-4 w-4 text-emerald-600" />}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Mode 2: Sentence Builder */}
      {mode === "sentence" && activePuzzle && (
        <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="inline-flex items-center gap-1.5 text-xs font-bold uppercase text-amber-700">
                <Puzzle className="h-4 w-4" />
                Câu {puzzleIdx + 1}/{puzzles.length} • {activePuzzle.lessonTitle}
              </div>
              <p className="mt-1 text-sm font-bold text-slate-900">
                Nghĩa tiếng Việt: {activePuzzle.meaningVi}
              </p>
            </div>
            <button
              type="button"
              onClick={() =>
                void speakEnglish(
                  activePuzzle.answerWords.join(" "),
                  defaultAccent,
                  0.85
                )
              }
              className="inline-flex items-center gap-1.5 rounded-xl bg-amber-100 px-3.5 py-2 text-xs font-bold text-amber-900 hover:bg-amber-200 cursor-pointer"
            >
              <Volume2 className="h-4 w-4" /> Nghe mẫu gợi ý
            </button>
          </div>

          {/* Selected sentence tray */}
          <div className="min-h-[68px] rounded-2xl border-2 border-dashed border-slate-300 bg-slate-50 p-3 flex flex-wrap gap-2 items-center">
            {pickedIndices.length === 0 ? (
              <span className="text-xs text-slate-400">
                Chạm vào các thẻ từ bên dưới theo đúng trật tự câu...
              </span>
            ) : (
              pickedIndices.map((tokenIdx, pos) => (
                <button
                  key={`${tokenIdx}-${pos}`}
                  type="button"
                  onClick={() => {
                    playClickPop();
                    setPickedIndices((prev) => prev.filter((_, i) => i !== pos));
                    setPuzzleChecked(null);
                  }}
                  className="rounded-xl border border-indigo-300 bg-white px-3 py-1.5 text-sm font-bold text-indigo-900 shadow-xs cursor-pointer hover:bg-rose-50"
                >
                  {activePuzzle.shuffledTokens[tokenIdx]}
                </button>
              ))
            )}
          </div>

          {/* Available token pool */}
          <div className="flex flex-wrap gap-2">
            {activePuzzle.shuffledTokens.map((tok, idx) => {
              const used = pickedIndices.includes(idx);
              return (
                <button
                  key={`${tok}-${idx}`}
                  type="button"
                  disabled={used}
                  onClick={() => {
                    playClickPop();
                    setPickedIndices((prev) => [...prev, idx]);
                    setPuzzleChecked(null);
                  }}
                  className={`min-h-[40px] rounded-xl border px-3.5 py-1.5 text-sm font-bold transition cursor-pointer ${used
                      ? "border-slate-200 bg-slate-100 text-slate-300 cursor-not-allowed"
                      : "border-slate-300 bg-white text-slate-800 hover:border-amber-400 hover:bg-amber-50"
                    }`}
                >
                  {tok}
                </button>
              );
            })}
          </div>

          {puzzleChecked === "ok" && (
            <div className="flex items-center gap-2 rounded-xl bg-emerald-50 p-3 text-sm font-bold text-emerald-800">
              <CheckCircle2 className="h-5 w-5 text-emerald-600" />
              Chính xác tuyệt đối! Câu chuẩn: "{activePuzzle.answerWords.join(" ")}"
            </div>
          )}
          {puzzleChecked === "wrong" && (
            <div className="flex items-center gap-2 rounded-xl bg-amber-50 p-3 text-sm font-semibold text-amber-900">
              <XCircle className="h-5 w-5 text-rose-500" />
              Gần đúng rồi! Bấm vào từ ở khung trên để gỡ ra và sắp xếp lại nhé.
            </div>
          )}

          <div className="flex flex-wrap gap-2">
            <button
              type="button"
              disabled={pickedIndices.length < activePuzzle.answerWords.length}
              onClick={() => void handleCheckPuzzle()}
              className="min-h-[42px] rounded-xl bg-amber-500 px-5 py-2 text-sm font-bold text-white hover:bg-amber-600 disabled:opacity-50 cursor-pointer"
            >
              Kiểm tra câu
            </button>
            <button
              type="button"
              onClick={() => {
                setPickedIndices([]);
                setPuzzleChecked(null);
              }}
              className="min-h-[42px] rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
            >
              Xóa xếp lại
            </button>
            <button
              type="button"
              onClick={() => {
                setPuzzleIdx((i) => (i + 1) % puzzles.length);
                setPickedIndices([]);
                setPuzzleChecked(null);
              }}
              className="min-h-[42px] rounded-xl border border-indigo-200 bg-indigo-50 px-4 py-2 text-xs font-bold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
            >
              Câu tiếp theo →
            </button>
          </div>
        </div>
      )}

      {/* Mode 3: 60s Listening Lightning */}
      {mode === "lightning" && (
        <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-3">
              <span className="inline-flex items-center gap-1.5 rounded-full bg-violet-100 px-3 py-1 text-xs font-extrabold text-violet-900">
                <Timer className="h-4 w-4" />
                {secondsLeft}s
              </span>
              <span className="inline-flex items-center gap-1 rounded-full bg-amber-100 px-3 py-1 text-xs font-extrabold text-amber-900">
                <Flame className="h-4 w-4 text-orange-500" />
                Combo {lightningCombo}x
              </span>
              <span className="text-xs font-bold text-slate-600">
                Điểm: {lightningScore}/{lightningDeck.length}
              </span>
            </div>

            <button
              type="button"
              onClick={startLightning}
              className="inline-flex min-h-[40px] items-center gap-1.5 rounded-xl bg-violet-600 px-4 py-2 text-xs font-bold text-white hover:bg-violet-700 cursor-pointer"
            >
              <Sparkles className="h-4 w-4" />
              {lightningStarted ? "Chơi lượt mới" : "Bắt đầu 60 giây!"}
            </button>
          </div>

          {!lightningStarted ? (
            <div className="rounded-2xl border border-violet-200 bg-violet-50/70 p-6 text-center space-y-2">
              <Headphones className="mx-auto h-10 w-10 text-violet-600" />
              <div className="text-base font-extrabold text-slate-900">
                Thử thách Phản xạ Nghe Từ vựng 60 Giây
              </div>
              <p className="text-xs text-slate-600">
                Bấm nút "Bắt đầu 60 giây!" để nghe từng từ và chạm thật nhanh đúng nghĩa tiếng Việt.
              </p>
            </div>
          ) : lightningFinished ? (
            <div className="rounded-2xl border border-emerald-200 bg-emerald-50 p-6 text-center space-y-2">
              <div className="text-lg font-extrabold text-emerald-900">
                Hết lượt! Bạn trả lời đúng {lightningScore}/{lightningDeck.length} từ • Max Combo {lightningMaxCombo}x
              </div>
              <p className="text-xs text-emerald-800">
                Bấm "Chơi lượt mới" để rèn phản xạ nhanh hơn nữa!
              </p>
            </div>
          ) : (
            activeLightning && (
              <div className="space-y-4">
                <div className="flex flex-col items-center justify-center rounded-2xl border border-slate-200 bg-slate-50 p-5 gap-3">
                  <button
                    type="button"
                    onClick={() =>
                      void speakEnglish(
                        activeLightning.word,
                        defaultAccent,
                        theme.defaultSpeechRate
                      )
                    }
                    className="inline-flex min-h-[48px] items-center gap-2 rounded-2xl bg-sky-600 px-5 py-2.5 text-sm font-extrabold text-white shadow-sm hover:bg-sky-700 cursor-pointer"
                  >
                    <Volume2 className="h-5 w-5" />
                    Nghe lại từ ({lightningIdx + 1}/{lightningDeck.length})
                  </button>
                  <span className="font-mono text-xs text-slate-500">
                    {activeLightning.phonetic}
                  </span>
                </div>

                <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
                  {activeLightning.options.map((opt) => (
                    <button
                      key={opt}
                      type="button"
                      onClick={() => handlePickLightningOption(opt)}
                      className="min-h-[52px] rounded-2xl border border-slate-200 bg-white px-4 py-3 text-left text-sm font-bold text-slate-900 hover:border-violet-400 hover:bg-violet-50 cursor-pointer transition"
                    >
                      {opt}
                    </button>
                  ))}
                </div>
              </div>
            )
          )}
        </div>
      )}
    </div>
  );
}


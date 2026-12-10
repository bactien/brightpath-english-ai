import { useEffect, useMemo, useState } from "react";
import { CheckCircle2, Keyboard, Layers, ListChecks, Plus, RotateCw, Trash2, Volume2, XCircle } from "lucide-react";
import { api } from "../services/api";
import { speakEnglish, speakText } from "../services/audio";
import { filterVocabByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { buildSrsQuizOptions, checkSpellingAnswer } from "../services/srsQuiz";
import { LEVEL_THEMES } from "../theme";
import type { StudentProfile, VocabCard } from "../types";
import { GradeTierFilter } from "./GradeTierFilter";

interface VocabSrsViewProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: (p: StudentProfile) => void;
}

type SrsMode = "flashcard" | "quiz" | "spelling";

export function VocabSrsView({
  profile,
  defaultAccent,
  onProfileUpdated,
}: VocabSrsViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [cards, setCards] = useState<VocabCard[]>([]);
  const [dueCards, setDueCards] = useState<VocabCard[]>([]);
  const [mode, setMode] = useState<SrsMode>("flashcard");
  const [flipped, setFlipped] = useState(false);

  const [quizPicked, setQuizPicked] = useState<string | null>(null);
  const [spellingInput, setSpellingInput] = useState("");
  const [spellingResult, setSpellingResult] = useState<boolean | null>(null);

  const [word, setWord] = useState("");
  const [phonetic, setPhonetic] = useState("");
  const [meaningVi, setMeaningVi] = useState("");
  const [exampleEn, setExampleEn] = useState("");
  const [exampleVi, setExampleVi] = useState("");
  const [showAdd, setShowAdd] = useState(false);
  const [gradeFilter, setGradeFilter] = useState<GradeFilter>("all");
  const [tierFilter, setTierFilter] = useState<TierFilter>("all");
  const [importMsg, setImportMsg] = useState<string | null>(null);
  const [importingPack, setImportingPack] = useState(false);

  const refresh = async () => {
    const [all, due] = await Promise.all([
      api.listVocabCards(profile.id, false),
      api.listVocabCards(profile.id, true),
    ]);
    setCards(all);
    setDueCards(due);
  };

  useEffect(() => {
    refresh().catch(console.error);
    setFlipped(false);
    setQuizPicked(null);
    setSpellingInput("");
    setSpellingResult(null);
  }, [profile.id]);

  const filteredDueCards = useMemo(
    () => filterVocabByGradeAndTier(dueCards, gradeFilter, tierFilter),
    [dueCards, gradeFilter, tierFilter]
  );
  const filteredAllCards = useMemo(
    () => filterVocabByGradeAndTier(cards, gradeFilter, tierFilter),
    [cards, gradeFilter, tierFilter]
  );
  const activeCard = filteredDueCards[0] ?? dueCards[0];
  const quizOptions = useMemo(
    () => (activeCard ? buildSrsQuizOptions(activeCard, cards, 4) : []),
    [activeCard?.id, cards.length]
  );

  const targetPackGrade =
    typeof gradeFilter === "number"
      ? gradeFilter
      : Math.min(9, Math.max(1, profile.grade || 1));

  const handleImportGradePack = async () => {
    setImportingPack(true);
    setImportMsg(null);
    try {
      const added = await api.seedGradeVocabToProfile(profile.id, targetPackGrade);
      await refresh();
      setGradeFilter(targetPackGrade);
      setImportMsg(`Đã nạp ${added.length} từ vựng Lớp ${targetPackGrade} (Cơ bản → Nâng cao) vào SRS!`);
    } finally {
      setImportingPack(false);
    }
  };

  const handleRate = async (score: number) => {
    if (!activeCard) return;
    await api.reviewVocabCard(activeCard.id, score);
    setFlipped(false);
    setQuizPicked(null);
    setSpellingInput("");
    setSpellingResult(null);
    await refresh();
    const updated = await api.recordActivity({
      profileId: profile.id,
      skill: "reading",
      title: `Ôn SRS: ${activeCard.word}`,
      score: score >= 4 ? 100 : score >= 3 ? 75 : 50,
      xpEarned: score >= 4 ? 10 : 6,
      durationSeconds: 20,
    });
    onProfileUpdated(updated);
  };

  const handlePickQuiz = (option: string) => {
    if (!activeCard || quizPicked !== null) return;
    setQuizPicked(option);
  };

  const handleCheckSpelling = (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeCard || spellingResult !== null) return;
    const check = checkSpellingAnswer(activeCard.word, spellingInput);
    setSpellingResult(check.correct);
  };

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!word.trim() || !meaningVi.trim()) return;
    await api.addVocabCard({
      profileId: profile.id,
      word: word.trim(),
      phonetic: phonetic.trim() || "/.../",
      meaningVi: meaningVi.trim(),
      partOfSpeech: "vocabulary",
      exampleEn: exampleEn.trim() || `I practice the word "${word.trim()}".`,
      exampleVi: exampleVi.trim() || `Mình luyện tập từ "${word.trim()}".`,
      schoolLevel: profile.schoolLevel,
    });
    setWord("");
    setPhonetic("");
    setMeaningVi("");
    setExampleEn("");
    setExampleVi("");
    setShowAdd(false);
    await refresh();
  };

  const handleDelete = async (id: string) => {
    await api.deleteVocabCard(id);
    await refresh();
  };

  return (
    <div className="space-y-5">
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <Layers className="h-6 w-6 text-sky-600" />
              Sổ tay Từ vựng Thông minh (SM-2)
            </h2>
            <p className="text-sm text-slate-600">
              Ôn tập ngắt quãng với 3 chế độ tương tác. Đang có{" "}
              <strong className="text-sky-700">{filteredDueCards.length} thẻ cần ôn</strong> trên tổng{" "}
              <strong>{filteredAllCards.length} từ đang lọc</strong> ({cards.length} tổng cộng).
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={importingPack}
              onClick={handleImportGradePack}
              className="inline-flex items-center gap-1.5 rounded-xl border border-emerald-200 bg-emerald-50 px-3.5 py-2.5 text-xs font-bold text-emerald-800 hover:bg-emerald-100 cursor-pointer disabled:opacity-50"
            >
              📥 {importingPack ? "Đang nạp..." : `Nạp bộ từ Lớp ${targetPackGrade}`}
            </button>
            <button
              onClick={() => setShowAdd((v) => !v)}
              className={`inline-flex items-center gap-1.5 rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-4 py-2.5 text-sm font-bold text-white cursor-pointer`}
            >
              <Plus className="h-4 w-4" />
              Thêm từ mới
            </button>
          </div>
        </div>
        {importMsg && (
          <p className="mt-2 text-xs font-bold text-emerald-700">{importMsg}</p>
        )}

        <GradeTierFilter
          gradeFilter={gradeFilter}
          tierFilter={tierFilter}
          profileGrade={profile.grade}
          onChangeGrade={setGradeFilter}
          onChangeTier={setTierFilter}
        />

        {/* 3 Review Modes */}
        <div className="mt-4 flex flex-wrap gap-2">
          {(
            [
              ["flashcard", "Lật thẻ (SM-2)", RotateCw],
              ["quiz", "Nghe – Chọn nghĩa", ListChecks],
              ["spelling", "Nghe – Gõ từ", Keyboard],
            ] as const
          ).map(([id, label, Icon]) => (
            <button
              key={id}
              type="button"
              onClick={() => {
                setMode(id);
                setFlipped(false);
                setQuizPicked(null);
                setSpellingInput("");
                setSpellingResult(null);
              }}
              className={`inline-flex min-h-[40px] items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-bold transition cursor-pointer ${
                mode === id
                  ? "bg-slate-900 text-white"
                  : "border border-slate-200 bg-slate-50 text-slate-700 hover:bg-slate-100"
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              {label}
            </button>
          ))}
        </div>

        {showAdd && (
          <form onSubmit={handleAdd} className="mt-4 grid grid-cols-1 gap-3 rounded-xl bg-slate-50 p-4 sm:grid-cols-2">
            <input
              required
              value={word}
              onChange={(e) => setWord(e.target.value)}
              placeholder="Từ tiếng Anh *"
              className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
            />
            <input
              value={phonetic}
              onChange={(e) => setPhonetic(e.target.value)}
              placeholder="Phiên âm IPA (tuỳ chọn)"
              className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
            />
            <input
              required
              value={meaningVi}
              onChange={(e) => setMeaningVi(e.target.value)}
              placeholder="Nghĩa tiếng Việt *"
              className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm sm:col-span-2"
            />
            <input
              value={exampleEn}
              onChange={(e) => setExampleEn(e.target.value)}
              placeholder="Câu ví dụ tiếng Anh"
              className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
            />
            <input
              value={exampleVi}
              onChange={(e) => setExampleVi(e.target.value)}
              placeholder="Dịch ví dụ tiếng Việt"
              className="rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
            />
            <div className="sm:col-span-2 flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setShowAdd(false)}
                className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-bold text-slate-600 cursor-pointer"
              >
                Huỷ
              </button>
              <button
                type="submit"
                className="rounded-xl bg-sky-600 px-4 py-2 text-xs font-bold text-white cursor-pointer"
              >
                Lưu thẻ từ vựng
              </button>
            </div>
          </form>
        )}
      </div>

      {/* Review Area */}
      <div className={`border border-slate-200 bg-white p-5 sm:p-6 shadow-sm ${theme.cardRadius}`}>
        {activeCard ? (
          <div className="mx-auto max-w-xl space-y-5 text-center">
            <div className="flex flex-wrap items-center justify-center gap-2 text-xs font-bold uppercase text-slate-400">
              <span>Còn {filteredDueCards.length} thẻ đến hạn ôn • Lần lặp #{activeCard.repetitions}</span>
              {activeCard.grade && (
                <span className={`rounded border px-2 py-0.5 text-[10px] ${getTierMeta(activeCard.difficultyTier).badgeCls}`}>
                  Lớp {activeCard.grade} • {getTierMeta(activeCard.difficultyTier).labelVi}
                </span>
              )}
            </div>

            {mode === "flashcard" && (
              <>
                <div
                  onClick={() => setFlipped((f) => !f)}
                  className="cursor-pointer rounded-3xl border-2 border-sky-200 bg-gradient-to-br from-sky-50 via-white to-indigo-50 p-6 sm:p-8 shadow-sm transition hover:border-sky-400"
                >
                  <div className="flex items-center justify-center gap-3">
                    <h3 className="text-2xl sm:text-3xl font-extrabold text-slate-900">
                      {activeCard.word}
                    </h3>
                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        void speakEnglish(activeCard.word, defaultAccent, 0.85);
                      }}
                      className="rounded-full bg-sky-100 p-2.5 text-sky-700 hover:bg-sky-200 cursor-pointer"
                      title="Nghe phát âm"
                    >
                      <Volume2 className="h-5 w-5" />
                    </button>
                  </div>
                  <p className="mt-1 font-mono text-sm text-slate-500">
                    {activeCard.phonetic} • {activeCard.partOfSpeech}
                  </p>

                  {flipped ? (
                    <div className="mt-6 space-y-2 border-t border-sky-100 pt-5">
                      <div className="flex items-center justify-center gap-2">
                        <div className="text-xl font-bold text-emerald-700">
                          {activeCard.meaningVi}
                        </div>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            void speakText(activeCard.meaningVi, {
                              lang: "vi",
                              kidEmotionCue: profile.schoolLevel === "cap1",
                            });
                          }}
                          className="rounded-full bg-emerald-100 p-1.5 text-emerald-700 hover:bg-emerald-200 cursor-pointer"
                          title="Nghe nghĩa tiếng Việt"
                        >
                          <Volume2 className="h-4 w-4" />
                        </button>
                      </div>
                      <div className="flex items-center justify-center gap-2 text-sm font-medium text-slate-800">
                        <span>"{activeCard.exampleEn}"</span>
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            void speakEnglish(activeCard.exampleEn, defaultAccent, 0.9);
                          }}
                          className="rounded-full bg-slate-100 p-1 text-slate-700 hover:bg-slate-200 cursor-pointer"
                          title="Nghe câu ví dụ"
                        >
                          <Volume2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                      <p className="text-xs text-slate-500">{activeCard.exampleVi}</p>
                    </div>
                  ) : (
                    <div className="mt-6 inline-flex items-center gap-1.5 text-xs font-semibold text-sky-700">
                      <RotateCw className="h-3.5 w-3.5" />
                      Chạm vào thẻ để lật xem nghĩa & ví dụ
                    </div>
                  )}
                </div>

                {flipped && (
                  <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
                    <button
                      onClick={() => handleRate(1)}
                      className="min-h-[44px] rounded-xl bg-rose-100 py-2.5 text-xs font-bold text-rose-900 hover:bg-rose-200 cursor-pointer"
                    >
                      Quên rồi (1 ngày)
                    </button>
                    <button
                      onClick={() => handleRate(3)}
                      className="min-h-[44px] rounded-xl bg-amber-100 py-2.5 text-xs font-bold text-amber-900 hover:bg-amber-200 cursor-pointer"
                    >
                      Hơi khó
                    </button>
                    <button
                      onClick={() => handleRate(4)}
                      className="min-h-[44px] rounded-xl bg-sky-100 py-2.5 text-xs font-bold text-sky-900 hover:bg-sky-200 cursor-pointer"
                    >
                      Nhớ tốt
                    </button>
                    <button
                      onClick={() => handleRate(5)}
                      className="min-h-[44px] rounded-xl bg-emerald-100 py-2.5 text-xs font-bold text-emerald-900 hover:bg-emerald-200 cursor-pointer"
                    >
                      Quá dễ!
                    </button>
                  </div>
                )}
              </>
            )}

            {mode === "quiz" && (
              <div className="rounded-3xl border-2 border-indigo-200 bg-indigo-50/40 p-6 space-y-4">
                <div className="flex items-center justify-center gap-3">
                  <h3 className="text-2xl sm:text-3xl font-extrabold text-slate-900">
                    {activeCard.word}
                  </h3>
                  <button
                    type="button"
                    onClick={() => void speakEnglish(activeCard.word, defaultAccent, 0.85)}
                    className="rounded-full bg-indigo-100 p-2.5 text-indigo-700 hover:bg-indigo-200 cursor-pointer"
                  >
                    <Volume2 className="h-5 w-5" />
                  </button>
                </div>
                <p className="font-mono text-xs text-slate-500">{activeCard.phonetic}</p>
                <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 text-left">
                  {quizOptions.map((opt) => {
                    const isCorrect = opt === activeCard.meaningVi;
                    const picked = quizPicked === opt;
                    let cls = "border-slate-200 bg-white hover:bg-slate-50";
                    if (quizPicked !== null) {
                      if (isCorrect) cls = "border-emerald-500 bg-emerald-50 text-emerald-900 font-bold";
                      else if (picked) cls = "border-rose-400 bg-rose-50 text-rose-900";
                    }
                    return (
                      <button
                        key={opt}
                        type="button"
                        disabled={quizPicked !== null}
                        onClick={() => handlePickQuiz(opt)}
                        className={`min-h-[48px] rounded-2xl border px-4 py-3 text-sm cursor-pointer transition ${cls}`}
                      >
                        {opt}
                      </button>
                    );
                  })}
                </div>
                {quizPicked !== null && (
                  <button
                    type="button"
                    onClick={() => void handleRate(quizPicked === activeCard.meaningVi ? 4 : 1)}
                    className="min-h-[44px] w-full rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-bold text-white hover:bg-indigo-700 cursor-pointer"
                  >
                    {quizPicked === activeCard.meaningVi
                      ? "Chính xác (+10 XP) • Thẻ tiếp theo →"
                      : `Đáp án đúng: "${activeCard.meaningVi}" • Thẻ tiếp theo →`}
                  </button>
                )}
              </div>
            )}

            {mode === "spelling" && (
              <form
                onSubmit={handleCheckSpelling}
                className="rounded-3xl border-2 border-emerald-200 bg-emerald-50/40 p-6 space-y-4"
              >
                <div className="space-y-1">
                  <div className="text-xs font-bold uppercase text-emerald-700">
                    Nghe phát âm & gõ lại từ tiếng Anh
                  </div>
                  <div className="text-lg font-extrabold text-slate-900">
                    {activeCard.meaningVi}
                  </div>
                  <p className="text-xs text-slate-500">"{activeCard.exampleVi}"</p>
                </div>

                <div className="flex flex-wrap justify-center gap-2">
                  <button
                    type="button"
                    onClick={() => void speakEnglish(activeCard.word, defaultAccent, 0.8)}
                    className="inline-flex min-h-[44px] items-center gap-2 rounded-xl bg-emerald-600 px-4 py-2 text-xs font-bold text-white hover:bg-emerald-700 cursor-pointer"
                  >
                    <Volume2 className="h-4 w-4" /> Nghe từ chậm
                  </button>
                  <button
                    type="button"
                    onClick={() => void speakEnglish(activeCard.exampleEn, defaultAccent, 0.9)}
                    className="inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-emerald-300 bg-white px-4 py-2 text-xs font-bold text-emerald-800 hover:bg-emerald-50 cursor-pointer"
                  >
                    <Volume2 className="h-4 w-4" /> Nghe ngữ cảnh
                  </button>
                </div>

                <input
                  value={spellingInput}
                  disabled={spellingResult !== null}
                  onChange={(e) => setSpellingInput(e.target.value)}
                  placeholder="Nhập từ tiếng Anh chính xác..."
                  className="w-full rounded-xl border border-slate-300 bg-white px-4 py-3 text-center text-base font-bold text-slate-900"
                />

                {spellingResult === null ? (
                  <button
                    type="submit"
                    className="min-h-[44px] w-full rounded-xl bg-slate-900 py-2.5 text-sm font-bold text-white hover:bg-slate-800 cursor-pointer"
                  >
                    Kiểm tra chính tả
                  </button>
                ) : (
                  <div className="space-y-3">
                    <div
                      className={`flex items-center justify-center gap-2 rounded-xl p-3 text-sm font-bold ${
                        spellingResult
                          ? "bg-emerald-100 text-emerald-900"
                          : "bg-rose-100 text-rose-900"
                      }`}
                    >
                      {spellingResult ? (
                        <CheckCircle2 className="h-5 w-5" />
                      ) : (
                        <XCircle className="h-5 w-5" />
                      )}
                      <span>
                        {spellingResult
                          ? `Chuẩn xác: "${activeCard.word}"!`
                          : `Chưa đúng. Đáp án chuẩn: "${activeCard.word}"`}
                      </span>
                    </div>
                    <button
                      type="button"
                      onClick={() => void handleRate(spellingResult ? 5 : 2)}
                      className="min-h-[44px] w-full rounded-xl bg-emerald-600 py-2.5 text-sm font-bold text-white cursor-pointer"
                    >
                      Thẻ tiếp theo →
                    </button>
                  </div>
                )}
              </form>
            )}
          </div>
        ) : (
          <div className="py-8 text-center space-y-2">
            <div className="text-3xl">🎉</div>
            <h3 className="text-lg font-bold text-slate-900">
              Bạn đã hoàn thành tất cả từ đến hạn ôn hôm nay!
            </h3>
            <p className="text-sm text-slate-500">
              Hãy vào phòng Đọc hiểu để bấm lưu thêm từ mới hoặc thêm từ vựng riêng ở nút phía trên.
            </p>
          </div>
        )}
      </div>

      {/* All Vocabulary Bank */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <h3 className="text-base font-bold text-slate-900">
          Kho từ vựng của {profile.name} ({cards.length} từ)
        </h3>
        <div className="mt-3 grid grid-cols-1 gap-2.5 md:grid-cols-2 xl:grid-cols-3">
          {cards.map((c) => (
            <div
              key={c.id}
              className="flex items-start justify-between gap-2 rounded-xl border border-slate-200 bg-slate-50/70 p-3"
            >
              <div>
                <div className="flex items-center gap-2">
                  <span className="font-bold text-slate-900">{c.word}</span>
                  <button
                    onClick={() => void speakEnglish(c.word, defaultAccent, 0.85)}
                    className="text-sky-600 hover:text-sky-800 cursor-pointer"
                    title="Nghe từ"
                  >
                    <Volume2 className="h-3.5 w-3.5" />
                  </button>
                </div>
                <div className="text-xs text-slate-500">{c.phonetic}</div>
                <div className="mt-1 text-sm font-medium text-emerald-800">
                  {c.meaningVi}
                </div>
                <div className="mt-1 text-[11px] text-slate-400">
                  Lặp: {c.repetitions} lần • Chu kỳ: {c.intervalDays} ngày
                </div>
              </div>
              <button
                onClick={() => handleDelete(c.id)}
                className="text-slate-400 hover:text-rose-600 cursor-pointer"
                title="Xóa thẻ"
              >
                <Trash2 className="h-4 w-4" />
              </button>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

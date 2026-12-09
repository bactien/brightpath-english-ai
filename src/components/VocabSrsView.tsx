import { useEffect, useState } from "react";
import { Layers, Plus, RotateCw, Trash2, Volume2 } from "lucide-react";
import { api } from "../services/api";
import { speakEnglish } from "../services/audio";
import { LEVEL_THEMES } from "../theme";
import type { StudentProfile, VocabCard } from "../types";

interface VocabSrsViewProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: (p: StudentProfile) => void;
}

export function VocabSrsView({
  profile,
  defaultAccent,
  onProfileUpdated,
}: VocabSrsViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [cards, setCards] = useState<VocabCard[]>([]);
  const [dueCards, setDueCards] = useState<VocabCard[]>([]);
  const [flipped, setFlipped] = useState(false);

  const [word, setWord] = useState("");
  const [phonetic, setPhonetic] = useState("");
  const [meaningVi, setMeaningVi] = useState("");
  const [exampleEn, setExampleEn] = useState("");
  const [exampleVi, setExampleVi] = useState("");
  const [showAdd, setShowAdd] = useState(false);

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
  }, [profile.id]);

  const activeCard = dueCards[0];

  const handleRate = async (score: number) => {
    if (!activeCard) return;
    await api.reviewVocabCard(activeCard.id, score);
    setFlipped(false);
    await refresh();
    const updated = await api.recordActivity({
      profileId: profile.id,
      skill: "reading",
      title: `Ôn SRS: ${activeCard.word}`,
      score: score >= 4 ? 100 : 75,
      xpEarned: 8,
      durationSeconds: 20,
    });
    onProfileUpdated(updated);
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
              Sổ tay Từ vựng Thông minh (SM-2 Spaced Repetition)
            </h2>
            <p className="text-sm text-slate-600">
              Ôn tập ngắt quãng đúng thời điểm vàng trước khi quên. Đang có{" "}
              <strong className="text-sky-700">{dueCards.length} thẻ cần ôn</strong> trên tổng{" "}
              <strong>{cards.length} từ</strong>.
            </p>
          </div>
          <button
            onClick={() => setShowAdd((v) => !v)}
            className={`inline-flex items-center gap-1.5 rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-4 py-2 text-sm font-bold text-white cursor-pointer`}
          >
            <Plus className="h-4 w-4" />
            Thêm từ mới
          </button>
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

      {/* Flashcard Review Area */}
      <div className={`border border-slate-200 bg-white p-6 shadow-sm ${theme.cardRadius}`}>
        {activeCard ? (
          <div className="mx-auto max-w-xl space-y-5 text-center">
            <div className="text-xs font-bold uppercase text-slate-400">
              Còn {dueCards.length} thẻ đến hạn ôn • Lần lặp #{activeCard.repetitions}
            </div>

            <div
              onClick={() => setFlipped((f) => !f)}
              className="cursor-pointer rounded-3xl border-2 border-sky-200 bg-gradient-to-br from-sky-50 via-white to-indigo-50 p-8 shadow-sm transition hover:border-sky-400"
            >
              <div className="flex items-center justify-center gap-3">
                <h3 className="text-3xl font-extrabold text-slate-900">
                  {activeCard.word}
                </h3>
                <button
                  type="button"
                  onClick={(e) => {
                    e.stopPropagation();
                    speakEnglish(activeCard.word, defaultAccent, 0.85);
                  }}
                  className="rounded-full bg-sky-100 p-2 text-sky-700 hover:bg-sky-200 cursor-pointer"
                >
                  <Volume2 className="h-5 w-5" />
                </button>
              </div>
              <p className="mt-1 font-mono text-sm text-slate-500">
                {activeCard.phonetic} • {activeCard.partOfSpeech}
              </p>

              {flipped ? (
                <div className="mt-6 space-y-2 border-t border-sky-100 pt-5">
                  <div className="text-xl font-bold text-emerald-700">
                    {activeCard.meaningVi}
                  </div>
                  <p className="text-sm font-medium text-slate-800">
                    "{activeCard.exampleEn}"
                  </p>
                  <p className="text-xs text-slate-500">{activeCard.exampleVi}</p>
                </div>
              ) : (
                <div className="mt-6 inline-flex items-center gap-1.5 text-xs font-semibold text-sky-700">
                  <RotateCw className="h-3.5 w-3.5" />
                  Bấm vào thẻ để lật xem nghĩa & ví dụ
                </div>
              )}
            </div>

            {flipped && (
              <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-4">
                <button
                  onClick={() => handleRate(1)}
                  className="rounded-xl bg-rose-100 py-2.5 text-xs font-bold text-rose-900 hover:bg-rose-200 cursor-pointer"
                >
                  Quên rồi (1 ngày)
                </button>
                <button
                  onClick={() => handleRate(3)}
                  className="rounded-xl bg-amber-100 py-2.5 text-xs font-bold text-amber-900 hover:bg-amber-200 cursor-pointer"
                >
                  Hơi khó
                </button>
                <button
                  onClick={() => handleRate(4)}
                  className="rounded-xl bg-sky-100 py-2.5 text-xs font-bold text-sky-900 hover:bg-sky-200 cursor-pointer"
                >
                  Nhớ tốt
                </button>
                <button
                  onClick={() => handleRate(5)}
                  className="rounded-xl bg-emerald-100 py-2.5 text-xs font-bold text-emerald-900 hover:bg-emerald-200 cursor-pointer"
                >
                  Quá dễ!
                </button>
              </div>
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
                    onClick={() => speakEnglish(c.word, defaultAccent, 0.85)}
                    className="text-sky-600 hover:text-sky-800 cursor-pointer"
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


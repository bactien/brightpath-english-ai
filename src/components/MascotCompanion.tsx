import { useState } from "react";
import { Sparkles } from "lucide-react";
import type { SchoolLevel } from "../types";

export interface MascotAccessoryOption {
  id: string;
  labelVi: string;
  emoji: string;
  requiredXp: number;
  requiredStreak?: number;
}

export const MASCOT_ACCESSORIES: MascotAccessoryOption[] = [
  { id: "none", labelVi: "Mặc định", emoji: "🦉", requiredXp: 0 },
  { id: "explorer_scarf", labelVi: "Khăn Thám Hiểm", emoji: "🧣", requiredXp: 50 },
  { id: "dj_headphones", labelVi: "Tai Nghe Siêu Nhạy", emoji: "🎧", requiredXp: 150 },
  { id: "grad_cap", labelVi: "Mũ Cử Nhân Nhí", emoji: "🎓", requiredXp: 250 },
  { id: "astro_helmet", labelVi: "Mũ Phi Hành Gia", emoji: "🚀", requiredXp: 450 },
  { id: "gold_crown", labelVi: "Vương Miện Ngôi Sao", emoji: "👑", requiredXp: 600, requiredStreak: 3 },
];

interface MascotCompanionProps {
  schoolLevel: SchoolLevel;
  studentName: string;
  streakDays: number;
  xp: number;
  mood?: "happy" | "cheering" | "celebrating";
  accessory?: string;
  onOpenWardrobe?: () => void;
}

const QUOTES_BY_LEVEL: Record<SchoolLevel, string[]> = {
  cap1: [
    "Mỗi ngày 10 phút nghe và nói cùng Bibo, con sẽ tự tin bất ngờ!",
    "Sai một chút không sao cả, nghe lại 0.75x rồi thử lại nhé!",
    "Chơi Mini-Games để sưu tầm thêm thật nhiều sao vàng và mở khóa phụ kiện!",
  ],
  cap2: [
    "Luyện đều chuỗi ngày học sẽ giúp phản xạ nói bật ra tự nhiên!",
    "Đừng ngại thử chế độ Giao tiếp AI Rảnh tay để nói như bạn bè quốc tế.",
    "Hoàn thành Thử thách Tốt nghiệp từng Chặng để tích XP mở khóa đồ cho Nova!",
  ],
  cap3: [
    "Kết hợp đọc hiểu suy luận và viết Paraphrasing giúp bứt phá band điểm B2+.",
    "Theo dõi biểu đồ xu hướng mỗi tuần để tập trung đúng kỹ năng cần cải thiện.",
    "Ôn lại Sổ tay Lỗi & SRS 5 phút mỗi ngày để giữ vững độ chính xác học thuật.",
  ],
};

export function MascotCompanion({
  schoolLevel,
  studentName,
  streakDays,
  xp,
  mood = "happy",
  accessory = "none",
  onOpenWardrobe,
}: MascotCompanionProps) {
  const quotes = QUOTES_BY_LEVEL[schoolLevel] ?? QUOTES_BY_LEVEL.cap1;
  const [quoteIdx, setQuoteIdx] = useState(0);

  const companionName =
    schoolLevel === "cap1" ? "Bibo Cú Nhí" : schoolLevel === "cap2" ? "Nova Coach" : "Atlas Mentor";

  const statusText =
    streakDays >= 5
      ? `Tuyệt đỉnh! ${studentName} đã giữ chuỗi ${streakDays} ngày học liên tiếp!`
      : xp >= 200
        ? `${studentName} đã cán mốc ${xp} XP — phong độ rất ấn tượng!`
        : quotes[quoteIdx % quotes.length];

  return (
    <div className="flex w-full items-center gap-2 rounded-2xl border border-white/30 bg-white/15 px-3 py-2 text-white backdrop-blur-sm">
      <button
        type="button"
        onClick={() => setQuoteIdx((i) => (i + 1) % quotes.length)}
        title="Chạm để đổi lời nhắn động viên"
        className="group flex min-w-0 flex-1 items-center gap-3 text-left cursor-pointer"
      >
        <div
          className={`flex h-12 w-12 shrink-0 items-center justify-center rounded-2xl bg-white/95 shadow-sm transition-transform group-hover:scale-105 ${
            mood === "celebrating" ? "animate-bounce" : ""
          }`}
        >
          <svg viewBox="0 0 64 64" className="h-10 w-10" aria-hidden="true">
            <defs>
              <linearGradient id="owlGrad" x1="0" y1="0" x2="1" y2="1">
                <stop
                  offset="0%"
                  stopColor={schoolLevel === "cap1" ? "#f59e0b" : schoolLevel === "cap2" ? "#4f46e5" : "#059669"}
                />
                <stop
                  offset="100%"
                  stopColor={schoolLevel === "cap1" ? "#ec4899" : schoolLevel === "cap2" ? "#0ea5e9" : "#0f766e"}
                />
              </linearGradient>
            </defs>
            {accessory === "astro_helmet" && (
              <circle cx="32" cy="34" r="28" fill="rgba(186, 230, 253, 0.45)" stroke="#38bdf8" strokeWidth="2.2" />
            )}
            <ellipse cx="32" cy="36" rx="22" ry="20" fill="url(#owlGrad)" />
            <path d="M16 20l6 8-10 3zM48 20l-6 8 10 3z" fill="url(#owlGrad)" />
            <circle cx="24" cy="31" r="7.5" fill="#ffffff" />
            <circle cx="40" cy="31" r="7.5" fill="#ffffff" />
            {mood === "celebrating" ? (
              <>
                <path d="M20 31q4-4 8 0" stroke="#0f172a" strokeWidth="2.4" fill="none" strokeLinecap="round" />
                <path d="M36 31q4-4 8 0" stroke="#0f172a" strokeWidth="2.4" fill="none" strokeLinecap="round" />
              </>
            ) : (
              <>
                <circle cx="24.5" cy="31" r="3.4" fill="#0f172a" />
                <circle cx="39.5" cy="31" r="3.4" fill="#0f172a" />
                <circle cx="25.8" cy="29.6" r="1.2" fill="#ffffff" />
                <circle cx="40.8" cy="29.6" r="1.2" fill="#ffffff" />
              </>
            )}
            <polygon points="32,35 28,40 36,40" fill="#fbbf24" />
            <ellipse cx="32" cy="48" rx="10" ry="6" fill="#fef3c7" opacity="0.9" />

            {/* Accessories */}
            {accessory === "explorer_scarf" && (
              <path d="M16 42q16 6 32 0l-3 5q-13 5-26 0z" fill="#ef4444" />
            )}
            {accessory === "dj_headphones" && (
              <>
                <path d="M10 31c0-13 44-13 44 0" fill="none" stroke="#1e293b" strokeWidth="3.5" strokeLinecap="round" />
                <rect x="7" y="26" width="6" height="12" rx="3" fill="#0ea5e9" />
                <rect x="51" y="26" width="6" height="12" rx="3" fill="#0ea5e9" />
              </>
            )}
            {accessory === "grad_cap" && (
              <>
                <polygon points="32,6 12,14 32,21 52,14" fill="#1e293b" />
                <rect x="21" y="15" width="22" height="5" rx="1.5" fill="#334155" />
                <line x1="48" y1="15" x2="48" y2="23" stroke="#fbbf24" strokeWidth="2" />
              </>
            )}
            {accessory === "gold_crown" && (
              <polygon points="20,18 22,8 28,14 32,6 36,14 42,8 44,18" fill="#fbbf24" stroke="#d97706" strokeWidth="1.2" />
            )}
          </svg>
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1.5 text-[11px] font-bold uppercase tracking-wide text-amber-200">
            <Sparkles className="h-3.5 w-3.5" />
            <span>{companionName} nhắn nhủ:</span>
          </div>
          <p className="mt-0.5 text-xs font-medium leading-snug text-white/95 line-clamp-2">
            {statusText}
          </p>
        </div>
      </button>

      {onOpenWardrobe && (
        <button
          type="button"
          onClick={onOpenWardrobe}
          className="shrink-0 rounded-xl bg-white/20 px-2.5 py-1.5 text-[11px] font-bold text-white hover:bg-white/30 cursor-pointer"
        >
          🎨 Đồ Mascot
        </button>
      )}
    </div>
  );
}

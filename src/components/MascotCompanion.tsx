import { useState } from "react";
import { Sparkles } from "lucide-react";
import type { SchoolLevel } from "../types";

interface MascotCompanionProps {
  schoolLevel: SchoolLevel;
  studentName: string;
  streakDays: number;
  xp: number;
  mood?: "happy" | "cheering" | "celebrating";
}

const QUOTES_BY_LEVEL: Record<SchoolLevel, string[]> = {
  cap1: [
    "Mỗi ngày 10 phút nghe và nói cùng Bibo, con sẽ tự tin bất ngờ!",
    "Sai một chút không sao cả, nghe lại 0.75x rồi thử lại nhé!",
    "Hôm nay sưu tầm thêm thật nhiều sao vàng và thẻ từ vựng nào!",
  ],
  cap2: [
    "Luyện đều chuỗi ngày học sẽ giúp phản xạ nói bật ra tự nhiên!",
    "Đừng ngại thử chế độ Giao tiếp AI Rảnh tay để nói như bạn bè quốc tế.",
    "Hoàn thành đủ các chặng trong Lộ trình để mở khóa toàn bộ huy hiệu!",
  ],
  cap3: [
    "Kết hợp đọc hiểu suy luận và viết Paraphrasing giúp bứt phá band điểm B2+.",
    "Theo dõi biểu đồ Radar mỗi tuần để tập trung đúng kỹ năng cần cải thiện.",
    "Duy trì thói quen ôn SRS 5 phút mỗi ngày để giữ vốn từ vựng học thuật.",
  ],
};

export function MascotCompanion({
  schoolLevel,
  studentName,
  streakDays,
  xp,
  mood = "happy",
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
    <button
      type="button"
      onClick={() => setQuoteIdx((i) => (i + 1) % quotes.length)}
      title="Chạm để đổi lời nhắn động viên"
      className="group flex w-full items-center gap-3 rounded-2xl border border-white/30 bg-white/15 px-3.5 py-2.5 text-left text-white backdrop-blur-sm transition hover:bg-white/25 cursor-pointer"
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
  );
}


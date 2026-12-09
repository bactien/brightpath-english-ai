import type { SchoolLevel } from "./types";

export interface LevelTheme {
  label: string;
  subtitle: string;
  badgeColor: string;
  heroGradient: string;
  accentBg: string;
  accentBgHover: string;
  accentText: string;
  accentBorder: string;
  cardRadius: string;
  fontScale: string;
  pageBg: string;
  defaultSpeechRate: number;
}

export const LEVEL_THEMES: Record<SchoolLevel, LevelTheme> = {
  cap1: {
    label: "Cấp 1 • Tiểu học (Lớp 1–5)",
    subtitle: "Vui học Phonics, từ vựng hình ảnh & giao tiếp thân thiện",
    badgeColor: "bg-amber-100 text-amber-800 border-amber-300",
    heroGradient: "from-amber-400 via-orange-400 to-rose-400",
    accentBg: "bg-sky-500",
    accentBgHover: "hover:bg-sky-600",
    accentText: "text-sky-600",
    accentBorder: "border-sky-200",
    cardRadius: "rounded-3xl",
    fontScale: "text-[16px]",
    pageBg: "bg-gradient-to-br from-amber-50/70 via-sky-50/50 to-rose-50/50",
    defaultSpeechRate: 0.85,
  },
  cap2: {
    label: "Cấp 2 • THCS (Lớp 6–9)",
    subtitle: "Bứt phá ngữ pháp nền tảng, đọc hiểu & phản xạ tình huống",
    badgeColor: "bg-indigo-100 text-indigo-800 border-indigo-300",
    heroGradient: "from-indigo-600 via-blue-600 to-teal-500",
    accentBg: "bg-indigo-600",
    accentBgHover: "hover:bg-indigo-700",
    accentText: "text-indigo-600",
    accentBorder: "border-indigo-200",
    cardRadius: "rounded-2xl",
    fontScale: "text-[15px]",
    pageBg: "bg-gradient-to-br from-slate-50 via-indigo-50/40 to-teal-50/40",
    defaultSpeechRate: 1.0,
  },
  cap3: {
    label: "Cấp 3 • THPT (Lớp 10–12)",
    subtitle: "Tập trung học thuật, viết luận chuẩn rubric & giao tiếp B1–B2",
    badgeColor: "bg-emerald-100 text-emerald-900 border-emerald-300",
    heroGradient: "from-slate-800 via-slate-700 to-emerald-700",
    accentBg: "bg-emerald-600",
    accentBgHover: "hover:bg-emerald-700",
    accentText: "text-emerald-700",
    accentBorder: "border-slate-200",
    cardRadius: "rounded-xl",
    fontScale: "text-[14.5px]",
    pageBg: "bg-slate-50",
    defaultSpeechRate: 1.05,
  },
};

export function inferSchoolLevelFromGrade(grade: number): {
  schoolLevel: SchoolLevel;
  defaultCefr: string;
} {
  if (grade <= 5) {
    return { schoolLevel: "cap1", defaultCefr: grade <= 2 ? "Pre-A1" : "A1" };
  }
  if (grade <= 9) {
    return { schoolLevel: "cap2", defaultCefr: grade <= 7 ? "A2" : "A2/B1" };
  }
  return { schoolLevel: "cap3", defaultCefr: grade <= 10 ? "B1" : "B2" };
}


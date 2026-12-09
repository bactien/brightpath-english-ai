import {
  Award,
  BookOpen,
  Compass,
  Flame,
  Headphones,
  Layers,
  MessageCircle,
  Mic,
  PenTool,
  Sparkles,
  Target,
  Timer,
} from "lucide-react";
import { LEVEL_THEMES } from "../theme";
import type { ProgressOverview, StudentProfile } from "../types";

export type ActiveTab =
  | "dashboard"
  | "placement"
  | "listening"
  | "speaking"
  | "reading"
  | "writing"
  | "roleplay"
  | "vocab"
  | "settings";

interface DashboardViewProps {
  profile: StudentProfile;
  overview: ProgressOverview | null;
  aiProvider: string;
  onNavigate: (tab: ActiveTab) => void;
}

const SKILL_META: Array<{
  key: string;
  tab: ActiveTab;
  name: string;
  desc: string;
  icon: typeof Headphones;
  color: string;
}> = [
  {
    key: "listening",
    tab: "listening",
    name: "Nghe (Listening)",
    desc: "TTS Anh-Mỹ/Anh-Anh, điền từ & chép chính tả",
    icon: Headphones,
    color: "bg-sky-500",
  },
  {
    key: "speaking",
    tab: "speaking",
    name: "Nói & Phát âm",
    desc: "Ghi âm sóng âm, Shadowing & sửa lỗi âm cuối",
    icon: Mic,
    color: "bg-rose-500",
  },
  {
    key: "reading",
    tab: "reading",
    name: "Đọc hiểu (Reading)",
    desc: "Bấm tra từ tại chỗ, lưu SRS & AI giải thích",
    icon: BookOpen,
    color: "bg-emerald-500",
  },
  {
    key: "writing",
    tab: "writing",
    name: "Viết (Writing)",
    desc: "Chấm câu/đoạn/luận theo rubric & nâng cấp từ",
    icon: PenTool,
    color: "bg-amber-500",
  },
  {
    key: "roleplay",
    tab: "roleplay",
    name: "Giao tiếp AI",
    desc: "Nhập vai hội thoại an toàn có gợi ý trả lời",
    icon: MessageCircle,
    color: "bg-violet-500",
  },
];

export function DashboardView({
  profile,
  overview,
  aiProvider,
  onNavigate,
}: DashboardViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;

  const getSkillStat = (key: string) =>
    overview?.skillStats.find((s) => s.skill === key) ?? {
      skill: key,
      completedCount: 0,
      averageScore: 0,
    };

  return (
    <div className="space-y-6">
      {/* Hero Banner */}
      <div
        className={`bg-gradient-to-r ${theme.heroGradient} ${theme.cardRadius} p-6 text-white shadow-lg`}
      >
        <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
          <div className="space-y-2">
            <div className="inline-flex items-center gap-2 rounded-full bg-white/20 px-3 py-1 text-xs font-semibold backdrop-blur-sm">
              <Sparkles className="h-3.5 w-3.5" />
              <span>{theme.label}</span>
              <span>•</span>
              <span>Trình độ {profile.cefrLevel}</span>
            </div>
            <h1 className="text-2xl font-bold md:text-3xl">
              Xin chào {profile.avatar} {profile.name}!
            </h1>
            <p className="max-w-2xl text-sm text-white/90 md:text-base">
              {theme.subtitle}. Động cơ AI hiện tại:{" "}
              <span className="font-semibold uppercase underline decoration-white/50">
                {aiProvider === "offline" ? "Offline Curriculum" : aiProvider}
              </span>
              .
            </p>
          </div>

          <div className="flex flex-wrap gap-2.5">
            <button
              onClick={() => onNavigate("placement")}
              className="inline-flex items-center gap-2 rounded-xl bg-white/20 px-4 py-2.5 text-sm font-semibold text-white backdrop-blur-sm transition hover:bg-white/30 cursor-pointer"
            >
              <Compass className="h-4 w-4" />
              Kiểm tra xếp lớp
            </button>
            <button
              onClick={() => onNavigate("roleplay")}
              className="inline-flex items-center gap-2 rounded-xl bg-white px-4 py-2.5 text-sm font-bold text-slate-900 shadow-sm transition hover:bg-slate-100 cursor-pointer"
            >
              <MessageCircle className="h-4 w-4 text-violet-600" />
              Luyện nói với Gia sư AI
            </button>
          </div>
        </div>
      </div>

      {/* Top Metrics */}
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <div className={`border border-slate-200 bg-white p-4 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              Điểm kinh nghiệm
            </span>
            <Award className="h-5 w-5 text-amber-500" />
          </div>
          <div className="mt-2 text-2xl font-extrabold text-slate-900">
            {overview?.profile.xp ?? profile.xp} XP
          </div>
          <p className="mt-1 text-xs text-slate-500">
            Lớp {profile.grade} • Mục tiêu {profile.dailyGoalMinutes} phút/ngày
          </p>
        </div>

        <div className={`border border-slate-200 bg-white p-4 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              Chuỗi ngày học
            </span>
            <Flame className="h-5 w-5 text-orange-500" />
          </div>
          <div className="mt-2 text-2xl font-extrabold text-slate-900">
            {overview?.profile.streakDays ?? profile.streakDays} ngày
          </div>
          <p className="mt-1 text-xs text-slate-500">
            Học đều mỗi ngày giúp nhớ lâu hơn 3 lần
          </p>
        </div>

        <div className={`border border-slate-200 bg-white p-4 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              Từ vựng SRS
            </span>
            <Layers className="h-5 w-5 text-sky-500" />
          </div>
          <div className="mt-2 text-2xl font-extrabold text-slate-900">
            {overview?.masteredVocab ?? 0} / {overview?.totalVocab ?? 0}
          </div>
          <button
            onClick={() => onNavigate("vocab")}
            className="mt-1 text-xs font-semibold text-sky-600 hover:underline cursor-pointer"
          >
            {overview?.dueVocab ?? 0} từ đến hạn ôn hôm nay →
          </button>
        </div>

        <div className={`border border-slate-200 bg-white p-4 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wide text-slate-500">
              Tổng thời gian luyện
            </span>
            <Timer className="h-5 w-5 text-emerald-500" />
          </div>
          <div className="mt-2 text-2xl font-extrabold text-slate-900">
            {overview?.totalMinutes ?? 0} phút
          </div>
          <p className="mt-1 text-xs text-slate-500">
            {overview?.recentLogs.length ?? 0} hoạt động gần đây
          </p>
        </div>
      </div>

      {/* 5 Skill Cards */}
      <div>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="flex items-center gap-2 text-lg font-bold text-slate-900">
            <Target className="h-5 w-5 text-indigo-600" />
            5 Kỹ năng học tập tích hợp AI
          </h2>
        </div>
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {SKILL_META.map((sk) => {
            const Icon = sk.icon;
            const stat = getSkillStat(sk.key);
            return (
              <div
                key={sk.key}
                className={`group flex flex-col justify-between border border-slate-200 bg-white p-5 shadow-sm transition hover:-translate-y-0.5 hover:shadow-md ${theme.cardRadius}`}
              >
                <div>
                  <div className="flex items-start justify-between gap-3">
                    <div
                      className={`flex h-11 w-11 items-center justify-center rounded-xl ${sk.color} text-white shadow-sm`}
                    >
                      <Icon className="h-5 w-5" />
                    </div>
                    <span className="rounded-full bg-slate-100 px-2.5 py-1 text-xs font-semibold text-slate-600">
                      {stat.completedCount} bài đã học
                    </span>
                  </div>
                  <h3 className="mt-3 text-base font-bold text-slate-900">
                    {sk.name}
                  </h3>
                  <p className="mt-1 text-sm text-slate-600">{sk.desc}</p>
                </div>

                <div className="mt-4 space-y-2">
                  <div className="flex items-center justify-between text-xs font-medium text-slate-500">
                    <span>Điểm trung bình</span>
                    <span className="font-bold text-slate-800">
                      {stat.averageScore > 0 ? `${stat.averageScore}/100` : "Chưa có"}
                    </span>
                  </div>
                  <div className="h-2 w-full overflow-hidden rounded-full bg-slate-100">
                    <div
                      className={`h-full ${sk.color} transition-all`}
                      style={{ width: `${Math.min(100, stat.averageScore)}%` }}
                    />
                  </div>
                  <button
                    onClick={() => onNavigate(sk.tab)}
                    className={`mt-2 w-full rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-4 py-2 text-sm font-semibold text-white transition cursor-pointer`}
                  >
                    Vào luyện ngay
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Badges + Recent Logs */}
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
          <h3 className="text-base font-bold text-slate-900">Huy hiệu đạt được</h3>
          <div className="mt-3 flex flex-wrap gap-2">
            {(overview?.badges ?? ["🌱 Tân binh sẵn sàng bứt phá"]).map((b) => (
              <span
                key={b}
                className="rounded-xl border border-amber-200 bg-amber-50 px-3 py-1.5 text-sm font-semibold text-amber-900"
              >
                {b}
              </span>
            ))}
          </div>
        </div>

        <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
          <h3 className="text-base font-bold text-slate-900">Hoạt động gần đây</h3>
          {overview && overview.recentLogs.length > 0 ? (
            <ul className="mt-3 space-y-2">
              {overview.recentLogs.slice(0, 5).map((log) => (
                <li
                  key={log.id}
                  className="flex items-center justify-between rounded-xl bg-slate-50 px-3 py-2 text-sm"
                >
                  <div>
                    <span className="font-semibold text-slate-800">{log.title}</span>
                    <span className="ml-2 rounded bg-slate-200 px-1.5 py-0.5 text-[11px] uppercase text-slate-600">
                      {log.skill}
                    </span>
                  </div>
                  <div className="text-xs font-bold text-emerald-700">
                    {log.score}/100 (+{log.xpEarned} XP)
                  </div>
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-3 text-sm text-slate-500">
              Chưa có bài học nào hoàn thành. Hãy chọn một kỹ năng ở trên để bắt đầu!
            </p>
          )}
        </div>
      </div>
    </div>
  );
}


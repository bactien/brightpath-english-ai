import { useEffect, useState } from "react";
import {
  Award,
  BookOpen,
  CheckCircle2,
  Compass,
  Flame,
  Gamepad2,
  GraduationCap,
  Headphones,
  Layers,
  Lock,
  Map as MapIcon,
  MessageCircle,
  Mic,
  PenTool,
  Radar,
  Sparkles,
  Target,
  Timer,
  TrendingUp,
  X,
} from "lucide-react";
import { api } from "../services/api";
import { playCelebrationChime, playClickPop } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { CompetencyReport, MascotProfileConfig, ProgressOverview, StudentProfile } from "../types";
import { MASCOT_ACCESSORIES, MascotCompanion } from "./MascotCompanion";

export type ActiveTab =
  | "dashboard"
  | "path"
  | "grammar"
  | "tutor"
  | "games"
  | "assessment"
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
  competency: CompetencyReport | null;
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
  competency,
  aiProvider,
  onNavigate,
}: DashboardViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [mascotCfg, setMascotCfg] = useState<MascotProfileConfig | null>(null);
  const [wardrobeOpen, setWardrobeOpen] = useState(false);

  useEffect(() => {
    api.getMascotConfig(profile.id).then(setMascotCfg).catch(console.error);
  }, [profile.id]);

  const currentXp = overview?.profile.xp ?? profile.xp;
  const currentStreak = overview?.profile.streakDays ?? profile.streakDays;

  const isAccessoryUnlocked = (reqXp: number, reqStreak?: number) =>
    currentXp >= reqXp && currentStreak >= (reqStreak ?? 0);

  const handleEquipAccessory = async (accId: string) => {
    const unlockedSet = new Set(mascotCfg?.unlockedAccessories ?? ["none"]);
    MASCOT_ACCESSORIES.forEach((a) => {
      if (isAccessoryUnlocked(a.requiredXp, a.requiredStreak)) {
        unlockedSet.add(a.id);
      }
    });
    unlockedSet.add(accId);
    const saved = await api.saveMascotConfig({
      profileId: profile.id,
      equippedAccessory: accId,
      unlockedAccessories: Array.from(unlockedSet),
      themeAccent: mascotCfg?.themeAccent ?? "default",
    });
    setMascotCfg(saved);
    playCelebrationChime();
  };

  const getSkillStat = (key: string) =>
    overview?.skillStats.find((s) => s.skill === key) ?? {
      skill: key,
      completedCount: 0,
      averageScore: 0,
    };

  const recommendedSkill = (() => {
    if ((overview?.dueVocab ?? 0) >= 6) {
      return {
        tab: "vocab" as ActiveTab,
        title: `Ôn tập ${overview?.dueVocab} thẻ Từ vựng SRS đến hạn`,
        reason: "Hệ thống SM-2 gợi ý ôn ngay hôm nay để giữ trí nhớ dài hạn.",
      };
    }
    const sorted = [...SKILL_META].sort((a, b) => {
      const sa = getSkillStat(a.key);
      const sb = getSkillStat(b.key);
      if (sa.completedCount !== sb.completedCount) {
        return sa.completedCount - sb.completedCount;
      }
      return sa.averageScore - sb.averageScore;
    });
    const pick = sorted[0];
    return {
      tab: pick.tab,
      title: `Bài học đề xuất tiếp theo: ${pick.name}`,
      reason:
        getSkillStat(pick.key).completedCount === 0
          ? "Kỹ năng này bạn chưa thực hành bài nào — thử 1 bài để mở khóa điểm XP!"
          : `Điểm trung bình hiện tại ${getSkillStat(pick.key).averageScore}/100 — luyện thêm để bứt phá.`,
    };
  })();

  const dailyPoints = overview?.dailyActivity ?? [];
  const maxDailyXp = Math.max(20, ...dailyPoints.map((d) => d.xp));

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

          <div className="flex flex-col gap-2.5 sm:items-end max-w-md w-full">
            <MascotCompanion
              schoolLevel={profile.schoolLevel}
              studentName={profile.name}
              streakDays={currentStreak}
              xp={currentXp}
              mood={(competency?.dailyQuests.filter((q) => q.completed).length ?? 0) >= 2 ? "celebrating" : "happy"}
              accessory={mascotCfg?.equippedAccessory ?? "none"}
              onOpenWardrobe={() => {
                playClickPop();
                setWardrobeOpen(true);
              }}
            />
            <div className="flex flex-wrap gap-2">
              <button
                onClick={() => onNavigate("path")}
                className="inline-flex items-center gap-1.5 rounded-xl bg-white px-3.5 py-2 text-xs font-extrabold text-slate-900 shadow-sm transition hover:bg-slate-100 cursor-pointer"
              >
                <MapIcon className="h-4 w-4 text-sky-600" />
                Lộ trình học
              </button>
              <button
                onClick={() => onNavigate("tutor")}
                className="inline-flex items-center gap-1.5 rounded-xl bg-emerald-300 px-3.5 py-2 text-xs font-extrabold text-slate-950 shadow-sm transition hover:bg-emerald-200 cursor-pointer"
              >
                <GraduationCap className="h-4 w-4 text-emerald-900" />
                Gia sư 1-kèm-1
              </button>
              <button
                onClick={() => onNavigate("games")}
                className="inline-flex items-center gap-1.5 rounded-xl bg-amber-300 px-3.5 py-2 text-xs font-extrabold text-slate-950 shadow-sm transition hover:bg-amber-200 cursor-pointer"
              >
                <Gamepad2 className="h-4 w-4 text-violet-700" />
                Mini-Games
              </button>
              <button
                onClick={() => onNavigate("assessment")}
                className="inline-flex items-center gap-1.5 rounded-xl bg-white/20 px-3.5 py-2 text-xs font-bold text-white backdrop-blur-sm transition hover:bg-white/30 cursor-pointer"
              >
                <Radar className="h-4 w-4" />
                Năng lực ({competency?.overallScore ?? 0}%)
              </button>
              <button
                onClick={() => onNavigate("placement")}
                className="inline-flex items-center gap-1.5 rounded-xl bg-white/20 px-3.5 py-2 text-xs font-bold text-white backdrop-blur-sm transition hover:bg-white/30 cursor-pointer"
              >
                <Compass className="h-4 w-4" />
                Xếp lớp
              </button>
            </div>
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

      {/* Daily Quests Strip */}
      {competency && competency.dailyQuests.length > 0 && (
        <div className={`border border-amber-200 bg-gradient-to-r from-amber-50/80 via-white to-emerald-50/70 p-5 shadow-sm ${theme.cardRadius}`}>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="flex items-center gap-2 text-base font-extrabold text-slate-900">
              <Sparkles className="h-5 w-5 text-amber-500" />
              Nhiệm vụ Hôm nay ({competency.dailyQuests.filter((q) => q.completed).length}/{competency.dailyQuests.length} hoàn thành)
            </h2>
            <span className="text-xs font-bold text-emerald-700">
              Hoàn thành hết nhận thưởng XP & giữ chuỗi ngày học!
            </span>
          </div>
          <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-3">
            {competency.dailyQuests.map((q) => {
              const targetTab = (q.targetTab === "path" || q.targetTab === "vocab" || q.targetTab === "roleplay" ? q.targetTab : "path") as ActiveTab;
              return (
                <button
                  key={q.id}
                  type="button"
                  onClick={() => onNavigate(targetTab)}
                  className={`flex flex-col justify-between rounded-2xl border p-3.5 text-left transition cursor-pointer ${
                    q.completed
                      ? "border-emerald-300 bg-emerald-50/80"
                      : "border-slate-200 bg-white hover:border-amber-300"
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <span className="text-xs font-extrabold text-slate-900">{q.titleVi}</span>
                    {q.completed ? (
                      <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-600" />
                    ) : (
                      <span className="shrink-0 rounded-full bg-amber-100 px-2 py-0.5 text-[10px] font-bold text-amber-800">
                        +{q.xpReward} XP
                      </span>
                    )}
                  </div>
                  <p className="mt-1 text-[11px] text-slate-500">{q.descriptionVi}</p>
                  <div className="mt-2.5 flex items-center justify-between text-[11px] font-bold">
                    <div className="mr-2 h-1.5 flex-1 overflow-hidden rounded-full bg-slate-200">
                      <div
                        className={`h-full ${q.completed ? "bg-emerald-500" : "bg-amber-500"}`}
                        style={{ width: `${Math.min(100, Math.round((q.current / Math.max(1, q.target)) * 100))}%` }}
                      />
                    </div>
                    <span className={q.completed ? "text-emerald-700" : "text-slate-600"}>
                      {q.current}/{q.target}
                    </span>
                  </div>
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Recommended Next + 14-day Activity Streak Chart */}
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
        <div className={`lg:col-span-5 border border-indigo-200 bg-gradient-to-br from-indigo-50 via-white to-sky-50 p-5 shadow-sm flex flex-col justify-between gap-4 ${theme.cardRadius}`}>
          <div className="space-y-1.5">
            <div className="inline-flex items-center gap-1.5 rounded-full bg-indigo-100 px-2.5 py-0.5 text-[11px] font-bold uppercase text-indigo-800">
              <Sparkles className="h-3.5 w-3.5" /> Đề xuất hôm nay
            </div>
            <h3 className="text-base font-extrabold text-slate-900">
              {recommendedSkill.title}
            </h3>
            <p className="text-xs text-slate-600 leading-relaxed">
              {recommendedSkill.reason}
            </p>
          </div>
          <button
            onClick={() => onNavigate(recommendedSkill.tab)}
            className={`w-full rounded-xl ${theme.accentBg} ${theme.accentBgHover} px-4 py-2.5 text-sm font-bold text-white transition cursor-pointer`}
          >
            Bắt đầu ngay →
          </button>
        </div>

        <div className={`lg:col-span-7 border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between gap-2">
            <h3 className="flex items-center gap-2 text-base font-bold text-slate-900">
              <TrendingUp className="h-4 w-4 text-emerald-600" />
              Nhịp học 14 ngày gần nhất
            </h3>
            <span className="text-xs font-semibold text-slate-500">
              {dailyPoints.filter((d) => d.count > 0).length}/14 ngày có học
            </span>
          </div>
          {dailyPoints.length > 0 ? (
            <div className="mt-4 grid grid-cols-14 items-end gap-1.5 h-24">
              {dailyPoints.map((d) => {
                const heightPct = d.xp > 0 ? Math.max(18, Math.round((d.xp / maxDailyXp) * 100)) : 8;
                const active = d.count > 0;
                return (
                  <div
                    key={d.date}
                    className="flex h-full flex-col items-center justify-end gap-1"
                    title={`${d.date}: ${d.count} bài • +${d.xp} XP • ${d.minutes} phút`}
                  >
                    <div
                      className={`w-full rounded-t-md transition-all ${
                        active ? "bg-emerald-500" : "bg-slate-200"
                      }`}
                      style={{ height: `${heightPct}%` }}
                    />
                    <span className="text-[9px] font-semibold text-slate-400">
                      {d.date.slice(8, 10)}
                    </span>
                  </div>
                );
              })}
            </div>
          ) : (
            <p className="mt-4 text-xs text-slate-500">
              Hoàn thành bài học đầu tiên để bắt đầu vẽ biểu đồ streak 14 ngày!
            </p>
          )}
        </div>
      </div>

      {/* 5 Skill Cards */}
      <div>
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
          <h2 className="flex items-center gap-2 text-lg font-bold text-slate-900">
            <Target className="h-5 w-5 text-indigo-600" />
            5 Kỹ năng học tập tích hợp AI
          </h2>
          <button
            type="button"
            onClick={() => {
              playClickPop();
              onNavigate("grammar");
            }}
            className="rounded-xl border border-indigo-200 bg-indigo-50 px-3.5 py-1.5 text-xs font-extrabold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
          >
            📘 Ôn Ngữ pháp & Thi Lớp 1–9 →
          </button>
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

      {/* Achievements Showcase + Recent Logs */}
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
          <div className="flex items-center justify-between gap-2">
            <h3 className="text-base font-bold text-slate-900">
              Bộ sưu tập Huy hiệu & Thành tích
            </h3>
            {competency && (
              <span className="rounded-full bg-amber-100 px-2.5 py-0.5 text-xs font-bold text-amber-800">
                {competency.achievements.filter((a) => a.unlocked).length}/{competency.achievements.length} mở khóa
              </span>
            )}
          </div>
          {competency && competency.achievements.length > 0 ? (
            <div className="mt-3 grid grid-cols-2 gap-2 sm:grid-cols-2">
              {competency.achievements.map((ach) => (
                <div
                  key={ach.id}
                  className={`rounded-xl border p-2.5 text-xs ${
                    ach.unlocked
                      ? "border-amber-200 bg-amber-50/90 text-slate-900"
                      : "border-slate-200 bg-slate-50 text-slate-500 opacity-75"
                  }`}
                >
                  <div className="flex items-center gap-2">
                    <span className="text-lg">{ach.unlocked ? ach.icon : "🔒"}</span>
                    <div className="min-w-0">
                      <div className="truncate font-bold">{ach.titleVi}</div>
                      <div className="truncate text-[10px]">{ach.descriptionVi}</div>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          ) : (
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
          )}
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

      {/* Mascot Wardrobe Modal */}
      {wardrobeOpen && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-xs"
          onClick={() => setWardrobeOpen(false)}
        >
          <div
            className="w-full max-w-lg rounded-3xl bg-white p-6 shadow-2xl space-y-4"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between border-b border-slate-100 pb-3">
              <div>
                <h3 className="text-lg font-extrabold text-slate-900">
                  🎨 Xưởng Phụ kiện Mascot (Phần thưởng Học tập)
                </h3>
                <p className="text-xs text-slate-500">
                  Tích lũy XP & chuỗi ngày học để mở khóa miễn phí phụ kiện cho bạn đồng hành!
                </p>
              </div>
              <button
                type="button"
                onClick={() => setWardrobeOpen(false)}
                className="flex h-9 w-9 items-center justify-center rounded-full bg-slate-100 text-slate-700 cursor-pointer"
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              {MASCOT_ACCESSORIES.map((acc) => {
                const unlocked = isAccessoryUnlocked(acc.requiredXp, acc.requiredStreak);
                const equipped = (mascotCfg?.equippedAccessory ?? "none") === acc.id;
                return (
                  <button
                    key={acc.id}
                    type="button"
                    disabled={!unlocked}
                    onClick={() => void handleEquipAccessory(acc.id)}
                    className={`flex items-center justify-between gap-2 rounded-2xl border p-3 text-left transition ${
                      equipped
                        ? "border-sky-500 bg-sky-50 ring-2 ring-sky-200 cursor-pointer"
                        : unlocked
                          ? "border-slate-200 bg-white hover:border-sky-300 cursor-pointer"
                          : "border-slate-200 bg-slate-50 opacity-70 cursor-not-allowed"
                    }`}
                  >
                    <div className="flex items-center gap-2.5">
                      <span className="text-2xl">{acc.emoji}</span>
                      <div>
                        <div className="text-xs font-extrabold text-slate-900">{acc.labelVi}</div>
                        <div className="text-[10px] text-slate-500">
                          {acc.requiredXp === 0
                            ? "Có sẵn từ đầu"
                            : `Mở khi đạt ${acc.requiredXp} XP${acc.requiredStreak ? ` + ${acc.requiredStreak} ngày` : ""}`}
                        </div>
                      </div>
                    </div>
                    {equipped ? (
                      <span className="rounded-full bg-sky-600 px-2 py-0.5 text-[10px] font-bold text-white">
                        Đang đeo
                      </span>
                    ) : !unlocked ? (
                      <Lock className="h-4 w-4 text-slate-400 shrink-0" />
                    ) : (
                      <span className="text-[11px] font-bold text-emerald-700">Đeo ngay</span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}


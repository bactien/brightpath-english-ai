import { useState } from "react";
import {
  BookCheck,
  BookOpen,
  Compass,
  Gamepad2,
  GraduationCap,
  Headphones,
  LayoutDashboard,
  Layers,
  Map as MapIcon,
  Menu,
  MessageCircle,
  Mic,
  PenTool,
  PlusCircle,
  Radar,
  Settings,
  Sparkles,
  Volume2,
  VolumeX,
  X,
} from "lucide-react";
import { getRuntimeLabel } from "../services/platform";
import { isSfxEnabled, playClickPop, setSfxEnabled } from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type { StudentProfile } from "../types";
import type { ActiveTab } from "./DashboardView";

interface SidebarProps {
  activeTab: ActiveTab;
  onSelectTab: (tab: ActiveTab) => void;
  profiles: StudentProfile[];
  activeProfile: StudentProfile;
  onSelectProfile: (p: StudentProfile) => void;
  onOpenNewProfile: () => void;
  fontSizeMode?: "sm" | "md" | "lg";
  onChangeFontSize?: (mode: "sm" | "md" | "lg") => void;
}

const NAV_ITEMS: Array<{ id: ActiveTab; label: string; shortLabel: string; icon: typeof LayoutDashboard }> = [
  { id: "dashboard", label: "Tổng quan & Nhiệm vụ", shortLabel: "Tổng quan", icon: LayoutDashboard },
  { id: "path", label: "Lộ trình học K-12", shortLabel: "Lộ trình", icon: MapIcon },
  { id: "grammar", label: "Ngữ pháp & Ôn thi 1-9", shortLabel: "Ngữ pháp", icon: BookCheck },
  { id: "tutor", label: "Gia sư 1-kèm-1 (Voice)", shortLabel: "Gia sư AI", icon: GraduationCap },
  { id: "games", label: "Trò chơi Mini-Games", shortLabel: "Trò chơi", icon: Gamepad2 },
  { id: "assessment", label: "Năng lực & Kiểm tra", shortLabel: "Năng lực", icon: Radar },
  { id: "placement", label: "Kiểm tra xếp lớp", shortLabel: "Xếp lớp", icon: Compass },
  { id: "listening", label: "Nghe (Listening)", shortLabel: "Nghe", icon: Headphones },
  { id: "speaking", label: "Nói & Phát âm", shortLabel: "Nói", icon: Mic },
  { id: "reading", label: "Đọc (Reading)", shortLabel: "Đọc", icon: BookOpen },
  { id: "writing", label: "Viết (Writing)", shortLabel: "Viết", icon: PenTool },
  { id: "roleplay", label: "Giao tiếp AI", shortLabel: "Giao tiếp", icon: MessageCircle },
  { id: "vocab", label: "Từ vựng SRS", shortLabel: "Từ vựng", icon: Layers },
  { id: "settings", label: "Phụ huynh & Cài đặt", shortLabel: "Cài đặt", icon: Settings },
];

const MOBILE_PRIMARY_TABS: ActiveTab[] = ["dashboard", "path", "tutor", "roleplay"];

export function Sidebar({
  activeTab,
  onSelectTab,
  profiles,
  activeProfile,
  onSelectProfile,
  onOpenNewProfile,
  fontSizeMode = "md",
  onChangeFontSize,
}: SidebarProps) {
  const theme = LEVEL_THEMES[activeProfile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [sfxOn, setSfxOn] = useState<boolean>(() => isSfxEnabled());
  const runtime = getRuntimeLabel();

  const pickTab = (tab: ActiveTab) => {
    playClickPop();
    onSelectTab(tab);
    setDrawerOpen(false);
  };

  const toggleSfx = () => {
    const next = !sfxOn;
    setSfxOn(next);
    setSfxEnabled(next);
    if (next) playClickPop();
  };

  return (
    <>
      {/* Desktop Sidebar */}
      <aside className="hidden md:flex w-64 shrink-0 flex-col border-r border-slate-200 bg-white">
        <div className="flex items-center gap-2.5 border-b border-slate-200 px-4 py-4">
          <div
            className={`flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br ${theme.heroGradient} text-white shadow-sm`}
          >
            <Sparkles className="h-5 w-5" />
          </div>
          <div>
            <div className="text-sm font-extrabold text-slate-900 leading-tight">
              BrightPath English
            </div>
            <div className="text-[11px] font-semibold text-slate-500">
              {runtime === "desktop-tauri" ? "Desktop AI v2.0.0" : "Mobile / Web PWA v2.0"}
            </div>
          </div>
        </div>

        <div className="border-b border-slate-200 p-3.5 space-y-2">
          <label className="text-[11px] font-bold uppercase tracking-wide text-slate-400">
            Hồ sơ đang học
          </label>
          <select
            value={activeProfile.id}
            onChange={(e) => {
              const found = profiles.find((p) => p.id === e.target.value);
              if (found) onSelectProfile(found);
            }}
            className="w-full rounded-xl border border-slate-300 bg-slate-50 px-3 py-2 text-sm font-bold text-slate-800 focus:outline-none"
          >
            {profiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.avatar} {p.name}
              </option>
            ))}
          </select>
          <div className="flex items-center justify-between text-xs">
            <span className={`rounded-md border px-2 py-0.5 font-bold ${theme.badgeColor}`}>
              {activeProfile.schoolLevel.toUpperCase()} • {activeProfile.cefrLevel}
            </span>
            <button
              onClick={onOpenNewProfile}
              className="inline-flex items-center gap-1 font-semibold text-indigo-600 hover:underline cursor-pointer"
            >
              <PlusCircle className="h-3.5 w-3.5" />
              Thêm bé
            </button>
          </div>
        </div>

        <nav className="flex-1 overflow-y-auto p-3 space-y-1">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => pickTab(item.id)}
                className={`flex w-full items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-semibold transition cursor-pointer ${
                  active
                    ? `${theme.accentBg} text-white shadow-sm`
                    : "text-slate-700 hover:bg-slate-100"
                }`}
              >
                <Icon className="h-4 w-4 shrink-0" />
                <span className="truncate">{item.label}</span>
              </button>
            );
          })}
        </nav>

        <div className="border-t border-slate-200 p-3 space-y-2">
          {onChangeFontSize && (
            <div className="flex items-center justify-between rounded-xl border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-bold text-slate-700">
              <span>Cỡ chữ</span>
              <div className="flex gap-1">
                {(["sm", "md", "lg"] as const).map((sz) => (
                  <button
                    key={sz}
                    type="button"
                    onClick={() => onChangeFontSize(sz)}
                    className={`rounded-md px-2 py-0.5 text-[11px] cursor-pointer ${
                      fontSizeMode === sz
                        ? `${theme.accentBg} text-white`
                        : "bg-white text-slate-600 border border-slate-200"
                    }`}
                  >
                    {sz === "sm" ? "Nhỏ" : sz === "md" ? "Vừa" : "Lớn"}
                  </button>
                ))}
              </div>
            </div>
          )}
          <button
            type="button"
            onClick={toggleSfx}
            className="flex w-full items-center justify-between rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-xs font-bold text-slate-700 hover:bg-slate-100 cursor-pointer"
          >
            <span className="inline-flex items-center gap-2">
              {sfxOn ? <Volume2 className="h-4 w-4 text-emerald-600" /> : <VolumeX className="h-4 w-4 text-slate-400" />}
              Âm thanh hiệu ứng
            </span>
            <span className={sfxOn ? "text-emerald-700" : "text-slate-400"}>
              {sfxOn ? "Bật" : "Tắt"}
            </span>
          </button>
        </div>
      </aside>

      {/* Mobile Compact Header */}
      <header className="md:hidden sticky top-0 z-30 border-b border-slate-200 bg-white/95 backdrop-blur-md pt-safe">
        <div className="flex items-center justify-between gap-2 px-3 py-2.5">
          <div className="flex items-center gap-2 min-w-0">
            <div
              className={`flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-gradient-to-br ${theme.heroGradient} text-white`}
            >
              <Sparkles className="h-4 w-4" />
            </div>
            <select
              aria-label="Chọn hồ sơ học sinh"
              value={activeProfile.id}
              onChange={(e) => {
                const found = profiles.find((p) => p.id === e.target.value);
                if (found) onSelectProfile(found);
              }}
              className="min-w-0 truncate rounded-xl border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs font-bold text-slate-900"
            >
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.avatar} {p.name}
                </option>
              ))}
            </select>
          </div>

          <div className="flex shrink-0 items-center gap-1.5 text-[11px] font-bold">
            <span className="rounded-full bg-amber-100 px-2.5 py-1 text-amber-900">
              {activeProfile.xp} XP
            </span>
            <span className="rounded-full bg-orange-100 px-2 py-1 text-orange-800">
              🔥{activeProfile.streakDays}
            </span>
          </div>
        </div>
      </header>

      {/* Mobile Bottom Navigation Bar */}
      <nav className="md:hidden fixed bottom-0 left-0 right-0 z-30 border-t border-slate-200 bg-white/95 backdrop-blur-md pb-safe">
        <div className="grid grid-cols-5">
          {MOBILE_PRIMARY_TABS.map((id) => {
            const item = NAV_ITEMS.find((n) => n.id === id)!;
            const Icon = item.icon;
            const active = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => pickTab(id)}
                className={`flex min-h-[54px] flex-col items-center justify-center gap-0.5 text-[11px] font-bold cursor-pointer ${
                  active ? "text-blue-600" : "text-slate-500"
                }`}
              >
                <Icon className="h-5 w-5" />
                <span>{item.shortLabel}</span>
              </button>
            );
          })}
          <button
            type="button"
            onClick={() => setDrawerOpen((v) => !v)}
            className={`flex min-h-[54px] flex-col items-center justify-center gap-0.5 text-[11px] font-bold cursor-pointer ${
              drawerOpen || !MOBILE_PRIMARY_TABS.includes(activeTab)
                ? "text-blue-600"
                : "text-slate-500"
            }`}
          >
            {drawerOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
            <span>Thêm</span>
          </button>
        </div>
      </nav>

      {/* Mobile Slide-up Drawer */}
      {drawerOpen && (
        <div
          className="md:hidden fixed inset-0 z-40 flex items-end bg-slate-900/40 backdrop-blur-[1px]"
          onClick={() => setDrawerOpen(false)}
        >
          <div
            className="w-full rounded-t-3xl bg-white p-5 pb-8 shadow-2xl space-y-3"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between border-b border-slate-100 pb-3">
              <div>
                <div className="text-sm font-extrabold text-slate-900">
                  Menu Học tập & Cài đặt
                </div>
                <div className="text-xs text-slate-500">
                  {activeProfile.schoolLevel.toUpperCase()} • {activeProfile.cefrLevel} •{" "}
                  {runtime === "desktop-tauri" ? "Desktop" : "Mobile Web / PWA"}
                </div>
              </div>
              <button
                type="button"
                onClick={() => setDrawerOpen(false)}
                className="flex h-10 w-10 items-center justify-center rounded-full bg-slate-100 text-slate-700"
              >
                <X className="h-5 w-5" />
              </button>
            </div>

            <div className="grid grid-cols-2 gap-2.5">
              {NAV_ITEMS.filter((n) => !MOBILE_PRIMARY_TABS.includes(n.id)).map((item) => {
                const Icon = item.icon;
                const active = activeTab === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => pickTab(item.id)}
                    className={`flex min-h-[48px] items-center gap-2.5 rounded-2xl border px-3.5 py-2.5 text-left text-xs font-bold cursor-pointer ${
                      active
                        ? `${theme.accentBg} border-transparent text-white`
                        : "border-slate-200 bg-slate-50 text-slate-800"
                    }`}
                  >
                    <Icon className="h-4 w-4 shrink-0" />
                    <span>{item.shortLabel}</span>
                  </button>
                );
              })}
              <button
                type="button"
                onClick={toggleSfx}
                className="flex min-h-[48px] items-center gap-2.5 rounded-2xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-left text-xs font-bold text-slate-800 cursor-pointer"
              >
                {sfxOn ? <Volume2 className="h-4 w-4 text-emerald-600" /> : <VolumeX className="h-4 w-4 text-slate-400" />}
                <span>Âm thanh: {sfxOn ? "Bật" : "Tắt"}</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  setDrawerOpen(false);
                  onOpenNewProfile();
                }}
                className="flex min-h-[48px] items-center gap-2.5 rounded-2xl border border-indigo-200 bg-indigo-50 px-3.5 py-2.5 text-left text-xs font-bold text-indigo-800 cursor-pointer"
              >
                <PlusCircle className="h-4 w-4 shrink-0" />
                <span>Tạo hồ sơ mới</span>
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}

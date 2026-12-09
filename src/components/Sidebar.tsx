import {
  BookOpen,
  Compass,
  Headphones,
  LayoutDashboard,
  Layers,
  MessageCircle,
  Mic,
  PenTool,
  PlusCircle,
  Settings,
  Sparkles,
} from "lucide-react";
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
}

const NAV_ITEMS: Array<{ id: ActiveTab; label: string; icon: typeof LayoutDashboard }> = [
  { id: "dashboard", label: "Tổng quan & Lộ trình", icon: LayoutDashboard },
  { id: "placement", label: "Kiểm tra xếp lớp", icon: Compass },
  { id: "listening", label: "Nghe (Listening)", icon: Headphones },
  { id: "speaking", label: "Nói & Phát âm", icon: Mic },
  { id: "reading", label: "Đọc (Reading)", icon: BookOpen },
  { id: "writing", label: "Viết (Writing)", icon: PenTool },
  { id: "roleplay", label: "Giao tiếp AI", icon: MessageCircle },
  { id: "vocab", label: "Từ vựng SRS", icon: Layers },
  { id: "settings", label: "Phụ huynh & Cài đặt", icon: Settings },
];

export function Sidebar({
  activeTab,
  onSelectTab,
  profiles,
  activeProfile,
  onSelectProfile,
  onOpenNewProfile,
}: SidebarProps) {
  const theme = LEVEL_THEMES[activeProfile.schoolLevel] ?? LEVEL_THEMES.cap1;

  return (
    <aside className="flex w-64 shrink-0 flex-col border-r border-slate-200 bg-white">
      {/* Brand */}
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
            Gia sư AI K-12 Việt Nam
          </div>
        </div>
      </div>

      {/* Profile Switcher */}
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

      {/* Navigation */}
      <nav className="flex-1 overflow-y-auto p-3 space-y-1">
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              onClick={() => onSelectTab(item.id)}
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
    </aside>
  );
}


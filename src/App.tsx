import { lazy, Suspense, useCallback, useEffect, useState } from "react";
import { DashboardView, type ActiveTab } from "./components/DashboardView";
import { ProfileModal } from "./components/ProfileModal";
import { Sidebar } from "./components/Sidebar";
import { api } from "./services/api";
import { prefetchTtsBatch, unlockMobileAudio } from "./services/audio";
import { collectPrewarmItems } from "./services/curriculum";
import { LEVEL_THEMES } from "./theme";
import type {
  AiSettingsPublic,
  CompetencyReport,
  ProgressOverview,
  SkillKind,
  StudentProfile,
} from "./types";

const CompetencyReportView = lazy(() =>
  import("./components/CompetencyReportView").then((m) => ({ default: m.CompetencyReportView }))
);
const GrammarLabView = lazy(() =>
  import("./components/GrammarLabView").then((m) => ({ default: m.GrammarLabView }))
);
const GuidedTutorView = lazy(() =>
  import("./components/GuidedTutorView").then((m) => ({ default: m.GuidedTutorView }))
);
const LearningPathView = lazy(() =>
  import("./components/LearningPathView").then((m) => ({ default: m.LearningPathView }))
);
const ListeningLab = lazy(() =>
  import("./components/ListeningLab").then((m) => ({ default: m.ListeningLab }))
);
const MiniGamesHub = lazy(() =>
  import("./components/MiniGamesHub").then((m) => ({ default: m.MiniGamesHub }))
);
const PlacementTestView = lazy(() =>
  import("./components/PlacementTestView").then((m) => ({ default: m.PlacementTestView }))
);
const ReadingRoom = lazy(() =>
  import("./components/ReadingRoom").then((m) => ({ default: m.ReadingRoom }))
);
const RoleplayChat = lazy(() =>
  import("./components/RoleplayChat").then((m) => ({ default: m.RoleplayChat }))
);
const SettingsParentView = lazy(() =>
  import("./components/SettingsParentView").then((m) => ({ default: m.SettingsParentView }))
);
const SpeakingStudio = lazy(() =>
  import("./components/SpeakingStudio").then((m) => ({ default: m.SpeakingStudio }))
);
const VocabSrsView = lazy(() =>
  import("./components/VocabSrsView").then((m) => ({ default: m.VocabSrsView }))
);
const WritingCoach = lazy(() =>
  import("./components/WritingCoach").then((m) => ({ default: m.WritingCoach }))
);

const DEFAULT_SETTINGS: AiSettingsPublic = {
  provider: "offline",
  geminiKeyMasked: "",
  hasGeminiKey: false,
  geminiModel: "gemini-2.5-flash",
  openaiKeyMasked: "",
  hasOpenaiKey: false,
  openaiBaseUrl: "https://api.openai.com/v1",
  openaiModel: "gpt-4o-mini",
  ollamaUrl: "http://localhost:11434",
  ollamaModel: "llama3.1:8b",
  defaultAccent: "en-US",
  defaultSpeed: 1.0,
  hasParentPin: false,
  ttsProvider: "edge_native",
  vieneuBaseUrl: "http://127.0.0.1:8000/v1",
  vieneuKeyMasked: "",
  hasVieneuKey: false,
  vieneuVoiceEn: "Mai Anh",
  vieneuVoiceVi: "Ngọc Huyền",
  vieneuRepoPath: "D:\\VieNeu-TTS",
  ttsProviderEn: "edge_native",
  ttsProviderVi: "vieneu_local",
  nativeVoiceEn: "auto",
  autoStartVieneu: true,
};

export function App() {
  const [profiles, setProfiles] = useState<StudentProfile[]>([]);
  const [activeProfile, setActiveProfile] = useState<StudentProfile | null>(null);
  const [overview, setOverview] = useState<ProgressOverview | null>(null);
  const [competency, setCompetency] = useState<CompetencyReport | null>(null);
  const [settings, setSettings] = useState<AiSettingsPublic>(DEFAULT_SETTINGS);
  const [activeTab, setActiveTab] = useState<ActiveTab>("dashboard");
  const [targetLessonId, setTargetLessonId] = useState<string | null>(null);
  const [modalOpen, setModalOpen] = useState(false);
  const [bootError, setBootError] = useState<string | null>(null);
  const [fontSizeMode, setFontSizeMode] = useState<"sm" | "md" | "lg">(() => {
    try {
      const saved = localStorage.getItem("bp_font_scale_v1");
      if (saved === "sm" || saved === "md" || saved === "lg") return saved;
    } catch {
      // ignore
    }
    return "md";
  });

  const handleChangeFontSize = (mode: "sm" | "md" | "lg") => {
    setFontSizeMode(mode);
    try {
      localStorage.setItem("bp_font_scale_v1", mode);
    } catch {
      // ignore
    }
  };

  const loadProfilesAndSettings = useCallback(async (preferredId?: string) => {
    try {
      const [profs, cfg] = await Promise.all([
        api.listProfiles(),
        api.getAiSettings(),
      ]);
      setProfiles(profs);
      setSettings(cfg);
      const chosen =
        (preferredId ? profs.find((p) => p.id === preferredId) : undefined) ??
        profs[0] ??
        null;
      setActiveProfile(chosen);
    } catch (err) {
      setBootError(String(err));
    }
  }, []);

  useEffect(() => {
    loadProfilesAndSettings();
  }, [loadProfilesAndSettings]);

  const refreshOverview = useCallback(async (profileId: string) => {
    try {
      const [ov, rep] = await Promise.all([
        api.getProgressOverview(profileId),
        api.getCompetencyReport(profileId),
      ]);
      setOverview(ov);
      setCompetency(rep);
    } catch (err) {
      console.error(err);
    }
  }, []);

  const handleOpenLesson = (skill: SkillKind | "vocab", lessonId: string | null) => {
    setTargetLessonId(lessonId);
    setActiveTab(skill);
  };

  useEffect(() => {
    if (activeProfile) {
      refreshOverview(activeProfile.id);
      // Idle background pre-warm of first 6 native audio lines for the student's current grade
      const timer = window.setTimeout(() => {
        void api
          .listLessons(activeProfile.schoolLevel, "listening")
          .then((ls) => {
            const forGrade = ls.filter((l) => l.grade === activeProfile.grade);
            const items = collectPrewarmItems(
              forGrade.length > 0 ? forGrade : ls.slice(0, 2),
              settings.defaultAccent,
              6
            );
            if (items.length > 0) void prefetchTtsBatch(items);
          })
          .catch(() => {});
      }, 2200);
      return () => window.clearTimeout(timer);
    }
  }, [activeProfile?.id, activeProfile?.grade, activeProfile?.schoolLevel, refreshOverview, settings.defaultAccent]);

  const handleProfileUpdated = (updated: StudentProfile) => {
    setActiveProfile(updated);
    setProfiles((prev) => prev.map((p) => (p.id === updated.id ? updated : p)));
    refreshOverview(updated.id);
  };

  if (bootError) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-slate-50 p-6">
        <div className="max-w-lg rounded-2xl border border-rose-200 bg-white p-6 shadow-sm">
          <h1 className="text-lg font-bold text-rose-700">
            Không thể khởi động kết nối Backend Tauri
          </h1>
          <p className="mt-2 text-sm text-slate-600">{bootError}</p>
        </div>
      </div>
    );
  }

  if (!activeProfile) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-slate-50 text-sm font-semibold text-slate-500">
        Đang tải dữ liệu học tập BrightPath English AI...
      </div>
    );
  }

  const theme = LEVEL_THEMES[activeProfile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const fontScaleClass =
    fontSizeMode === "sm"
      ? "text-[14px]"
      : fontSizeMode === "lg"
        ? "text-[17.5px]"
        : theme.fontScale;

  return (
    <div
      onTouchStart={() => unlockMobileAudio()}
      className={`flex h-[100dvh] flex-col md:flex-row overflow-hidden ${theme.pageBg} ${fontScaleClass}`}
    >
      <Sidebar
        activeTab={activeTab}
        onSelectTab={(tab) => {
          setTargetLessonId(null);
          setActiveTab(tab);
        }}
        profiles={profiles}
        activeProfile={activeProfile}
        onSelectProfile={(p) => setActiveProfile(p)}
        onOpenNewProfile={() => setModalOpen(true)}
        fontSizeMode={fontSizeMode}
        onChangeFontSize={handleChangeFontSize}
      />

      <main className="flex-1 overflow-y-auto p-3 pb-24 md:p-6 md:pb-6">
        <div className="mx-auto max-w-6xl">
          <Suspense
            fallback={
              <div className="rounded-2xl border border-slate-200 bg-white p-8 text-center text-sm font-semibold text-slate-500">
                Đang tải phân hệ học tập...
              </div>
            }
          >
          {activeTab === "dashboard" && (
            <DashboardView
              profile={activeProfile}
              overview={overview}
              competency={competency}
              aiProvider={settings.provider}
              onNavigate={(tab) => {
                setTargetLessonId(null);
                setActiveTab(tab);
              }}
            />
          )}

          {activeTab === "path" && (
            <LearningPathView
              profile={activeProfile}
              onOpenLesson={(skill, lessonId) => handleOpenLesson(skill, lessonId)}
              onNavigateTab={(tab) => setActiveTab(tab)}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "tutor" && (
            <GuidedTutorView
              profile={activeProfile}
              competency={competency}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "grammar" && (
            <GrammarLabView
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={() => {
                void loadProfilesAndSettings(activeProfile.id);
                void refreshOverview(activeProfile.id);
              }}
            />
          )}

          {activeTab === "games" && (
            <MiniGamesHub
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "assessment" && (
            <CompetencyReportView
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
              onOpenRecommendedLesson={handleOpenLesson}
            />
          )}

          {activeTab === "placement" && (
            <PlacementTestView
              profile={activeProfile}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "listening" && (
            <ListeningLab
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              initialLessonId={targetLessonId}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "speaking" && (
            <SpeakingStudio
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              initialLessonId={targetLessonId}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "reading" && (
            <ReadingRoom
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              initialLessonId={targetLessonId}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "writing" && (
            <WritingCoach
              profile={activeProfile}
              initialLessonId={targetLessonId}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "roleplay" && (
            <RoleplayChat
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              initialScenarioId={targetLessonId}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "vocab" && (
            <VocabSrsView
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "settings" && (
            <SettingsParentView
              profile={activeProfile}
              profiles={profiles}
              overview={overview}
              settings={settings}
              onSettingsUpdated={setSettings}
              onProfilesChanged={() => loadProfilesAndSettings()}
            />
          )}
          </Suspense>
        </div>
      </main>

      <ProfileModal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        onCreated={(p) => loadProfilesAndSettings(p.id)}
      />
    </div>
  );
}

export default App;


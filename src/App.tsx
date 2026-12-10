import { useCallback, useEffect, useState } from "react";
import { DashboardView, type ActiveTab } from "./components/DashboardView";
import { ListeningLab } from "./components/ListeningLab";
import { PlacementTestView } from "./components/PlacementTestView";
import { ProfileModal } from "./components/ProfileModal";
import { ReadingRoom } from "./components/ReadingRoom";
import { RoleplayChat } from "./components/RoleplayChat";
import { SettingsParentView } from "./components/SettingsParentView";
import { Sidebar } from "./components/Sidebar";
import { SpeakingStudio } from "./components/SpeakingStudio";
import { VocabSrsView } from "./components/VocabSrsView";
import { WritingCoach } from "./components/WritingCoach";
import { api } from "./services/api";
import { unlockMobileAudio } from "./services/audio";
import { LEVEL_THEMES } from "./theme";
import type {
  AiSettingsPublic,
  ProgressOverview,
  StudentProfile,
} from "./types";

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
  ttsProvider: "webspeech",
  vieneuBaseUrl: "http://127.0.0.1:8000/v1",
  vieneuKeyMasked: "",
  hasVieneuKey: false,
  vieneuVoiceEn: "Mai Anh",
  vieneuVoiceVi: "Ngọc Huyền",
  vieneuRepoPath: "D:\\VieNeu-TTS",
};

export function App() {
  const [profiles, setProfiles] = useState<StudentProfile[]>([]);
  const [activeProfile, setActiveProfile] = useState<StudentProfile | null>(null);
  const [overview, setOverview] = useState<ProgressOverview | null>(null);
  const [settings, setSettings] = useState<AiSettingsPublic>(DEFAULT_SETTINGS);
  const [activeTab, setActiveTab] = useState<ActiveTab>("dashboard");
  const [modalOpen, setModalOpen] = useState(false);
  const [bootError, setBootError] = useState<string | null>(null);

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
      const ov = await api.getProgressOverview(profileId);
      setOverview(ov);
    } catch (err) {
      console.error(err);
    }
  }, []);

  useEffect(() => {
    if (activeProfile) {
      refreshOverview(activeProfile.id);
    }
  }, [activeProfile?.id, refreshOverview]);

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

  return (
    <div
      onTouchStart={() => unlockMobileAudio()}
      className={`flex h-[100dvh] flex-col md:flex-row overflow-hidden ${theme.pageBg} ${theme.fontScale}`}
    >
      <Sidebar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        profiles={profiles}
        activeProfile={activeProfile}
        onSelectProfile={(p) => setActiveProfile(p)}
        onOpenNewProfile={() => setModalOpen(true)}
      />

      <main className="flex-1 overflow-y-auto p-3 pb-24 md:p-6 md:pb-6">
        <div className="mx-auto max-w-6xl">
          {activeTab === "dashboard" && (
            <DashboardView
              profile={activeProfile}
              overview={overview}
              aiProvider={settings.provider}
              onNavigate={setActiveTab}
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
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "speaking" && (
            <SpeakingStudio
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "reading" && (
            <ReadingRoom
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "writing" && (
            <WritingCoach
              profile={activeProfile}
              onProfileUpdated={handleProfileUpdated}
            />
          )}

          {activeTab === "roleplay" && (
            <RoleplayChat
              profile={activeProfile}
              defaultAccent={settings.defaultAccent}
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


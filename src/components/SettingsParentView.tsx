import { useEffect, useState } from "react";
import {
  CheckCircle2,
  Copy,
  Cpu,
  Download,
  Lock,
  Play,
  Save,
  Server,
  Shield,
  Trash2,
  Unlock,
  Upload,
  Volume2,
  Wifi,
} from "lucide-react";
import { api } from "../services/api";
import { isTauriRuntime } from "../services/platform";
import { clearClientAudioCache, speakBilingualSequence, speakText } from "../services/audio";
import { LEVEL_THEMES } from "../theme";
import type {
  AiProviderKind,
  AiSettingsPublic,
  NativeVoiceInfo,
  ProgressOverview,
  StudentProfile,
  TtsEngineStatus,
  TtsProviderKind,
  VieneuVoiceInfo,
} from "../types";

interface SettingsParentViewProps {
  profile: StudentProfile;
  profiles: StudentProfile[];
  overview: ProgressOverview | null;
  settings: AiSettingsPublic;
  onSettingsUpdated: (s: AiSettingsPublic) => void;
  onProfilesChanged: () => void;
}

export function SettingsParentView({
  profile,
  profiles,
  overview,
  settings,
  onSettingsUpdated,
  onProfilesChanged,
}: SettingsParentViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;

  const [unlocked, setUnlocked] = useState(!settings.hasParentPin);
  const [pinInput, setPinInput] = useState("");
  const [pinError, setPinError] = useState<string | null>(null);

  const [provider, setProvider] = useState<AiProviderKind>(settings.provider);
  const [geminiKey, setGeminiKey] = useState("");
  const [geminiModel, setGeminiModel] = useState(settings.geminiModel);
  const [openaiKey, setOpenaiKey] = useState("");
  const [openaiBaseUrl, setOpenaiBaseUrl] = useState(settings.openaiBaseUrl);
  const [openaiModel, setOpenaiModel] = useState(settings.openaiModel);
  const [ollamaUrl, setOllamaUrl] = useState(settings.ollamaUrl);
  const [ollamaModel, setOllamaModel] = useState(settings.ollamaModel);
  const [defaultAccent, setDefaultAccent] = useState<"en-US" | "en-GB">(
    settings.defaultAccent
  );
  const [defaultSpeed, setDefaultSpeed] = useState(settings.defaultSpeed);
  const [newPin, setNewPin] = useState("");

  const [ttsProvider, setTtsProvider] = useState<TtsProviderKind>(
    settings.ttsProvider || "edge_native"
  );
  const [ttsProviderEn, setTtsProviderEn] = useState<TtsProviderKind>(
    settings.ttsProviderEn || "edge_native"
  );
  const [ttsProviderVi, setTtsProviderVi] = useState<TtsProviderKind>(
    settings.ttsProviderVi || "vieneu_local"
  );
  const [nativeVoiceEn, setNativeVoiceEn] = useState(settings.nativeVoiceEn || "auto");
  const [autoStartVieneu, setAutoStartVieneu] = useState<boolean>(
    settings.autoStartVieneu ?? true
  );
  const [vieneuBaseUrl, setVieneuBaseUrl] = useState(
    settings.vieneuBaseUrl || "http://127.0.0.1:8000/v1"
  );
  const [vieneuKey, setVieneuKey] = useState("");
  const [vieneuVoiceEn, setVieneuVoiceEn] = useState(settings.vieneuVoiceEn || "Mai Anh");
  const [vieneuVoiceVi, setVieneuVoiceVi] = useState(
    settings.vieneuVoiceVi || "Ngọc Huyền"
  );
  const [vieneuRepoPath, setVieneuRepoPath] = useState(
    settings.vieneuRepoPath || "D:\\VieNeu-TTS"
  );
  const [vieneuVoices, setVieneuVoices] = useState<VieneuVoiceInfo[]>([]);
  const [nativeVoices, setNativeVoices] = useState<NativeVoiceInfo[]>([]);
  const [engineStatus, setEngineStatus] = useState<TtsEngineStatus | null>(null);
  const [ttsTesting, setTtsTesting] = useState(false);
  const [startingServer, setStartingServer] = useState(false);
  const [ttsStatusMsg, setTtsStatusMsg] = useState<{ ok: boolean; text: string } | null>(
    null
  );

  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [statusMsg, setStatusMsg] = useState<{ ok: boolean; text: string } | null>(
    null
  );
  const [syncCodeInput, setSyncCodeInput] = useState("");
  const [syncCopied, setSyncCopied] = useState(false);

  const encodeUtf8Base64 = (text: string): string => {
    const bytes = new TextEncoder().encode(text);
    let bin = "";
    for (let i = 0; i < bytes.length; i += 0x8000) {
      bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    }
    return `BP2:${btoa(bin)}`;
  };

  const decodeUtf8Base64 = (code: string): string => {
    const trimmed = code.trim();
    if (trimmed.startsWith("{")) return trimmed;
    const raw = trimmed.startsWith("BP2:") ? trimmed.slice(4) : trimmed;
    const bin = atob(raw);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new TextDecoder().decode(bytes);
  };

  useEffect(() => {
    setUnlocked(!settings.hasParentPin);
    setProvider(settings.provider);
    setGeminiModel(settings.geminiModel);
    setOpenaiBaseUrl(settings.openaiBaseUrl);
    setOpenaiModel(settings.openaiModel);
    setOllamaUrl(settings.ollamaUrl);
    setOllamaModel(settings.ollamaModel);
    setDefaultAccent(settings.defaultAccent);
    setDefaultSpeed(settings.defaultSpeed);
    setTtsProvider(settings.ttsProvider || "edge_native");
    setTtsProviderEn(settings.ttsProviderEn || "edge_native");
    setTtsProviderVi(settings.ttsProviderVi || "vieneu_local");
    setNativeVoiceEn(settings.nativeVoiceEn || "auto");
    setAutoStartVieneu(settings.autoStartVieneu ?? true);
    setVieneuBaseUrl(settings.vieneuBaseUrl || "http://127.0.0.1:8000/v1");
    setVieneuVoiceEn(settings.vieneuVoiceEn || "Mai Anh");
    setVieneuVoiceVi(settings.vieneuVoiceVi || "Ngọc Huyền");
    setVieneuRepoPath(settings.vieneuRepoPath || "D:\\VieNeu-TTS");
  }, [settings]);

  const refreshTtsMeta = async () => {
    try {
      const [vn, nat, st] = await Promise.all([
        api.listVieneuVoices().catch(() => []),
        api.listNativeEnglishVoices().catch(() => []),
        api.getTtsEngineStatus().catch(() => null),
      ]);
      if (vn.length > 0) setVieneuVoices(vn);
      if (nat.length > 0) setNativeVoices(nat);
      if (st) setEngineStatus(st);
    } catch {
      // ignore offline noise
    }
  };

  useEffect(() => {
    void refreshTtsMeta();
  }, [settings.ttsProviderEn, settings.ttsProviderVi, settings.vieneuBaseUrl]);

  const handleUnlock = async (e: React.FormEvent) => {
    e.preventDefault();
    const ok = await api.verifyParentPin(pinInput);
    if (ok) {
      setUnlocked(true);
      setPinError(null);
      setPinInput("");
    } else {
      setPinError("Mã PIN chưa chính xác.");
    }
  };

  const buildSettingsPayload = (clearPin = false) => ({
    provider,
    geminiApiKey: geminiKey.trim() || undefined,
    geminiModel,
    openaiApiKey: openaiKey.trim() || undefined,
    openaiBaseUrl,
    openaiModel,
    ollamaUrl,
    ollamaModel,
    defaultAccent,
    defaultSpeed,
    parentPin: newPin.trim() || undefined,
    clearParentPin: clearPin,
    ttsProvider,
    ttsProviderEn,
    ttsProviderVi,
    nativeVoiceEn,
    autoStartVieneu,
    vieneuBaseUrl: vieneuBaseUrl.trim() || undefined,
    vieneuApiKey: vieneuKey.trim() || undefined,
    vieneuVoiceEn,
    vieneuVoiceVi,
    vieneuRepoPath: vieneuRepoPath.trim(),
  });

  const persistCurrentSettings = async (clearPin = false) => {
    const updated = await api.saveAiSettings(buildSettingsPayload(clearPin));
    onSettingsUpdated(updated);
    setGeminiKey("");
    setOpenaiKey("");
    setVieneuKey("");
    setNewPin("");
    return updated;
  };

  const handleSave = async (clearPin = false) => {
    setSaving(true);
    setStatusMsg(null);
    try {
      await persistCurrentSettings(clearPin);
      setStatusMsg({ ok: true, text: "Đã lưu cấu hình AI & Giọng đọc vào SQLite an toàn!" });
    } catch (e) {
      setStatusMsg({ ok: false, text: String(e) });
    } finally {
      setSaving(false);
    }
  };

  const handleSelectTtsProvider = (next: TtsProviderKind) => {
    setTtsProviderVi(next);
    if (next === "vieneu_local" && vieneuBaseUrl.includes("api.vieneu.io")) {
      setVieneuBaseUrl("http://127.0.0.1:8000/v1");
    } else if (next === "vieneu_cloud" && (vieneuBaseUrl.includes("localhost") || vieneuBaseUrl.includes("127.0.0.1"))) {
      setVieneuBaseUrl("https://api.vieneu.io/api/v1");
    }
  };

  const handleTestTts = async () => {
    setTtsTesting(true);
    setTtsStatusMsg(null);
    try {
      await persistCurrentSettings(false);
      const res = await api.testTtsConnection();
      setTtsStatusMsg({ ok: true, text: res });
      void refreshTtsMeta();
    } catch (e) {
      setTtsStatusMsg({ ok: false, text: String(e) });
    } finally {
      setTtsTesting(false);
    }
  };

  const handleStartVieneuServer = async () => {
    setStartingServer(true);
    setTtsStatusMsg(null);
    try {
      await persistCurrentSettings(false);
      const msg = await api.startVieneuServer(vieneuRepoPath, vieneuBaseUrl);
      setTtsStatusMsg({ ok: true, text: msg });
      void refreshTtsMeta();
    } catch (e) {
      setTtsStatusMsg({ ok: false, text: String(e) });
    } finally {
      setStartingServer(false);
    }
  };

  const handlePreviewVoice = async (lang: "en" | "vi") => {
    setTtsStatusMsg(null);
    try {
      await persistCurrentSettings(false);
      const sample =
        lang === "vi"
          ? "Xin chào các bạn nhỏ! Hôm nay chúng ta cùng luyện phát âm tiếng Anh thật tự tin nhé!"
          : "Hello! Welcome to BrightPath English AI. Let us practice speaking clearly today!";
      const result = await speakText(sample, {
        lang,
        accent: defaultAccent,
        rate: defaultSpeed,
        voiceRole:
          profile.schoolLevel === "cap1"
            ? "kid_friendly"
            : profile.schoolLevel === "cap3"
              ? "academic"
              : "teacher",
        kidEmotionCue: profile.schoolLevel === "cap1" && lang === "vi",
      });
      setTtsStatusMsg({
        ok: result.mode !== "unavailable",
        text:
          result.mode === "unavailable"
            ? "Không phát được âm thanh trên thiết bị này."
            : `Đang phát thử giọng ${lang === "vi" ? "Tiếng Việt" : "Tiếng Anh"} qua: ${result.providerUsed || result.mode}.`,
      });
      void refreshTtsMeta();
    } catch (e) {
      setTtsStatusMsg({ ok: false, text: String(e) });
    }
  };

  const handlePreviewBilingual = async () => {
    setTtsStatusMsg(null);
    try {
      await persistCurrentSettings(false);
      const role =
        profile.schoolLevel === "cap1"
          ? "kid_friendly"
          : profile.schoolLevel === "cap3"
            ? "academic"
            : "teacher";
      await speakBilingualSequence(
        [
          { text: "Chào con! Con nghe cô đọc mẫu rồi nói theo:", lang: "vi" },
          { text: "My name is Minh and I love drawing.", lang: "en" },
        ],
        {
          accent: defaultAccent,
          rate: defaultSpeed,
          viRate: 1.0,
          voiceRole: role,
          kidEmotionCue: profile.schoolLevel === "cap1",
        }
      );
      setTtsStatusMsg({
        ok: true,
        text: "Đã phát thử chuỗi Song ngữ (Tiếng Việt bằng giọng Việt → Tiếng Anh bằng giọng bản xứ)!",
      });
      void refreshTtsMeta();
    } catch (e) {
      setTtsStatusMsg({ ok: false, text: String(e) });
    }
  };

  const handleClearCache = async () => {
    try {
      const removed = await api.clearTtsCache();
      clearClientAudioCache();
      setTtsStatusMsg({
        ok: true,
        text: `Đã dọn ${removed} tệp âm thanh khỏi TTS Disk/RAM Cache!`,
      });
      void refreshTtsMeta();
    } catch (e) {
      setTtsStatusMsg({ ok: false, text: String(e) });
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setStatusMsg(null);
    try {
      const res = await api.testAiConnection();
      setStatusMsg({ ok: true, text: res });
    } catch (e) {
      setStatusMsg({ ok: false, text: String(e) });
    } finally {
      setTesting(false);
    }
  };

  const handleDeleteProfile = async (id: string) => {
    try {
      await api.deleteProfile(id);
      onProfilesChanged();
    } catch (e) {
      setStatusMsg({ ok: false, text: String(e) });
    }
  };

  if (!unlocked) {
    return (
      <div className={`mx-auto max-w-md border border-slate-200 bg-white p-6 shadow-sm text-center space-y-4 ${theme.cardRadius}`}>
        <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-indigo-100 text-indigo-700">
          <Lock className="h-6 w-6" />
        </div>
        <h2 className="text-lg font-bold text-slate-900">
          Khu vực Phụ huynh & Giáo viên
        </h2>
        <p className="text-sm text-slate-600">
          Nhập mã PIN để xem báo cáo chi tiết và cấu hình API Key AI.
        </p>
        <form onSubmit={handleUnlock} className="space-y-3">
          <input
            type="password"
            value={pinInput}
            onChange={(e) => setPinInput(e.target.value)}
            placeholder="Nhập mã PIN..."
            className="w-full rounded-xl border border-slate-300 px-4 py-2.5 text-center text-sm tracking-widest"
          />
          {pinError && <p className="text-xs font-semibold text-rose-600">{pinError}</p>}
          <button
            type="submit"
            className="w-full rounded-xl bg-indigo-600 py-2.5 text-sm font-bold text-white hover:bg-indigo-700 cursor-pointer"
          >
            Mở khóa
          </button>
        </form>
      </div>
    );
  }

  return (
    <div className="space-y-5">
      {/* Parent Analytics Summary */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <Shield className="h-6 w-6 text-indigo-600" />
              Bảng Điều Khiển Phụ Huynh & Cài Đặt AI
            </h2>
            <p className="text-sm text-slate-600">
              API Key được lưu cục bộ trong SQLite ở backend Rust, không lộ sang giao diện người học.
            </p>
          </div>
          {settings.hasParentPin && (
            <button
              onClick={() => setUnlocked(false)}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 px-3 py-1.5 text-xs font-bold text-slate-700 cursor-pointer"
            >
              <Unlock className="h-3.5 w-3.5" /> Khóa lại
            </button>
          )}
        </div>

        <div className="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-5">
          {(overview?.skillStats ?? []).map((s) => (
            <div key={s.skill} className="rounded-xl bg-slate-50 p-3 border border-slate-200">
              <div className="text-[11px] font-bold uppercase text-slate-500">
                {s.skill}
              </div>
              <div className="mt-1 text-lg font-extrabold text-slate-900">
                {s.averageScore > 0 ? `${s.averageScore}/100` : "—"}
              </div>
              <div className="text-xs text-slate-500">{s.completedCount} bài</div>
            </div>
          ))}
        </div>
      </div>

      {/* AI Engine Config */}
      <div className={`border border-slate-200 bg-white p-6 shadow-sm space-y-5 ${theme.cardRadius}`}>
        <h3 className="flex items-center gap-2 text-base font-bold text-slate-900">
          <Cpu className="h-5 w-5 text-sky-600" />
          Cấu hình Động cơ AI (Hybrid Architecture)
        </h3>

        <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-4">
          {(
            [
              ["offline", "Offline Curriculum", "Miễn phí • Chạy ngay"],
              ["gemini", "Google Gemini", "Đánh giá Audio + Text"],
              ["openai", "OpenAI / Compatible", "GPT + Whisper + TTS"],
              ["ollama", "Ollama Local", "Chạy AI nội bộ 100%"],
            ] as const
          ).map(([id, title, desc]) => (
            <button
              key={id}
              type="button"
              onClick={() => setProvider(id)}
              className={`rounded-xl border p-3 text-left transition cursor-pointer ${
                provider === id
                  ? "border-indigo-600 bg-indigo-50 ring-1 ring-indigo-600"
                  : "border-slate-200 bg-slate-50 hover:bg-slate-100"
              }`}
            >
              <div className="text-sm font-bold text-slate-900">{title}</div>
              <div className="text-xs text-slate-500">{desc}</div>
            </button>
          ))}
        </div>

        {provider === "gemini" && (
          <div className="grid grid-cols-1 gap-3 rounded-xl bg-slate-50 p-4 sm:grid-cols-2">
            <div>
              <label className="text-xs font-bold text-slate-700">
                Google Gemini API Key{" "}
                {settings.hasGeminiKey && (
                  <span className="text-emerald-700">(Đã lưu: {settings.geminiKeyMasked})</span>
                )}
              </label>
              <input
                type="password"
                value={geminiKey}
                onChange={(e) => setGeminiKey(e.target.value)}
                placeholder={
                  settings.hasGeminiKey
                    ? "Để trống nếu giữ key cũ, hoặc dán key mới..."
                    : "AIzaSy..."
                }
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label className="text-xs font-bold text-slate-700">Gemini Model</label>
              <input
                value={geminiModel}
                onChange={(e) => setGeminiModel(e.target.value)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
          </div>
        )}

        {provider === "openai" && (
          <div className="grid grid-cols-1 gap-3 rounded-xl bg-slate-50 p-4 sm:grid-cols-3">
            <div>
              <label className="text-xs font-bold text-slate-700">
                OpenAI API Key{" "}
                {settings.hasOpenaiKey && (
                  <span className="text-emerald-700">({settings.openaiKeyMasked})</span>
                )}
              </label>
              <input
                type="password"
                value={openaiKey}
                onChange={(e) => setOpenaiKey(e.target.value)}
                placeholder={settings.hasOpenaiKey ? "Giữ nguyên nếu để trống" : "sk-..."}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label className="text-xs font-bold text-slate-700">Base URL</label>
              <input
                value={openaiBaseUrl}
                onChange={(e) => setOpenaiBaseUrl(e.target.value)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label className="text-xs font-bold text-slate-700">Model</label>
              <input
                value={openaiModel}
                onChange={(e) => setOpenaiModel(e.target.value)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
          </div>
        )}

        {provider === "ollama" && (
          <div className="grid grid-cols-1 gap-3 rounded-xl bg-slate-50 p-4 sm:grid-cols-2">
            <div>
              <label className="text-xs font-bold text-slate-700">Ollama Server URL</label>
              <input
                value={ollamaUrl}
                onChange={(e) => setOllamaUrl(e.target.value)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
            <div>
              <label className="text-xs font-bold text-slate-700">Ollama Model</label>
              <input
                value={ollamaModel}
                onChange={(e) => setOllamaModel(e.target.value)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>
          </div>
        )}

        {/* Voice & PIN */}
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div>
            <label className="text-xs font-bold text-slate-700">Giọng mặc định</label>
            <select
              value={defaultAccent}
              onChange={(e) => setDefaultAccent(e.target.value as "en-US" | "en-GB")}
              className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
            >
              <option value="en-US">Anh - Mỹ (en-US)</option>
              <option value="en-GB">Anh - Anh (en-GB)</option>
            </select>
          </div>
          <div>
            <label className="text-xs font-bold text-slate-700">
              Tốc độ đọc mặc định ({defaultSpeed.toFixed(2)}x)
            </label>
            <input
              type="range"
              min="0.7"
              max="1.3"
              step="0.05"
              value={defaultSpeed}
              onChange={(e) => setDefaultSpeed(parseFloat(e.target.value))}
              className="mt-3 w-full"
            />
          </div>
          <div>
            <label className="text-xs font-bold text-slate-700">
              Mã PIN Phụ huynh {settings.hasParentPin ? "(Đang bật)" : "(Chưa đặt)"}
            </label>
            <div className="mt-1 flex gap-2">
              <input
                type="password"
                value={newPin}
                onChange={(e) => setNewPin(e.target.value)}
                placeholder="Đặt mã PIN mới..."
                className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
              {settings.hasParentPin && (
                <button
                  type="button"
                  onClick={() => handleSave(true)}
                  className="shrink-0 rounded-xl border border-rose-200 px-3 text-xs font-bold text-rose-700 hover:bg-rose-50 cursor-pointer"
                >
                  Xóa PIN
                </button>
              )}
            </div>
          </div>
        </div>

        {statusMsg && (
          <div
            className={`flex items-center gap-2 rounded-xl px-4 py-3 text-sm font-semibold ${
              statusMsg.ok
                ? "bg-emerald-50 text-emerald-800 border border-emerald-200"
                : "bg-rose-50 text-rose-800 border border-rose-200"
            }`}
          >
            <CheckCircle2 className="h-4 w-4 shrink-0" />
            <span>{statusMsg.text}</span>
          </div>
        )}

        <div className="flex flex-wrap gap-3">
          <button
            onClick={() => handleSave(false)}
            disabled={saving}
            className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-bold text-white hover:bg-indigo-700 disabled:opacity-60 cursor-pointer"
          >
            <Save className="h-4 w-4" />
            {saving ? "Đang lưu..." : "Lưu cài đặt"}
          </button>
          <button
            onClick={handleTest}
            disabled={testing}
            className="inline-flex items-center gap-2 rounded-xl border border-slate-300 bg-white px-5 py-2.5 text-sm font-bold text-slate-700 hover:bg-slate-50 disabled:opacity-60 cursor-pointer"
          >
            <Wifi className="h-4 w-4 text-sky-600" />
            {testing ? "Đang kiểm tra..." : "Kiểm tra kết nối AI"}
          </button>
        </div>
      </div>

      {/* Dual-Engine TTS Studio (Native English Neural + VieNeu-TTS 48kHz + Cache) */}
      <div className={`border border-slate-200 bg-white p-6 shadow-sm space-y-5 ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="flex items-center gap-2 text-base font-bold text-slate-900">
              <Volume2 className="h-5 w-5 text-emerald-600" />
              Động cơ Giọng đọc Kép (Dual-Engine TTS Studio • v2.0)
            </h3>
            <p className="text-xs text-slate-600 mt-0.5">
              Tách biệt 2 động cơ: Giọng Tiếng Anh Bản Xứ Neural (Mỹ/Anh/Úc) + Giọng Tiếng Việt VieNeu-TTS 48kHz, kèm bộ nhớ đệm 2 lớp giúp đổi tốc độ 0.75x trong 0ms.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-1.5 text-[11px] font-bold">
            <span className="rounded-full bg-sky-50 px-2.5 py-1 text-sky-800 border border-sky-200">
              EN: {ttsProviderEn}
            </span>
            <span className="rounded-full bg-emerald-50 px-2.5 py-1 text-emerald-800 border border-emerald-200">
              VI: {ttsProviderVi} {engineStatus?.vieneuReady ? "• Ready" : ""}
            </span>
            {engineStatus && (
              <span className="rounded-full bg-slate-100 px-2.5 py-1 text-slate-700 border border-slate-200">
                Cache: {engineStatus.cacheEntries} câu ({engineStatus.cacheSizeMb} MB)
              </span>
            )}
          </div>
        </div>

        {/* Dual Engine Cards */}
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          {/* Card 1: English Native Voices */}
          <div className="rounded-2xl border border-sky-200 bg-sky-50/50 p-4 space-y-3">
            <div className="flex items-center justify-between">
              <div className="text-sm font-extrabold text-sky-950">
                🇬🇧 Giọng Tiếng Anh Bản Xứ (EN)
              </div>
              <span className="rounded-md bg-white px-2 py-0.5 text-[11px] font-bold text-sky-700 border border-sky-200">
                0đ API Key
              </span>
            </div>

            <div>
              <label className="text-xs font-bold text-slate-700">Động cơ Tiếng Anh</label>
              <select
                value={ttsProviderEn}
                onChange={(e) => {
                  const next = e.target.value as TtsProviderKind;
                  setTtsProviderEn(next);
                  setTtsProvider(next);
                }}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm font-semibold"
              >
                <option value="edge_native">Edge Neural Bản Xứ (Mỹ/Anh/Úc • Miễn phí)</option>
                <option value="openai">OpenAI Neural TTS (Cần OpenAI API Key)</option>
                <option value="vieneu_local">VieNeu-TTS Local (Song ngữ)</option>
                <option value="vieneu_cloud">VieNeu Cloud API</option>
                <option value="webspeech">Windows Web Speech API</option>
              </select>
            </div>

            {ttsProviderEn === "edge_native" && (
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Chọn giọng Bản Xứ ({nativeVoices.filter((v) => v.locale.startsWith("en-")).length || 12} giọng Mỹ/Anh/Úc)
                </label>
                <select
                  value={nativeVoiceEn}
                  onChange={(e) => setNativeVoiceEn(e.target.value)}
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                >
                  <option value="auto">
                    ★ Tự động chọn thông minh theo Cấp học & Giọng ({defaultAccent})
                  </option>
                  {nativeVoices
                    .filter((v) => v.locale.startsWith("en-"))
                    .map((v) => (
                      <option key={v.id} value={v.id}>
                        {v.featured ? "★ " : ""}[{v.accentLabel} • {v.gender} • {v.recommendedLevel.toUpperCase()}] {v.name}
                      </option>
                    ))}
                </select>
              </div>
            )}

            <button
              type="button"
              onClick={() => void handlePreviewVoice("en")}
              className="inline-flex items-center gap-1.5 rounded-xl border border-sky-300 bg-white px-3.5 py-2 text-xs font-bold text-sky-900 hover:bg-sky-100 cursor-pointer"
            >
              <Play className="h-3.5 w-3.5 text-sky-600" />
              Nghe thử giọng Anh bản xứ
            </button>
          </div>

          {/* Card 2: Vietnamese VieNeu-TTS 48kHz */}
          <div className="rounded-2xl border border-emerald-200 bg-emerald-50/50 p-4 space-y-3">
            <div className="flex items-center justify-between">
              <div className="text-sm font-extrabold text-emerald-950">
                🇻🇳 Giọng Tiếng Việt Hướng Dẫn (VI)
              </div>
              <span
                className={`rounded-md px-2 py-0.5 text-[11px] font-bold border ${
                  engineStatus?.vieneuReady
                    ? "bg-emerald-100 text-emerald-800 border-emerald-300"
                    : "bg-white text-slate-600 border-slate-200"
                }`}
              >
                {engineStatus?.vieneuReady
                  ? "VieNeu 48kHz Ready"
                  : engineStatus?.vieneuRunning
                    ? "Đang nạp model..."
                    : "Dự phòng Edge VI"}
              </span>
            </div>

            <div>
              <label className="text-xs font-bold text-slate-700">Động cơ Tiếng Việt</label>
              <select
                value={ttsProviderVi}
                onChange={(e) => handleSelectTtsProvider(e.target.value as TtsProviderKind)}
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm font-semibold"
              >
                <option value="vieneu_local">VieNeu-TTS Local 48kHz (Tự dự phòng Edge VI)</option>
                <option value="vieneu_cloud">VieNeu Cloud API (api.vieneu.io)</option>
                <option value="edge_native">Edge Neural Tiếng Việt (Hoài My / Nam Minh)</option>
                <option value="webspeech">Windows Web Speech (vi-VN)</option>
              </select>
            </div>

            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Giọng Tiếng Việt ({vieneuVoices.length || 25} giọng)
                </label>
                <select
                  value={vieneuVoiceVi}
                  onChange={(e) => setVieneuVoiceVi(e.target.value)}
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                >
                  {(vieneuVoices.length > 0
                    ? vieneuVoices
                    : [
                        { id: "Ngọc Huyền", name: "Ngọc Huyền", region: "Bắc", gender: "Nữ", description: "Thân thiện cho Cấp 1", featured: true },
                        { id: "Mai Anh", name: "Mai Anh", region: "Bắc", gender: "Nữ", description: "Trong trẻo tự nhiên", featured: true },
                        { id: "Hải Đăng", name: "Hải Đăng", region: "Bắc", gender: "Nam", description: "Chuẩn phát thanh viên", featured: true },
                      ]
                  ).map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.featured ? "★ " : ""}[{v.region} • {v.gender}] {v.name}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Giọng VieNeu Song ngữ (nếu chọn EN)
                </label>
                <select
                  value={vieneuVoiceEn}
                  onChange={(e) => setVieneuVoiceEn(e.target.value)}
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                >
                  {(vieneuVoices.length > 0
                    ? vieneuVoices
                    : [
                        { id: "Mai Anh", name: "Mai Anh", region: "Bắc", gender: "Nữ", description: "Trong trẻo", featured: true },
                        { id: "Hải Đăng", name: "Hải Đăng", region: "Bắc", gender: "Nam", description: "Rõ ràng", featured: true },
                      ]
                  ).map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.featured ? "★ " : ""}[{v.region} • {v.gender}] {v.name}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <label className="flex items-center gap-2 text-xs font-bold text-emerald-950 cursor-pointer">
              <input
                type="checkbox"
                checked={autoStartVieneu}
                onChange={(e) => setAutoStartVieneu(e.target.checked)}
                className="h-4 w-4 rounded border-emerald-400 text-emerald-600"
              />
              <span>Tự động khởi chạy & nạp sẵn VieNeu-TTS khi mở app (tự tắt khi thoát)</span>
            </label>
          </div>
        </div>

        {/* VieNeu Path & Cloud Config */}
        {(ttsProviderVi === "vieneu_local" ||
          ttsProviderVi === "vieneu_cloud" ||
          ttsProviderEn === "vieneu_local" ||
          ttsProviderEn === "vieneu_cloud") && (
          <div className="grid grid-cols-1 gap-3 rounded-xl bg-slate-50 p-4 border border-slate-200 sm:grid-cols-2">
            <div>
              <label className="text-xs font-bold text-slate-700">
                VieNeu Endpoint URL (OpenAI Speech `/v1`)
              </label>
              <input
                value={vieneuBaseUrl}
                onChange={(e) => setVieneuBaseUrl(e.target.value)}
                placeholder="http://127.0.0.1:8000/v1"
                className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
              />
            </div>

            {ttsProviderVi === "vieneu_cloud" || ttsProviderEn === "vieneu_cloud" ? (
              <div>
                <label className="text-xs font-bold text-slate-700">
                  VieNeu Cloud API Key{" "}
                  {settings.hasVieneuKey && (
                    <span className="text-emerald-700">({settings.vieneuKeyMasked})</span>
                  )}
                </label>
                <input
                  type="password"
                  value={vieneuKey}
                  onChange={(e) => setVieneuKey(e.target.value)}
                  placeholder={settings.hasVieneuKey ? "Giữ key cũ nếu để trống..." : "vn-..."}
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                />
              </div>
            ) : (
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Thư mục VieNeu-TTS cục bộ
                </label>
                <input
                  value={vieneuRepoPath}
                  onChange={(e) => setVieneuRepoPath(e.target.value)}
                  placeholder="D:\VieNeu-TTS"
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                />
              </div>
            )}
          </div>
        )}

        {ttsStatusMsg && (
          <div
            className={`flex items-center gap-2 rounded-xl px-4 py-3 text-sm font-semibold ${
              ttsStatusMsg.ok
                ? "bg-emerald-50 text-emerald-800 border border-emerald-200"
                : "bg-amber-50 text-amber-900 border border-amber-200"
            }`}
          >
            <CheckCircle2 className="h-4 w-4 shrink-0" />
            <span>{ttsStatusMsg.text}</span>
          </div>
        )}

        <div className="flex flex-wrap gap-2.5">
          <button
            type="button"
            onClick={() => void handleSave(false)}
            disabled={saving}
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-bold text-white hover:bg-indigo-700 disabled:opacity-60 cursor-pointer"
          >
            <Save className="h-3.5 w-3.5" />
            Lưu cấu hình TTS
          </button>

          <button
            type="button"
            onClick={handleTestTts}
            disabled={ttsTesting}
            className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 px-4 py-2 text-xs font-bold text-white hover:bg-emerald-700 disabled:opacity-60 cursor-pointer"
          >
            <Wifi className="h-4 w-4" />
            {ttsTesting ? "Đang kiểm tra TTS..." : "Kiểm tra kết nối TTS"}
          </button>

          {(ttsProviderVi === "vieneu_local" || ttsProviderEn === "vieneu_local") && (
            <button
              type="button"
              onClick={handleStartVieneuServer}
              disabled={startingServer}
              className="inline-flex items-center gap-2 rounded-xl border border-emerald-300 bg-emerald-50 px-4 py-2 text-xs font-bold text-emerald-900 hover:bg-emerald-100 disabled:opacity-60 cursor-pointer"
            >
              <Server className="h-4 w-4" />
              {startingServer ? "Đang khởi động..." : "Khởi động & Nạp sẵn VieNeu-TTS"}
            </button>
          )}

          <button
            type="button"
            onClick={() => void handlePreviewVoice("vi")}
            className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
          >
            <Play className="h-3.5 w-3.5 text-emerald-600" />
            Nghe thử giọng Việt
          </button>

          <button
            type="button"
            onClick={() => void handlePreviewBilingual()}
            className="inline-flex items-center gap-1.5 rounded-xl border border-indigo-300 bg-indigo-50 px-3.5 py-2 text-xs font-bold text-indigo-900 hover:bg-indigo-100 cursor-pointer"
          >
            <Play className="h-3.5 w-3.5 text-indigo-600" />
            Nghe thử Song ngữ (Việt + Anh)
          </button>

          <button
            type="button"
            onClick={() => void handleClearCache()}
            className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-slate-700 hover:bg-rose-50 hover:text-rose-700 cursor-pointer"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Dọn Cache ({engineStatus?.cacheEntries ?? 0})
          </button>
        </div>
      </div>

      {/* Sync / Export-Import Profile JSON & Base64 Sync Code */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-4 ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div>
            <h3 className="text-base font-bold text-slate-900">
              Sao lưu, Đồng bộ Tiến độ (Desktop ↔ Mobile) & Bảo mật
            </h3>
            <p className="text-xs text-slate-600 mt-0.5">
              Xuất toàn bộ XP, thẻ từ vựng SRS, lịch sử bài làm và bài viết của{" "}
              <strong>{profile.name}</strong> ra tệp JSON hoặc <strong>Mã đồng bộ nhanh (Sync Code)</strong> để dán qua Zalo/Ghi chú giữa máy tính và điện thoại.
            </p>
          </div>
          <span className="inline-flex items-center gap-1 rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-1 text-[11px] font-bold text-emerald-800">
            <Shield className="h-3.5 w-3.5" />
            {isTauriRuntime()
              ? "Desktop SQLite • PIN SHA-256 + CSP"
              : "Mobile PWA • Lưu cục bộ an toàn"}
          </span>
        </div>

        <div className="rounded-xl border border-slate-200 bg-slate-50 px-3.5 py-2.5 text-xs text-slate-700 leading-relaxed">
          {isTauriRuntime() ? (
            <span>
              <strong>Bảo mật Desktop:</strong> Toàn bộ dữ liệu học sinh lưu cục bộ trong SQLite có chỉ mục tối ưu; Mã PIN phụ huynh được băm <code>SHA-256 + salt</code>; API Key nằm hoàn toàn tại Rust backend và không lộ ra giao diện WebView.
            </span>
          ) : (
            <span>
              <strong>Lưu ý Mobile PWA:</strong> Dữ liệu đang lưu tại <code>localStorage</code> của trình duyệt trên thiết bị này. Phụ huynh nên xuất tệp JSON hoặc sao chép Mã đồng bộ định kỳ để tránh mất dữ liệu khi dọn bộ nhớ trình duyệt.
            </span>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <button
            type="button"
            onClick={async () => {
              try {
                const bundle = await api.exportProfileBundle(profile.id);
                const blob = new Blob([JSON.stringify(bundle, null, 2)], {
                  type: "application/json",
                });
                const url = URL.createObjectURL(blob);
                const a = document.createElement("a");
                const safeName = profile.name.replace(/[^\w\u00C0-\u024F-]+/g, "_");
                a.href = url;
                a.download = `BrightPath-${safeName}-${new Date().toISOString().slice(0, 10)}.json`;
                a.click();
                URL.revokeObjectURL(url);
                setStatusMsg({
                  ok: true,
                  text: `Đã xuất ${bundle.vocabCards.length} thẻ SRS & ${bundle.activityLogs.length} hoạt động!`,
                });
              } catch (e) {
                setStatusMsg({ ok: false, text: String(e) });
              }
            }}
            className="inline-flex min-h-[42px] items-center gap-2 rounded-xl bg-sky-600 px-4 py-2 text-xs font-bold text-white hover:bg-sky-700 cursor-pointer"
          >
            <Download className="h-4 w-4" />
            Xuất file tiến độ (.json)
          </button>

          <button
            type="button"
            onClick={async () => {
              try {
                const bundle = await api.exportProfileBundle(profile.id);
                const code = encodeUtf8Base64(JSON.stringify(bundle));
                await navigator.clipboard.writeText(code);
                setSyncCopied(true);
                window.setTimeout(() => setSyncCopied(false), 3000);
                setStatusMsg({
                  ok: true,
                  text: `Đã sao chép Mã đồng bộ (${Math.round(code.length / 1024) || 1} KB)! Dán mã này sang thiết bị khác để khôi phục.`,
                });
              } catch (e) {
                setStatusMsg({ ok: false, text: `Không sao chép được mã đồng bộ: ${String(e)}` });
              }
            }}
            className="inline-flex min-h-[42px] items-center gap-2 rounded-xl border border-indigo-200 bg-indigo-50 px-4 py-2 text-xs font-bold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
          >
            <Copy className="h-4 w-4" />
            {syncCopied ? "Đã sao chép Mã đồng bộ!" : "Sao chép Mã đồng bộ (Sync Code)"}
          </button>

          <label className="inline-flex min-h-[42px] items-center gap-2 rounded-xl border border-slate-300 bg-slate-50 px-4 py-2 text-xs font-bold text-slate-700 hover:bg-slate-100 cursor-pointer">
            <Upload className="h-4 w-4 text-emerald-600" />
            <span>Nhập file tiến độ (.json)</span>
            <input
              type="file"
              accept=".json,application/json"
              className="hidden"
              onChange={async (e) => {
                const file = e.target.files?.[0];
                e.target.value = "";
                if (!file) return;
                try {
                  const jsonText = await file.text();
                  const imported = await api.importProfileBundle(jsonText);
                  onProfilesChanged();
                  setStatusMsg({
                    ok: true,
                    text: `Đã đồng bộ hồ sơ "${imported.name}" (${imported.xp} XP)!`,
                  });
                } catch (err) {
                  setStatusMsg({ ok: false, text: String(err) });
                }
              }}
            />
          </label>
        </div>

        {/* Paste Sync Code Box */}
        <div className="flex flex-col gap-2 sm:flex-row">
          <input
            type="text"
            value={syncCodeInput}
            onChange={(e) => setSyncCodeInput(e.target.value)}
            placeholder="Dán Mã đồng bộ BP2:... từ máy tính hoặc điện thoại khác vào đây"
            className="flex-1 rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs font-mono"
          />
          <button
            type="button"
            disabled={!syncCodeInput.trim()}
            onClick={async () => {
              try {
                const jsonText = decodeUtf8Base64(syncCodeInput);
                const imported = await api.importProfileBundle(jsonText);
                setSyncCodeInput("");
                onProfilesChanged();
                setStatusMsg({
                  ok: true,
                  text: `Đã nhập Mã đồng bộ thành công cho hồ sơ "${imported.name}" (${imported.xp} XP)!`,
                });
              } catch (err) {
                setStatusMsg({ ok: false, text: `Mã đồng bộ không hợp lệ: ${String(err)}` });
              }
            }}
            className="shrink-0 rounded-xl bg-emerald-600 px-4 py-2 text-xs font-bold text-white hover:bg-emerald-700 disabled:opacity-50 cursor-pointer"
          >
            Nhập từ Mã đồng bộ
          </button>
        </div>
      </div>

      {/* Manage Profiles */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <h3 className="text-base font-bold text-slate-900">
          Quản lý hồ sơ học sinh ({profiles.length})
        </h3>
        <div className="mt-3 grid grid-cols-1 gap-2.5 sm:grid-cols-3">
          {profiles.map((p) => (
            <div
              key={p.id}
              className="flex items-center justify-between rounded-xl border border-slate-200 bg-slate-50 p-3"
            >
              <div>
                <div className="font-bold text-slate-900">
                  {p.avatar} {p.name}
                </div>
                <div className="text-xs text-slate-500">
                  Lớp {p.grade} ({p.schoolLevel.toUpperCase()}) • {p.cefrLevel} • {p.xp} XP
                </div>
              </div>
              {profiles.length > 1 && (
                <button
                  onClick={() => handleDeleteProfile(p.id)}
                  className="text-slate-400 hover:text-rose-600 cursor-pointer"
                  title="Xóa hồ sơ"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              )}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}


import { useEffect, useState } from "react";
import {
  CheckCircle2,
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
import { speakText } from "../services/audio";
import { LEVEL_THEMES } from "../theme";
import type {
  AiProviderKind,
  AiSettingsPublic,
  ProgressOverview,
  StudentProfile,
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
    settings.ttsProvider || "webspeech"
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
    setTtsProvider(settings.ttsProvider || "webspeech");
    setVieneuBaseUrl(settings.vieneuBaseUrl || "http://127.0.0.1:8000/v1");
    setVieneuVoiceEn(settings.vieneuVoiceEn || "Mai Anh");
    setVieneuVoiceVi(settings.vieneuVoiceVi || "Ngọc Huyền");
    setVieneuRepoPath(settings.vieneuRepoPath || "D:\\VieNeu-TTS");
  }, [settings]);

  useEffect(() => {
    api
      .listVieneuVoices()
      .then((list) => setVieneuVoices(list))
      .catch(() => {
        // Ignore offline/init noise
      });
  }, [settings.ttsProvider, settings.vieneuBaseUrl]);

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
    setTtsProvider(next);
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
      const voices = await api.listVieneuVoices().catch(() => []);
      if (voices.length > 0) setVieneuVoices(voices);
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
      const voices = await api.listVieneuVoices().catch(() => []);
      if (voices.length > 0) setVieneuVoices(voices);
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

      {/* TTS Studio (VieNeu-TTS + Neural Speech Config) */}
      <div className={`border border-slate-200 bg-white p-6 shadow-sm space-y-5 ${theme.cardRadius}`}>
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="flex items-center gap-2 text-base font-bold text-slate-900">
              <Volume2 className="h-5 w-5 text-emerald-600" />
              Động cơ Giọng đọc Chuẩn (TTS Studio • VieNeu-TTS 48kHz)
            </h3>
            <p className="text-xs text-slate-600 mt-0.5">
              Tách biệt hoàn toàn với động cơ LLM. Hỗ trợ giọng đọc song ngữ Anh – Việt tự nhiên 48kHz từ VieNeu-TTS v3 Turbo ({vieneuVoices.length || 25} giọng preset).
            </p>
          </div>
          <span className="rounded-full bg-emerald-50 px-3 py-1 text-xs font-bold text-emerald-800 border border-emerald-200">
            Active TTS: {ttsProvider}
          </span>
        </div>

        <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-4">
          {(
            [
              ["webspeech", "Web Speech API", "Tích hợp sẵn • 0 cài đặt"],
              ["vieneu_local", "VieNeu-TTS Local", "48kHz ONNX • Chuẩn & Miễn phí"],
              ["vieneu_cloud", "VieNeu Cloud API", "api.vieneu.io • Nhẹ máy"],
              ["openai", "OpenAI Neural TTS", "Dùng chung OpenAI API Key"],
            ] as const
          ).map(([id, title, desc]) => (
            <button
              key={id}
              type="button"
              onClick={() => handleSelectTtsProvider(id)}
              className={`rounded-xl border p-3 text-left transition cursor-pointer ${
                ttsProvider === id
                  ? "border-emerald-600 bg-emerald-50 ring-1 ring-emerald-600"
                  : "border-slate-200 bg-slate-50 hover:bg-slate-100"
              }`}
            >
              <div className="text-sm font-bold text-slate-900">{title}</div>
              <div className="text-xs text-slate-500">{desc}</div>
            </button>
          ))}
        </div>

        {(ttsProvider === "vieneu_local" || ttsProvider === "vieneu_cloud") && (
          <div className="space-y-4 rounded-xl bg-slate-50 p-4 border border-slate-200">
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Giọng Tiếng Việt / Giảng bài ({vieneuVoices.length || 25} giọng)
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
                      {v.featured ? "★ " : ""}[{v.region} • {v.gender}] {v.name} — {v.description}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Giọng Tiếng Anh / Song ngữ
                </label>
                <select
                  value={vieneuVoiceEn}
                  onChange={(e) => setVieneuVoiceEn(e.target.value)}
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                >
                  {(vieneuVoices.length > 0
                    ? vieneuVoices
                    : [
                        { id: "Mai Anh", name: "Mai Anh", region: "Bắc", gender: "Nữ", description: "Trong trẻo dễ nghe", featured: true },
                        { id: "Hải Đăng", name: "Hải Đăng", region: "Bắc", gender: "Nam", description: "Rõ ràng chuẩn mực", featured: true },
                        { id: "Ngọc Huyền", name: "Ngọc Huyền", region: "Bắc", gender: "Nữ", description: "Nhẹ nhàng thân thiện", featured: true },
                      ]
                  ).map((v) => (
                    <option key={v.id} value={v.id}>
                      {v.featured ? "★ " : ""}[{v.region} • {v.gender}] {v.name} ({v.id})
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div>
                <label className="text-xs font-bold text-slate-700">
                  VieNeu Endpoint URL (OpenAI Speech `/v1`)
                </label>
                <input
                  value={vieneuBaseUrl}
                  onChange={(e) => setVieneuBaseUrl(e.target.value)}
                  placeholder="http://localhost:8000/v1"
                  className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                />
              </div>

              {ttsProvider === "vieneu_local" ? (
                <div>
                  <label className="text-xs font-bold text-slate-700">
                    Thư mục mã nguồn VieNeu-TTS cục bộ
                  </label>
                  <input
                    value={vieneuRepoPath}
                    onChange={(e) => setVieneuRepoPath(e.target.value)}
                    placeholder="D:\VieNeu-TTS"
                    className="mt-1 w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm"
                  />
                </div>
              ) : (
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
              )}
            </div>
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
            onClick={handleTestTts}
            disabled={ttsTesting}
            className="inline-flex items-center gap-2 rounded-xl bg-emerald-600 px-4 py-2 text-xs font-bold text-white hover:bg-emerald-700 disabled:opacity-60 cursor-pointer"
          >
            <Wifi className="h-4 w-4" />
            {ttsTesting ? "Đang kiểm tra TTS..." : "Kiểm tra kết nối TTS"}
          </button>

          {ttsProvider === "vieneu_local" && (
            <button
              type="button"
              onClick={handleStartVieneuServer}
              disabled={startingServer}
              className="inline-flex items-center gap-2 rounded-xl border border-emerald-300 bg-emerald-50 px-4 py-2 text-xs font-bold text-emerald-900 hover:bg-emerald-100 disabled:opacity-60 cursor-pointer"
            >
              <Server className="h-4 w-4" />
              {startingServer ? "Đang khởi động..." : "Khởi động VieNeu-TTS Server"}
            </button>
          )}

          <button
            type="button"
            onClick={() => void handlePreviewVoice("en")}
            className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
          >
            <Play className="h-3.5 w-3.5 text-sky-600" />
            Nghe thử giọng Anh
          </button>

          <button
            type="button"
            onClick={() => void handlePreviewVoice("vi")}
            className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-3.5 py-2 text-xs font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
          >
            <Play className="h-3.5 w-3.5 text-emerald-600" />
            Nghe thử giọng Việt
          </button>
        </div>
      </div>

      {/* Sync / Export-Import Profile JSON */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm space-y-3 ${theme.cardRadius}`}>
        <h3 className="text-base font-bold text-slate-900">
          Sao lưu & Đồng bộ Tiến độ (Desktop ↔ Mobile JSON)
        </h3>
        <p className="text-xs text-slate-600">
          Xuất toàn bộ XP, thẻ từ vựng SRS, lịch sử bài làm và bài viết của{" "}
          <strong>{profile.name}</strong> ra tệp JSON để chuyển mượt giữa máy tính Windows và điện thoại Mobile PWA.
        </p>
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


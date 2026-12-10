import { buildOfflineGrammarExplanation } from "./grammar";
import {
  buildCustomGuidedTrackWeb,
  evaluateGuidedTurnOfflineWeb,
} from "./guidedTutor";
import type {
  AchievementBadge,
  ActivityLog,
  AddMistakeNoteInput,
  AddVocabInput,
  AiSettingsPublic,
  AssessmentAttemptRecord,
  BenchmarkAssessment,
  ChatMessageRecord,
  CompetencyReport,
  CompetencySnapshot,
  CompleteGuidedTutorInput,
  CreateCustomRoleplayInput,
  CreateProfileInput,
  DailyActivityPoint,
  DailyQuestItem,
  GrammarAttemptInput,
  GrammarAttemptRecord,
  GrammarExercise,
  GrammarMistakeExplainResponse,
  GrammarProgressItem,
  GrammarTopic,
  GuidedTutorSessionRecord,
  GuidedTutorSessionStartResponse,
  GuidedTutorSummary,
  GuidedTutorTrack,
  GuidedTutorTurnInput,
  GuidedTutorTurnResponse,
  GuidedTutorWordScore,
  LessonProgressItem,
  LessonRecord,
  MascotProfileConfig,
  MistakeNoteRecord,
  NativeVoiceInfo,
  PlacementQuestion,
  ProfileExportBundle,
  ProgressOverview,
  PronunciationFeedback,
  ReadingWordLookup,
  RoleplayHint,
  RoleplaySessionSummary,
  RoleplayTurnResponse,
  SchoolLevel,
  SkillDiagnosticItem,
  SkillKind,
  SkillStat,
  StartGuidedTutorInput,
  StudentProfile,
  SubmitAssessmentInput,
  TtsAudioResponse,
  TtsEngineStatus,
  TtsProviderKind,
  UpdateAiSettingsInput,
  VieneuVoiceInfo,
  VocabCard,
  VoiceRole,
  WritingFeedback,
  WritingSubmissionRecord,
} from "../types";

interface StoredAiSettings {
  provider: "offline" | "gemini" | "openai" | "ollama";
  geminiApiKey: string;
  geminiModel: string;
  openaiApiKey: string;
  openaiBaseUrl: string;
  openaiModel: string;
  ollamaUrl: string;
  ollamaModel: string;
  defaultAccent: "en-US" | "en-GB";
  defaultSpeed: number;
  parentPin: string;
  ttsProvider: TtsProviderKind;
  vieneuBaseUrl: string;
  vieneuApiKey: string;
  vieneuVoiceEn: string;
  vieneuVoiceVi: string;
  vieneuRepoPath: string;
  ttsProviderEn: TtsProviderKind;
  ttsProviderVi: TtsProviderKind;
  nativeVoiceEn: string;
  autoStartVieneu: boolean;
}

interface WebSeedBundle {
  lessons: LessonRecord[];
  placementQuestions: PlacementQuestion[];
  benchmarkAssessments: BenchmarkAssessment[];
  starterVocab: Record<SchoolLevel, AddVocabInput[]>;
  vieneuVoices: VieneuVoiceInfo[];
  nativeEnglishVoices?: NativeVoiceInfo[];
  guidedTutorTracks?: GuidedTutorTrack[];
  grammarTopics?: GrammarTopic[];
  gradeVocabPacks?: Record<string, AddVocabInput[]>;
}

let cachedSeedPromise: Promise<WebSeedBundle> | null = null;
async function loadSeed(): Promise<WebSeedBundle> {
  if (!cachedSeedPromise) {
    cachedSeedPromise = import("./webSeedData.json").then(
      (mod) => (mod.default ?? mod) as unknown as WebSeedBundle
    );
  }
  return cachedSeedPromise;
}

const KEYS = {
  profiles: "bp_pwa_profiles_v1",
  settings: "bp_pwa_settings_v1",
  vocab: "bp_pwa_vocab_v1",
  logs: "bp_pwa_logs_v1",
  customLessons: "bp_pwa_custom_lessons_v1",
  chat: "bp_pwa_chat_v1",
  writing: "bp_pwa_writing_v1",
  assessments: "bp_pwa_assessments_v1",
  mistakes: "bp_pwa_mistakes_v1",
  snapshots: "bp_pwa_snapshots_v1",
  mascot: "bp_pwa_mascot_v1",
  tutorSessions: "bp_pwa_guided_tutor_sessions_v1",
  customTutorTracks: "bp_pwa_guided_tutor_custom_tracks_v1",
  grammarAttempts: "bp_pwa_grammar_attempts_v1",
};

const UNSAFE_WORDS = [
  "heroin",
  "cocaine",
  "meth",
  "ma túy",
  "ma tuy",
  "suicide",
  "tự tử",
  "kill",
  "murder",
  "porn",
  "sex",
  "bomb",
  "gun",
];

function isSafeText(text: string): boolean {
  const lower = text.toLowerCase();
  return !UNSAFE_WORDS.some((w) => {
    if (w.includes(" ")) return lower.includes(w);
    const re = new RegExp(`(^|[^a-z0-9])${w}([^a-z0-9]|$)`, "i");
    return re.test(lower);
  });
}

function readJson<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

function writeJson<T>(key: string, val: T): void {
  localStorage.setItem(key, JSON.stringify(val));
}

function makeId(prefix: string): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

function maskSecret(s: string): string {
  const t = s.trim();
  if (!t) return "";
  if (t.length <= 6) return "******";
  return `••••••${t.slice(-4)}`;
}

function defaultStoredSettings(): StoredAiSettings {
  return {
    provider: "offline",
    geminiApiKey: "",
    geminiModel: "gemini-2.5-flash",
    openaiApiKey: "",
    openaiBaseUrl: "https://api.openai.com/v1",
    openaiModel: "gpt-4o-mini",
    ollamaUrl: "http://localhost:11434",
    ollamaModel: "llama3.1:8b",
    defaultAccent: "en-US",
    defaultSpeed: 1.0,
    parentPin: "",
    ttsProvider: "webspeech",
    vieneuBaseUrl: "http://127.0.0.1:8000/v1",
    vieneuApiKey: "",
    vieneuVoiceEn: "Mai Anh",
    vieneuVoiceVi: "Ngọc Huyền",
    vieneuRepoPath: "D:\\VieNeu-TTS",
    ttsProviderEn: "edge_native",
    ttsProviderVi: "vieneu_local",
    nativeVoiceEn: "auto",
    autoStartVieneu: true,
  };
}

function toPublicSettings(s: StoredAiSettings): AiSettingsPublic {
  return {
    provider: s.provider,
    geminiKeyMasked: maskSecret(s.geminiApiKey),
    hasGeminiKey: Boolean(s.geminiApiKey.trim()),
    geminiModel: s.geminiModel,
    openaiKeyMasked: maskSecret(s.openaiApiKey),
    hasOpenaiKey: Boolean(s.openaiApiKey.trim()),
    openaiBaseUrl: s.openaiBaseUrl,
    openaiModel: s.openaiModel,
    ollamaUrl: s.ollamaUrl,
    ollamaModel: s.ollamaModel,
    defaultAccent: s.defaultAccent,
    defaultSpeed: s.defaultSpeed,
    hasParentPin: Boolean(s.parentPin.trim()),
    ttsProvider: s.ttsProvider,
    vieneuBaseUrl: s.vieneuBaseUrl,
    vieneuKeyMasked: maskSecret(s.vieneuApiKey),
    hasVieneuKey: Boolean(s.vieneuApiKey.trim()),
    vieneuVoiceEn: s.vieneuVoiceEn,
    vieneuVoiceVi: s.vieneuVoiceVi,
    vieneuRepoPath: s.vieneuRepoPath,
    ttsProviderEn: s.ttsProviderEn,
    ttsProviderVi: s.ttsProviderVi,
    nativeVoiceEn: s.nativeVoiceEn,
    autoStartVieneu: s.autoStartVieneu,
  };
}

async function seedVocabForProfile(profileId: string, level: SchoolLevel): Promise<void> {
  const seed = await loadSeed();
  const cards = readJson<VocabCard[]>(KEYS.vocab, []);
  const starters = seed.starterVocab[level] ?? seed.starterVocab.cap1 ?? [];
  const now = new Date().toISOString();
  for (const item of starters) {
    const exists = cards.some(
      (c) => c.profileId === profileId && c.word.toLowerCase() === item.word.toLowerCase()
    );
    if (!exists) {
      cards.push({
        id: makeId("voc"),
        profileId,
        word: item.word,
        phonetic: item.phonetic,
        meaningVi: item.meaningVi,
        partOfSpeech: item.partOfSpeech,
        exampleEn: item.exampleEn,
        exampleVi: item.exampleVi,
        schoolLevel: level,
        easeFactor: 2.5,
        intervalDays: 0,
        repetitions: 0,
        dueAt: now,
        lastReviewedAt: null,
      });
    }
  }
  writeJson(KEYS.vocab, cards);
}

async function ensureBootstrappedProfiles(): Promise<StudentProfile[]> {
  let profiles = readJson<StudentProfile[]>(KEYS.profiles, []);
  if (profiles.length > 0) return profiles;

  const now = new Date().toISOString();
  profiles = [
    {
      id: "starter-cap1",
      name: "Bé An (Tiểu học)",
      grade: 4,
      schoolLevel: "cap1",
      cefrLevel: "A1",
      avatar: "🐣",
      xp: 0,
      streakDays: 1,
      dailyGoalMinutes: 15,
      lastStudyDate: null,
      createdAt: now,
    },
    {
      id: "starter-cap2",
      name: "Minh Khang (THCS)",
      grade: 8,
      schoolLevel: "cap2",
      cefrLevel: "A2",
      avatar: "🚀",
      xp: 0,
      streakDays: 1,
      dailyGoalMinutes: 20,
      lastStudyDate: null,
      createdAt: now,
    },
    {
      id: "starter-cap3",
      name: "Thảo Vy (THPT)",
      grade: 11,
      schoolLevel: "cap3",
      cefrLevel: "B1",
      avatar: "🎓",
      xp: 0,
      streakDays: 1,
      dailyGoalMinutes: 25,
      lastStudyDate: null,
      createdAt: now,
    },
  ];
  writeJson(KEYS.profiles, profiles);
  for (const p of profiles) {
    await seedVocabForProfile(p.id, p.schoolLevel);
  }
  return profiles;
}

function patchStreamingWavBytes(bytes: Uint8Array): Uint8Array {
  if (
    bytes.length >= 44 &&
    bytes[0] === 0x52 &&
    bytes[1] === 0x49 &&
    bytes[2] === 0x46 &&
    bytes[3] === 0x46
  ) {
    const out = new Uint8Array(bytes);
    const view = new DataView(out.buffer);
    if (view.getUint32(4, true) === 0xffffffff) {
      view.setUint32(4, Math.max(36, out.length - 8), true);
    }
    for (let i = 12; i + 8 <= out.length; i++) {
      if (
        out[i] === 0x64 &&
        out[i + 1] === 0x61 &&
        out[i + 2] === 0x74 &&
        out[i + 3] === 0x61 &&
        view.getUint32(i + 4, true) === 0xffffffff
      ) {
        view.setUint32(i + 4, out.length - (i + 8), true);
        break;
      }
    }
    return out;
  }
  return bytes;
}

function uint8ToBase64(bytes: Uint8Array): string {
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

async function callDirectLlmJson(
  settings: StoredAiSettings,
  systemPrompt: string,
  userPrompt: string
): Promise<{ val: Record<string, unknown>; used: string } | null> {
  if (settings.provider === "gemini" && settings.geminiApiKey.trim()) {
    const url = `https://generativelanguage.googleapis.com/v1beta/models/${encodeURIComponent(
      settings.geminiModel || "gemini-2.5-flash"
    )}:generateContent?key=${encodeURIComponent(settings.geminiApiKey.trim())}`;
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        systemInstruction: { parts: [{ text: systemPrompt }] },
        contents: [{ role: "user", parts: [{ text: userPrompt }] }],
        generationConfig: { responseMimeType: "application/json" },
      }),
    });
    if (!res.ok) return null;
    const data = (await res.json()) as {
      candidates?: Array<{ content?: { parts?: Array<{ text?: string }> } }>;
    };
    const raw = data.candidates?.[0]?.content?.parts?.[0]?.text ?? "";
    try {
      return { val: JSON.parse(raw) as Record<string, unknown>, used: `gemini:${settings.geminiModel}` };
    } catch {
      return null;
    }
  }

  if (settings.provider === "openai" && settings.openaiApiKey.trim()) {
    const base = settings.openaiBaseUrl.replace(/\/+$/, "");
    const res = await fetch(`${base}/chat/completions`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${settings.openaiApiKey.trim()}`,
      },
      body: JSON.stringify({
        model: settings.openaiModel || "gpt-4o-mini",
        response_format: { type: "json_object" },
        messages: [
          { role: "system", content: systemPrompt },
          { role: "user", content: userPrompt },
        ],
      }),
    });
    if (!res.ok) return null;
    const data = (await res.json()) as {
      choices?: Array<{ message?: { content?: string } }>;
    };
    const raw = data.choices?.[0]?.message?.content ?? "";
    try {
      return { val: JSON.parse(raw) as Record<string, unknown>, used: `openai:${settings.openaiModel}` };
    } catch {
      return null;
    }
  }
  return null;
}

export const webStorageAdapter = {
  listProfiles: async (): Promise<StudentProfile[]> => ensureBootstrappedProfiles(),

  createProfile: async (input: CreateProfileInput): Promise<StudentProfile> => {
    const profiles = await ensureBootstrappedProfiles();
    const now = new Date().toISOString();
    const profile: StudentProfile = {
      id: makeId("prof"),
      name: input.name.trim(),
      grade: Math.max(1, Math.min(12, input.grade)),
      schoolLevel: input.schoolLevel,
      cefrLevel: input.cefrLevel,
      avatar: input.avatar,
      xp: 0,
      streakDays: 1,
      dailyGoalMinutes: input.dailyGoalMinutes ?? 15,
      lastStudyDate: null,
      createdAt: now,
    };
    profiles.push(profile);
    writeJson(KEYS.profiles, profiles);
    await seedVocabForProfile(profile.id, profile.schoolLevel);
    if (profile.grade <= 9) {
      await webStorageAdapter.seedGradeVocabToProfile(profile.id, profile.grade);
    }
    return profile;
  },

  deleteProfile: async (profileId: string): Promise<void> => {
    const profiles = await ensureBootstrappedProfiles();
    if (profiles.length <= 1) {
      throw new Error("Cần giữ lại ít nhất 1 hồ sơ học sinh.");
    }
    writeJson(
      KEYS.profiles,
      profiles.filter((p) => p.id !== profileId)
    );
  },

  updateProfileLevel: async (
    profileId: string,
    schoolLevel: SchoolLevel,
    cefrLevel: string
  ): Promise<StudentProfile> => {
    const profiles = await ensureBootstrappedProfiles();
    const idx = profiles.findIndex((p) => p.id === profileId);
    if (idx < 0) throw new Error("Không tìm thấy hồ sơ học sinh.");
    profiles[idx] = { ...profiles[idx], schoolLevel, cefrLevel };
    writeJson(KEYS.profiles, profiles);
    return profiles[idx];
  },

  getProgressOverview: async (profileId: string): Promise<ProgressOverview> => {
    const profiles = await ensureBootstrappedProfiles();
    const profile = profiles.find((p) => p.id === profileId) ?? profiles[0];
    const logs = readJson<ActivityLog[]>(KEYS.logs, []).filter(
      (l) => l.profileId === profile.id
    );
    const cards = readJson<VocabCard[]>(KEYS.vocab, []).filter(
      (c) => c.profileId === profile.id
    );

    const skills: SkillKind[] = ["listening", "speaking", "reading", "writing", "roleplay"];
    const skillStats: SkillStat[] = skills.map((sk) => {
      const items = logs.filter((l) => l.skill === sk);
      const avg =
        items.length > 0
          ? Math.round(items.reduce((a, b) => a + b.score, 0) / items.length)
          : 0;
      return { skill: sk, completedCount: items.length, averageScore: avg };
    });

    const nowIso = new Date().toISOString();
    const masteredVocab = cards.filter((c) => c.repetitions >= 2).length;
    const dueVocab = cards.filter((c) => c.dueAt <= nowIso).length;
    const totalSecs = logs.reduce((a, b) => a + b.durationSeconds, 0);

    const dailyActivity: DailyActivityPoint[] = [];
    for (let offset = 13; offset >= 0; offset--) {
      const d = new Date(Date.now() - offset * 86400000).toISOString().slice(0, 10);
      const dayLogs = logs.filter((l) => l.createdAt.slice(0, 10) === d);
      const daySecs = dayLogs.reduce((a, b) => a + b.durationSeconds, 0);
      const dayXp = dayLogs.reduce((a, b) => a + b.xpEarned, 0);
      dailyActivity.push({
        date: d,
        minutes: dayLogs.length > 0 ? Math.max(1, Math.floor(daySecs / 60)) : 0,
        xp: dayXp,
        count: dayLogs.length,
      });
    }

    const badges: string[] = [];
    if (profile.xp >= 50) badges.push("🌟 Người khởi hành chăm chỉ (50+ XP)");
    if (profile.xp >= 200) badges.push("🏆 Chiến binh Tiếng Anh (200+ XP)");
    if (masteredVocab >= 5) badges.push("📚 Bậc thầy Từ vựng SRS");
    if (profile.streakDays >= 3) badges.push("🔥 Chuỗi học tập 3+ ngày");
    if (badges.length === 0) badges.push("🌱 Tân binh sẵn sàng bứt phá");

    return {
      profile,
      skillStats,
      totalVocab: cards.length,
      masteredVocab,
      dueVocab,
      totalMinutes: Math.floor(totalSecs / 60),
      recentLogs: [...logs].sort((a, b) => b.createdAt.localeCompare(a.createdAt)).slice(0, 12),
      badges,
      dailyActivity,
    };
  },

  recordActivity: async (input: {
    profileId: string;
    skill: string;
    lessonId?: string;
    title: string;
    score: number;
    xpEarned: number;
    durationSeconds: number;
  }): Promise<StudentProfile> => {
    const logs = readJson<ActivityLog[]>(KEYS.logs, []);
    const nowIso = new Date().toISOString();
    const today = nowIso.slice(0, 10);
    const yesterday = new Date(Date.now() - 86400000).toISOString().slice(0, 10);

    logs.push({
      id: makeId("act"),
      profileId: input.profileId,
      skill: input.skill,
      lessonId: input.lessonId ?? null,
      title: input.title,
      score: Math.max(0, Math.min(100, input.score)),
      xpEarned: Math.max(0, input.xpEarned),
      durationSeconds: Math.max(10, input.durationSeconds),
      createdAt: nowIso,
    });
    writeJson(KEYS.logs, logs);

    const profiles = await ensureBootstrappedProfiles();
    const idx = profiles.findIndex((p) => p.id === input.profileId);
    if (idx >= 0) {
      const p = profiles[idx];
      const nextStreak =
        p.lastStudyDate === today
          ? p.streakDays
          : p.lastStudyDate === yesterday
            ? p.streakDays + 1
            : 1;
      profiles[idx] = {
        ...p,
        xp: p.xp + Math.max(0, input.xpEarned),
        streakDays: nextStreak,
        lastStudyDate: today,
      };
      writeJson(KEYS.profiles, profiles);
      const snaps = readJson<CompetencySnapshot[]>(KEYS.snapshots, []);
      if (!snaps.some((s) => s.profileId === input.profileId && s.createdAt.startsWith(today))) {
        await webStorageAdapter.recordCompetencySnapshot(input.profileId);
      }
      return profiles[idx];
    }
    return profiles[0];
  },

  listLessonProgress: async (profileId: string): Promise<LessonProgressItem[]> => {
    const logs = readJson<ActivityLog[]>(KEYS.logs, []).filter(
      (l) => l.profileId === profileId && l.lessonId
    );
    const map = new Map<string, LessonProgressItem>();
    for (const l of logs) {
      if (!l.lessonId) continue;
      const cur = map.get(l.lessonId);
      if (!cur) {
        map.set(l.lessonId, {
          lessonId: l.lessonId,
          attempts: 1,
          bestScore: l.score,
          lastCompletedAt: l.createdAt,
        });
      } else {
        cur.attempts += 1;
        cur.bestScore = Math.max(cur.bestScore, l.score);
        if (l.createdAt > cur.lastCompletedAt) cur.lastCompletedAt = l.createdAt;
      }
    }
    return Array.from(map.values());
  },

  getAiSettings: async (): Promise<AiSettingsPublic> => {
    const stored = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    return toPublicSettings(stored);
  },

  saveAiSettings: async (input: UpdateAiSettingsInput): Promise<AiSettingsPublic> => {
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    cur.provider = input.provider;
    cur.geminiModel = input.geminiModel.trim() || cur.geminiModel;
    cur.openaiBaseUrl = input.openaiBaseUrl.trim() || cur.openaiBaseUrl;
    cur.openaiModel = input.openaiModel.trim() || cur.openaiModel;
    cur.ollamaUrl = input.ollamaUrl.trim() || cur.ollamaUrl;
    cur.ollamaModel = input.ollamaModel.trim() || cur.ollamaModel;
    cur.defaultAccent = input.defaultAccent;
    cur.defaultSpeed = Math.max(0.6, Math.min(1.5, input.defaultSpeed));

    if (input.geminiApiKey && input.geminiApiKey.trim() && !input.geminiApiKey.includes("••••") && input.geminiApiKey.trim() !== "******") {
      cur.geminiApiKey = input.geminiApiKey.trim();
    }
    if (input.openaiApiKey && input.openaiApiKey.trim() && !input.openaiApiKey.includes("••••") && input.openaiApiKey.trim() !== "******") {
      cur.openaiApiKey = input.openaiApiKey.trim();
    }
    if (input.ttsProvider) cur.ttsProvider = input.ttsProvider;
    if (input.vieneuBaseUrl?.trim()) cur.vieneuBaseUrl = input.vieneuBaseUrl.trim().replace(/\/+$/, "");
    if (input.vieneuApiKey && input.vieneuApiKey.trim() && !input.vieneuApiKey.includes("••••") && input.vieneuApiKey.trim() !== "******") {
      cur.vieneuApiKey = input.vieneuApiKey.trim();
    }
    if (input.vieneuVoiceEn?.trim()) cur.vieneuVoiceEn = input.vieneuVoiceEn.trim();
    if (input.vieneuVoiceVi?.trim()) cur.vieneuVoiceVi = input.vieneuVoiceVi.trim();
    if (input.vieneuRepoPath !== undefined) cur.vieneuRepoPath = input.vieneuRepoPath.trim();
    if (input.ttsProviderEn) cur.ttsProviderEn = input.ttsProviderEn;
    if (input.ttsProviderVi) cur.ttsProviderVi = input.ttsProviderVi;
    if (input.nativeVoiceEn?.trim()) cur.nativeVoiceEn = input.nativeVoiceEn.trim();
    if (input.autoStartVieneu !== undefined) cur.autoStartVieneu = input.autoStartVieneu;
    if (input.clearParentPin) cur.parentPin = "";
    else if (input.parentPin?.trim()) cur.parentPin = input.parentPin.trim();

    writeJson(KEYS.settings, cur);
    return toPublicSettings(cur);
  },

  verifyParentPin: async (pin: string): Promise<boolean> => {
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    if (!cur.parentPin.trim()) return true;
    return cur.parentPin.trim() === pin.trim();
  },

  testAiConnection: async (): Promise<string> => {
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    if (cur.provider === "offline") {
      return "Đang sử dụng Chế độ Offline Curriculum trên trình duyệt/PWA (sẵn 99 bài học mẫu).";
    }
    const res = await callDirectLlmJson(cur, "Return JSON.", '{"ok": true}');
    if (res) return `Kết nối trực tiếp thành công (${res.used})!`;
    throw new Error("Không kết nối được API từ trình duyệt. Hãy kiểm tra lại API Key hoặc mạng.");
  },

  testTtsConnection: async (): Promise<string> => {
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    if (cur.ttsProvider === "webspeech") {
      return "Đang dùng Web Speech API tích hợp sẵn của thiết bị.";
    }
    if (cur.ttsProvider === "vieneu_local" || cur.ttsProvider === "vieneu_cloud") {
      const base = cur.ttsProvider === "vieneu_cloud" && cur.vieneuBaseUrl.includes("127.0.0.1")
        ? "https://api.vieneu.io/api/v1"
        : cur.vieneuBaseUrl.replace(/\/+$/, "");
      const resp = await fetch(`${base}/voices`, {
        headers: cur.vieneuApiKey ? { Authorization: `Bearer ${cur.vieneuApiKey}` } : undefined,
      });
      if (!resp.ok) throw new Error(`HTTP ${resp.status} khi kiểm tra VieNeu Endpoint.`);
      return `Kết nối VieNeu TTS (${base}) thành công!`;
    }
    return "OpenAI Neural TTS sẽ gọi qua OpenAI API Key khi có mạng.";
  },

  listVieneuVoices: async (): Promise<VieneuVoiceInfo[]> => (await loadSeed()).vieneuVoices,

  listNativeEnglishVoices: async (): Promise<NativeVoiceInfo[]> =>
    (await loadSeed()).nativeEnglishVoices ?? [],

  getTtsEngineStatus: async (): Promise<TtsEngineStatus> => {
    const cur = {
      ...defaultStoredSettings(),
      ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}),
    };
    return {
      vieneuRunning: false,
      vieneuReady: false,
      vieneuRepoFound: false,
      nativeEnReady: false,
      activeEnProvider: cur.ttsProviderEn,
      activeViProvider: cur.ttsProviderVi,
      cacheEntries: 0,
      cacheSizeMb: 0,
    };
  },

  clearTtsCache: async (): Promise<number> => 0,

  startVieneuServer: async (): Promise<string> => {
    throw new Error(
      "Trên Mobile / Web PWA không thể khởi chạy server Python nội bộ trực tiếp. Hãy chọn 'VieNeu Cloud API', 'Web Speech API', hoặc nhập IP LAN máy tính chạy VieNeu-TTS trong gia đình (ví dụ http://192.168.1.10:8000/v1)."
    );
  },

  listLessons: async (
    schoolLevel?: SchoolLevel,
    skill?: SkillKind
  ): Promise<LessonRecord[]> => {
    const custom = readJson<LessonRecord[]>(KEYS.customLessons, []);
    const merged = [...custom, ...(await loadSeed()).lessons];
    return merged.filter(
      (l) =>
        (!schoolLevel || l.schoolLevel === schoolLevel) &&
        (!skill || l.skill === skill)
    );
  },

  listPlacementQuestions: async (): Promise<PlacementQuestion[]> => (await loadSeed()).placementQuestions,

  generateCustomReadingLesson: async (
    schoolLevel: SchoolLevel,
    topic: string
  ): Promise<LessonRecord> => {
    if (!isSafeText(topic)) {
      throw new Error("Chủ đề chưa phù hợp với môi trường học đường K-12.");
    }
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    if (cur.provider === "offline") {
      throw new Error("Tạo bài đọc AI mới yêu cầu bật Gemini hoặc OpenAI Key trong Cài đặt.");
    }
    const res = await callDirectLlmJson(
      cur,
      `Create an age-appropriate English reading lesson for Vietnamese ${schoolLevel} learners.`,
      `Topic: "${topic}". Return JSON with keys: title, titleVi, cefr, passage, translationVi, glossary, questions.`
    );
    if (!res) throw new Error("Không gọi được AI tạo bài đọc mới.");
    const v = res.val;
    const lesson: LessonRecord = {
      id: makeId("custom-read"),
      schoolLevel,
      skill: "reading",
      title: String(v.title || `Topic: ${topic}`),
      titleVi: String(v.titleVi || `Bài đọc AI: ${topic}`),
      cefr: String(v.cefr || "A2"),
      topic,
      durationMinutes: 6,
      isCustom: true,
      content: {
        passage: v.passage || "",
        translationVi: v.translationVi || "",
        glossary: v.glossary || {},
        questions: v.questions || [],
      },
    };
    const custom = readJson<LessonRecord[]>(KEYS.customLessons, []);
    custom.unshift(lesson);
    writeJson(KEYS.customLessons, custom);
    return lesson;
  },

  generateTtsAudio: async (
    text: string,
    accent?: string,
    speed?: number,
    voiceRole?: VoiceRole,
    lang?: "en" | "vi"
  ): Promise<TtsAudioResponse> => {
    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    const chosenAccent = accent || cur.defaultAccent;
    const chosenSpeed = speed ?? cur.defaultSpeed;
    const isVi = lang === "vi";
    const activeProvider = isVi ? cur.ttsProviderVi : cur.ttsProviderEn;

    if (activeProvider === "vieneu_local" || activeProvider === "vieneu_cloud") {
      try {
        const base =
          activeProvider === "vieneu_cloud" && cur.vieneuBaseUrl.includes("127.0.0.1")
            ? "https://api.vieneu.io/api/v1"
            : cur.vieneuBaseUrl.replace(/\/+$/, "");
        const voice = isVi ? cur.vieneuVoiceVi : cur.vieneuVoiceEn;
        const headers: Record<string, string> = { "Content-Type": "application/json" };
        if (cur.vieneuApiKey.trim()) headers.Authorization = `Bearer ${cur.vieneuApiKey.trim()}`;
        const resp = await fetch(`${base}/audio/speech`, {
          method: "POST",
          headers,
          body: JSON.stringify({
            model: "vieneu-v3-turbo",
            input: text,
            voice,
            response_format: "wav",
            sample_rate: 48000,
          }),
        });
        if (resp.ok) {
          const buf = new Uint8Array(await resp.arrayBuffer());
          const patched = patchStreamingWavBytes(buf);
          return {
            audioBase64: uint8ToBase64(patched),
            mimeType: "audio/wav",
            fallbackWebSpeech: false,
            rate: chosenSpeed,
            accent: chosenAccent,
            providerUsed: activeProvider,
          };
        }
      } catch {
        // Fallback to Edge proxy or Web Speech smoothly
      }
    }

    // Try Vercel Serverless Native Neural TTS Proxy (/api/tts) on HTTPS/PWA
    if (
      activeProvider === "edge_native" ||
      (isVi && activeProvider === "vieneu_local")
    ) {
      try {
        let voice = isVi ? "vi-VN-HoaiMyNeural" : "en-US-AnaNeural";
        if (!isVi) {
          if (voiceRole && voiceRole.endsWith("Neural")) {
            voice = voiceRole;
          } else if (cur.nativeVoiceEn && cur.nativeVoiceEn !== "auto") {
            voice = cur.nativeVoiceEn;
          } else if (chosenAccent === "en-GB") {
            voice = voiceRole === "cap3" ? "en-GB-LibbyNeural" : voiceRole === "cap2" ? "en-GB-SoniaNeural" : "en-GB-MaisieNeural";
          } else if (chosenAccent === "en-AU") {
            voice = "en-AU-NatashaNeural";
          } else {
            voice = voiceRole === "cap3" ? "en-US-AvaMultilingualNeural" : voiceRole === "cap2" ? "en-US-AriaNeural" : "en-US-AnaNeural";
          }
        }
        const ctrl = new AbortController();
        const tid = window.setTimeout(() => ctrl.abort(), 6500);
        const resp = await fetch("/api/tts", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ text: text.slice(0, 450), voice }),
          signal: ctrl.signal,
        });
        window.clearTimeout(tid);
        if (resp.ok) {
          const data = (await resp.json()) as { audioBase64?: string; mimeType?: string };
          if (data.audioBase64) {
            return {
              audioBase64: data.audioBase64,
              mimeType: data.mimeType || "audio/mpeg",
              fallbackWebSpeech: false,
              rate: chosenSpeed,
              accent: chosenAccent,
              providerUsed: "edge_native_proxy",
            };
          }
        }
      } catch {
        // Fallback cleanly to browser Web Speech API
      }
    }

    return {
      audioBase64: null,
      mimeType: null,
      fallbackWebSpeech: true,
      rate: chosenSpeed,
      accent: chosenAccent,
      providerUsed: "webspeech",
    };
  },

  evaluatePronunciation: async (input: {
    schoolLevel: SchoolLevel;
    expectedText: string;
    spokenTranscript?: string;
    audioBase64?: string;
  }): Promise<PronunciationFeedback> => {
    const expectedWords = input.expectedText
      .split(/\s+/)
      .map((w) => w.replace(/[^a-zA-Z0-9']/g, ""))
      .filter(Boolean);
    const spokenWords = (input.spokenTranscript || "")
      .toLowerCase()
      .split(/\s+/)
      .map((w) => w.replace(/[^a-zA-Z0-9']/g, ""))
      .filter(Boolean);

    const wordScores = expectedWords.map((w) => {
      const lw = w.toLowerCase();
      const exact = spokenWords.includes(lw);
      const close = !exact && spokenWords.some((s) => s.startsWith(lw.slice(0, 3)));
      return {
        word: w,
        status: (exact ? "exact" : close ? "close" : "missing") as "exact" | "close" | "missing",
        tipVi: exact
          ? null
          : "Chú ý đọc rõ phụ âm cuối và trọng âm của từ này nhé!",
      };
    });

    const hitScore = wordScores.reduce(
      (acc, ws) => acc + (ws.status === "exact" ? 1 : ws.status === "close" ? 0.6 : 0),
      0
    );
    const accuracyScore =
      expectedWords.length > 0 && spokenWords.length > 0
        ? Math.round((hitScore / expectedWords.length) * 100)
        : input.audioBase64
          ? 76
          : 0;
    const fluencyScore = Math.max(60, Math.min(100, accuracyScore));

    return {
      accuracyScore,
      fluencyScore,
      transcript: input.spokenTranscript?.trim() || "(Đã ghi nhận bản thu âm trên Mobile Web)",
      wordScores,
      vietnameseTips:
        accuracyScore >= 85
          ? ["Bạn phát âm rõ và bám sát câu mẫu rất tốt!"]
          : ["Hãy nhấn nút Nghe chậm 0.75x rồi đọc theo từng cụm từ và bật rõ âm gió cuối câu."],
      encouragementVi:
        accuracyScore >= 80
          ? "Tuyệt vời! Phát âm rõ ràng và tự tin!"
          : "Cố lên nhé! Luyện thêm 1–2 lượt Shadowing sẽ chuẩn hơn nhiều.",
      providerUsed: "mobile-offline-phonetics",
    };
  },

  lookupReadingWord: async (input: {
    word: string;
    contextSentence: string;
    schoolLevel: SchoolLevel;
    glossaryHint?: ReadingWordLookup;
  }): Promise<ReadingWordLookup> => {
    if (input.glossaryHint) return input.glossaryHint;
    return {
      word: input.word,
      phonetic: `/${input.word.toLowerCase()}/`,
      partOfSpeech: "vocabulary",
      meaningVi: `Từ vựng trong ngữ cảnh (${input.word})`,
      explanationVi: `Từ "${input.word}" xuất hiện trong câu: "${input.contextSentence}". Hãy bấm lưu vào Sổ tay SRS để ôn tập nhé.`,
      exampleEn: input.contextSentence,
      exampleVi: "Ví dụ trích từ bài đọc.",
    };
  },

  explainReadingAnswer: async (input: {
    fallbackExplanation: string;
  }): Promise<string> => input.fallbackExplanation,

  gradeWriting: async (input: {
    profileId: string;
    lessonId: string;
    schoolLevel: SchoolLevel;
    promptTitle: string;
    submittedText: string;
  }): Promise<WritingFeedback> => {
    const text = input.submittedText.trim();
    const words = text.split(/\s+/).filter(Boolean).length;
    const base = Math.min(95, Math.max(55, 50 + Math.round(words * 0.6)));
    const fb: WritingFeedback = {
      overallScore: base,
      criteria: {
        taskResponse: base,
        coherence: Math.max(55, base - 2),
        vocabulary: Math.max(55, base - 4),
        grammar: Math.max(55, base - 1),
      },
      summaryVi: `Bài viết dài ${words} từ, bám sát chủ đề "${input.promptTitle}". Hãy kiểm tra kỹ dấu câu cuối câu và dùng thêm từ nối để tăng tính mạch lạc.`,
      corrections: text.endsWith(".") || text.endsWith("!") || text.endsWith("?")
        ? []
        : [
            {
              original: text.slice(-24),
              corrected: `${text.slice(-24)}.`,
              errorType: "punctuation",
              explanationVi: "Nên đặt dấu chấm (.) kết thúc câu hoàn chỉnh.",
            },
          ],
      paraphrasedVersion: text,
      vocabularyUpgrades: ["furthermore", "meaningful", "consequently"],
      providerUsed: "mobile-offline-rubric",
    };

    const subs = readJson<WritingSubmissionRecord[]>(KEYS.writing, []);
    subs.unshift({
      id: makeId("wrt"),
      profileId: input.profileId,
      lessonId: input.lessonId,
      promptTitle: input.promptTitle,
      submittedText: text,
      feedback: fb,
      createdAt: new Date().toISOString(),
    });
    writeJson(KEYS.writing, subs);
    await webStorageAdapter.recordActivity({
      profileId: input.profileId,
      skill: "writing",
      lessonId: input.lessonId,
      title: input.promptTitle,
      score: fb.overallScore,
      xpEarned: Math.max(15, Math.round(fb.overallScore / 4)),
      durationSeconds: 180,
    });
    return fb;
  },

  listWritingSubmissions: async (profileId: string): Promise<WritingSubmissionRecord[]> =>
    readJson<WritingSubmissionRecord[]>(KEYS.writing, [])
      .filter((s) => s.profileId === profileId)
      .slice(0, 10),

  listChatMessages: async (
    profileId: string,
    scenarioId: string
  ): Promise<ChatMessageRecord[]> =>
    readJson<ChatMessageRecord[]>(KEYS.chat, []).filter(
      (m) => m.profileId === profileId && m.scenarioId === scenarioId
    ),

  sendRoleplayTurn: async (input: {
    profileId: string;
    scenarioId: string;
    scenarioTitle: string;
    schoolLevel: SchoolLevel;
    persona?: string;
    goals?: string[];
    completedGoals?: number[];
    userMessage: string;
    audioBase64?: string;
  }): Promise<RoleplayTurnResponse> => {
    const userText = input.userMessage.trim() || "(Tin nhắn thoại)";
    if (!isSafeText(userText)) {
      return {
        userTranscript: userText,
        replyEn: "Let's keep our English practice friendly and focused on school topics! What else would you like to talk about?",
        replyVi: "Chúng mình hãy giữ cuộc trò chuyện vui vẻ, tích cực và phù hợp lứa tuổi nhé!",
        hints: [{ en: "Let's talk about our favorite hobbies!", vi: "Hãy nói về sở thích nhé!" }],
        feedbackVi: "Nội dung đã được bộ lọc an toàn học đường điều hướng nhẹ nhàng.",
        correctedEn: null,
        nativeUpgradeEn: null,
        pronunciationNoteVi: null,
        newlyCompletedGoals: [],
        safetyFlagged: true,
        providerUsed: "safety-guard",
      };
    }

    const cur = { ...defaultStoredSettings(), ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}) };
    const msgs = readJson<ChatMessageRecord[]>(KEYS.chat, []);
    const hist = msgs.filter((m) => m.profileId === input.profileId && m.scenarioId === input.scenarioId);
    const doneSet = new Set(input.completedGoals ?? []);
    const goalsCount = input.goals?.length ?? 3;
    let nextGoal: number[] = [];
    for (let i = 0; i < goalsCount; i++) {
      if (!doneSet.has(i)) {
        nextGoal = [i];
        doneSet.add(i);
        break;
      }
    }

    let replyEn = "That sounds awesome! Can you share one more detail or ask a follow-up question?";
    let replyVi = "Nghe thật tuyệt! Bạn có thể chia sẻ thêm một chi tiết hoặc đặt thêm câu hỏi không?";
    let correctedEn: string | null = null;
    let nativeUpgradeEn: string | null = null;
    let feedbackVi = "Bạn phản xạ rất tự nhiên! Hãy giữ mạch hội thoại nhé.";
    let hints: RoleplayHint[] = [
      { en: "Yes, I'd love to tell you more!", vi: "Vâng, mình rất muốn kể thêm!" },
      { en: "Thank you for asking!", vi: "Cảm ơn bạn đã hỏi thăm!" },
    ];
    let providerUsed = "mobile-offline-roleplay";

    if (cur.provider !== "offline") {
      const llm = await callDirectLlmJson(
        cur,
        `You are a friendly K-12 English tutor playing "${input.persona || "Tutor"}" in "${input.scenarioTitle}" for Vietnamese ${input.schoolLevel} learners.`,
        `Student said: "${userText}". Respond in JSON with exact keys: userTranscript, replyEn, replyVi, correctedEn, nativeUpgradeEn, pronunciationNoteVi, feedbackVi, hints ([{en, vi}]).`
      );
      if (llm) {
        const v = llm.val;
        replyEn = String(v.replyEn || replyEn);
        replyVi = String(v.replyVi || replyVi);
        correctedEn = v.correctedEn ? String(v.correctedEn) : null;
        nativeUpgradeEn = v.nativeUpgradeEn ? String(v.nativeUpgradeEn) : null;
        feedbackVi = v.feedbackVi ? String(v.feedbackVi) : feedbackVi;
        if (Array.isArray(v.hints) && v.hints.length > 0) {
          hints = v.hints as RoleplayHint[];
        }
        providerUsed = llm.used;
      }
    } else if (hist.length >= 4) {
      replyEn = "Wonderful conversation today! You completed the scenario goals clearly. Thank you!";
      replyVi = "Cuộc hội thoại hôm nay thật tuyệt! Bạn đã hoàn thành các nhiệm vụ giao tiếp rõ ràng. Cảm ơn nhé!";
    }

    const now = new Date().toISOString();
    msgs.push(
      {
        id: makeId("msg"),
        profileId: input.profileId,
        scenarioId: input.scenarioId,
        role: "user",
        contentEn: userText,
        contentVi: null,
        hints: [],
        feedbackVi: null,
        correctedEn: null,
        nativeUpgradeEn: null,
        pronunciationNoteVi: null,
        completedGoals: Array.from(doneSet),
        createdAt: now,
      },
      {
        id: makeId("msg"),
        profileId: input.profileId,
        scenarioId: input.scenarioId,
        role: "assistant",
        contentEn: replyEn,
        contentVi: replyVi,
        hints,
        feedbackVi,
        correctedEn,
        nativeUpgradeEn,
        pronunciationNoteVi: null,
        completedGoals: Array.from(doneSet),
        createdAt: new Date(Date.now() + 10).toISOString(),
      }
    );
    writeJson(KEYS.chat, msgs);
    await webStorageAdapter.recordActivity({
      profileId: input.profileId,
      skill: "roleplay",
      lessonId: input.scenarioId,
      title: input.scenarioTitle,
      score: 85,
      xpEarned: 15,
      durationSeconds: 45,
    });

    return {
      userTranscript: userText,
      replyEn,
      replyVi,
      hints,
      feedbackVi,
      correctedEn,
      nativeUpgradeEn,
      pronunciationNoteVi: null,
      newlyCompletedGoals: nextGoal,
      safetyFlagged: false,
      providerUsed,
    };
  },

  clearChatHistory: async (profileId: string, scenarioId: string): Promise<void> => {
    const msgs = readJson<ChatMessageRecord[]>(KEYS.chat, []);
    writeJson(
      KEYS.chat,
      msgs.filter((m) => !(m.profileId === profileId && m.scenarioId === scenarioId))
    );
  },

  createCustomRoleplayScenario: async (
    input: CreateCustomRoleplayInput
  ): Promise<LessonRecord> => {
    if (!isSafeText(`${input.titleVi} ${input.persona} ${input.settingDesc}`)) {
      throw new Error("Tình huống chưa phù hợp với môi trường học đường K-12.");
    }
    const lesson: LessonRecord = {
      id: makeId("custom-rp"),
      schoolLevel: input.schoolLevel,
      skill: "roleplay",
      title: input.titleVi,
      titleVi: input.titleVi,
      cefr: input.schoolLevel === "cap1" ? "A1" : input.schoolLevel === "cap2" ? "A2 / B1" : "B2",
      topic: "Custom Scenario",
      durationMinutes: 8,
      isCustom: true,
      content: {
        persona: input.persona,
        voiceRole: input.schoolLevel === "cap1" ? "kid_friendly" : input.schoolLevel === "cap3" ? "academic" : "teacher",
        openingEn: `Hello! I'm ${input.persona}. Welcome to ${input.settingDesc}. Ready to start our English conversation?`,
        openingVi: `Xin chào! Tôi là ${input.persona}. Chào mừng bạn tới ${input.settingDesc}. Mình bắt đầu hội thoại tiếng Anh nhé!`,
        goals: [
          "Chào hỏi và nêu rõ mục đích giao tiếp",
          "Trao đổi thông tin chi tiết theo bối cảnh",
          "Kết thúc cuộc trò chuyện lịch sự",
        ],
        starterHints: [
          { en: "Hello! Nice to meet you today.", vi: "Xin chào! Rất vui được gặp bạn hôm nay." },
        ],
      },
    };
    const custom = readJson<LessonRecord[]>(KEYS.customLessons, []);
    custom.unshift(lesson);
    writeJson(KEYS.customLessons, custom);
    return lesson;
  },

  evaluateRoleplaySession: async (input: {
    profileId: string;
    scenarioId: string;
    scenarioTitle: string;
    schoolLevel: SchoolLevel;
    goalsCount: number;
    completedGoalsCount: number;
  }): Promise<RoleplaySessionSummary> => {
    const pct =
      input.goalsCount > 0
        ? Math.min(100, Math.round((input.completedGoalsCount / input.goalsCount) * 100))
        : 100;
    const overall = Math.max(70, Math.round(70 + pct * 0.25));
    return {
      overallScore: overall,
      fluencyScore: overall,
      grammarScore: Math.max(72, overall - 2),
      goalCompletionPercent: pct,
      xpAwarded: 25,
      summaryVi: `Bạn đã hoàn thành ${input.completedGoalsCount}/${input.goalsCount} mục tiêu trong tình huống "${input.scenarioTitle}" trên thiết bị di động/trình duyệt!`,
      strengthsVi: ["Chủ động mở lời và phản xạ giao tiếp tích cực."],
      nextFocusVi: "Lưu thêm mẫu câu tự nhiên vào Sổ tay SRS để ghi nhớ dài hạn.",
      usefulPhrases: [
        {
          phrase: "Could you clarify...?",
          phonetic: "/kʊd juː ˈklærɪfaɪ/",
          meaningVi: "Bạn có thể làm rõ ... được không?",
          exampleEn: "Could you clarify your suggestion?",
          exampleVi: "Bạn có thể làm rõ đề xuất của mình không?",
        },
      ],
      providerUsed: "mobile-offline-coach",
    };
  },

  listVocabCards: async (profileId: string, dueOnly: boolean): Promise<VocabCard[]> => {
    const cards = readJson<VocabCard[]>(KEYS.vocab, []).filter(
      (c) => c.profileId === profileId
    );
    if (!dueOnly) return cards;
    const nowIso = new Date().toISOString();
    return cards.filter((c) => c.dueAt <= nowIso);
  },

  addVocabCard: async (input: AddVocabInput): Promise<VocabCard> => {
    const cards = readJson<VocabCard[]>(KEYS.vocab, []);
    const existing = cards.find(
      (c) =>
        c.profileId === input.profileId &&
        c.word.toLowerCase() === input.word.trim().toLowerCase()
    );
    if (existing) return existing;

    const card: VocabCard = {
      id: makeId("voc"),
      profileId: input.profileId,
      word: input.word.trim(),
      phonetic: input.phonetic,
      meaningVi: input.meaningVi,
      partOfSpeech: input.partOfSpeech,
      exampleEn: input.exampleEn,
      exampleVi: input.exampleVi,
      schoolLevel: input.schoolLevel,
      easeFactor: 2.5,
      intervalDays: 0,
      repetitions: 0,
      dueAt: new Date().toISOString(),
      lastReviewedAt: null,
      grade: input.grade ?? null,
      difficultyTier: input.difficultyTier || "basic",
      unitTag: input.unitTag || "",
    };
    cards.push(card);
    writeJson(KEYS.vocab, cards);
    return card;
  },

  reviewVocabCard: async (cardId: string, ratingScore: number): Promise<VocabCard> => {
    const cards = readJson<VocabCard[]>(KEYS.vocab, []);
    const idx = cards.findIndex((c) => c.id === cardId);
    if (idx < 0) throw new Error("Không tìm thấy thẻ từ vựng.");
    const card = cards[idx];
    const q = Math.max(0, Math.min(5, ratingScore));

    let reps = card.repetitions;
    let interval = card.intervalDays;
    if (q < 3) {
      reps = 0;
      interval = 1;
    } else {
      reps += 1;
      if (reps === 1) interval = 1;
      else if (reps === 2) interval = 6;
      else interval = Math.max(1, Math.round(interval * card.easeFactor));
    }
    const nextEf = Math.max(
      1.3,
      card.easeFactor + (0.1 - (5 - q) * (0.08 + (5 - q) * 0.02))
    );
    const now = Date.now();
    cards[idx] = {
      ...card,
      easeFactor: nextEf,
      intervalDays: interval,
      repetitions: reps,
      lastReviewedAt: new Date(now).toISOString(),
      dueAt: new Date(now + interval * 86400000).toISOString(),
    };
    writeJson(KEYS.vocab, cards);
    return cards[idx];
  },

  deleteVocabCard: async (cardId: string): Promise<void> => {
    const cards = readJson<VocabCard[]>(KEYS.vocab, []);
    writeJson(
      KEYS.vocab,
      cards.filter((c) => c.id !== cardId)
    );
  },

  exportProfileBundle: async (profileId: string): Promise<ProfileExportBundle> => {
    const profiles = await ensureBootstrappedProfiles();
    const profile = profiles.find((p) => p.id === profileId) ?? profiles[0];
    const vocabCards = readJson<VocabCard[]>(KEYS.vocab, []).filter(
      (c) => c.profileId === profile.id
    );
    const activityLogs = readJson<ActivityLog[]>(KEYS.logs, []).filter(
      (l) => l.profileId === profile.id
    );
    const writingSubmissions = readJson<WritingSubmissionRecord[]>(KEYS.writing, []).filter(
      (w) => w.profileId === profile.id
    );
    const assessmentAttempts = readJson<AssessmentAttemptRecord[]>(KEYS.assessments, []).filter(
      (a) => a.profileId === profile.id
    );
    const mistakeNotes = readJson<MistakeNoteRecord[]>(KEYS.mistakes, []).filter(
      (m) => m.profileId === profile.id
    );
    const competencySnapshots = readJson<CompetencySnapshot[]>(KEYS.snapshots, []).filter(
      (s) => s.profileId === profile.id
    );
    const grammarAttempts = readJson<GrammarAttemptRecord[]>(KEYS.grammarAttempts, []).filter(
      (g) => g.profileId === profile.id
    );
    return {
      version: "1.7.0",
      exportedAt: new Date().toISOString(),
      profile,
      vocabCards,
      activityLogs,
      writingSubmissions,
      assessmentAttempts,
      mistakeNotes,
      competencySnapshots,
      grammarAttempts,
    };
  },

  importProfileBundle: async (bundleJson: string): Promise<StudentProfile> => {
    const bundle = JSON.parse(bundleJson) as ProfileExportBundle;
    if (!bundle?.profile?.name?.trim()) {
      throw new Error("File JSON đồng bộ không hợp lệ hoặc thiếu tên hồ sơ.");
    }
    const profiles = await ensureBootstrappedProfiles();
    const targetId = bundle.profile.id?.trim() || makeId("prof");
    const idx = profiles.findIndex((p) => p.id === targetId);
    const mergedProfile: StudentProfile =
      idx >= 0
        ? {
            ...profiles[idx],
            ...bundle.profile,
            id: targetId,
            xp: Math.max(profiles[idx].xp, bundle.profile.xp),
            streakDays: Math.max(profiles[idx].streakDays, bundle.profile.streakDays),
          }
        : { ...bundle.profile, id: targetId };

    if (idx >= 0) profiles[idx] = mergedProfile;
    else profiles.push(mergedProfile);
    writeJson(KEYS.profiles, profiles);

    const cards = readJson<VocabCard[]>(KEYS.vocab, []);
    for (const c of bundle.vocabCards ?? []) {
      const existingIdx = cards.findIndex(
        (x) => x.profileId === targetId && x.word.toLowerCase() === c.word.toLowerCase()
      );
      if (existingIdx >= 0) {
        if (c.repetitions > cards[existingIdx].repetitions) {
          cards[existingIdx] = { ...c, id: cards[existingIdx].id, profileId: targetId };
        }
      } else {
        cards.push({ ...c, profileId: targetId });
      }
    }
    writeJson(KEYS.vocab, cards);

    const logs = readJson<ActivityLog[]>(KEYS.logs, []);
    const logIds = new Set(logs.map((l) => l.id));
    for (const l of bundle.activityLogs ?? []) {
      if (!logIds.has(l.id)) {
        logs.push({ ...l, profileId: targetId });
        logIds.add(l.id);
      }
    }
    writeJson(KEYS.logs, logs);

    const subs = readJson<WritingSubmissionRecord[]>(KEYS.writing, []);
    const subIds = new Set(subs.map((s) => s.id));
    for (const s of bundle.writingSubmissions ?? []) {
      if (!subIds.has(s.id)) {
        subs.push({ ...s, profileId: targetId });
        subIds.add(s.id);
      }
    }
    writeJson(KEYS.writing, subs);

    const attempts = readJson<AssessmentAttemptRecord[]>(KEYS.assessments, []);
    const attemptIds = new Set(attempts.map((a) => a.id));
    for (const a of bundle.assessmentAttempts ?? []) {
      if (!attemptIds.has(a.id)) {
        attempts.push({ ...a, profileId: targetId });
        attemptIds.add(a.id);
      }
    }
    writeJson(KEYS.assessments, attempts);

    const mistakes = readJson<MistakeNoteRecord[]>(KEYS.mistakes, []);
    const mistakeIds = new Set(mistakes.map((m) => m.id));
    for (const m of bundle.mistakeNotes ?? []) {
      if (!mistakeIds.has(m.id)) {
        mistakes.push({ ...m, profileId: targetId });
        mistakeIds.add(m.id);
      }
    }
    writeJson(KEYS.mistakes, mistakes);

    const snaps = readJson<CompetencySnapshot[]>(KEYS.snapshots, []);
    const snapIds = new Set(snaps.map((s) => s.id));
    for (const s of bundle.competencySnapshots ?? []) {
      if (!snapIds.has(s.id)) {
        snaps.push({ ...s, profileId: targetId });
        snapIds.add(s.id);
      }
    }
    writeJson(KEYS.snapshots, snaps);

    const gramAttempts = readJson<GrammarAttemptRecord[]>(KEYS.grammarAttempts, []);
    const gramIds = new Set(gramAttempts.map((g) => g.id));
    for (const g of bundle.grammarAttempts ?? []) {
      if (!gramIds.has(g.id)) {
        gramAttempts.push({ ...g, profileId: targetId });
        gramIds.add(g.id);
      }
    }
    writeJson(KEYS.grammarAttempts, gramAttempts);

    return mergedProfile;
  },

  listBenchmarkAssessments: async (): Promise<BenchmarkAssessment[]> =>
    (await loadSeed()).benchmarkAssessments ?? [],

  listAssessmentAttempts: async (profileId: string): Promise<AssessmentAttemptRecord[]> => {
    const all = readJson<AssessmentAttemptRecord[]>(KEYS.assessments, []);
    return all
      .filter((a) => a.profileId === profileId)
      .sort((a, b) => b.createdAt.localeCompare(a.createdAt))
      .slice(0, 20);
  },

  submitAssessment: async (input: SubmitAssessmentInput): Promise<AssessmentAttemptRecord> => {
    const all = readJson<AssessmentAttemptRecord[]>(KEYS.assessments, []);
    const record: AssessmentAttemptRecord = {
      id: makeId("ast"),
      profileId: input.profileId,
      assessmentId: input.assessmentId,
      title: input.title,
      schoolLevel: input.schoolLevel,
      totalQuestions: input.totalQuestions,
      correctCount: input.correctCount,
      score: input.score,
      skillBreakdown: input.skillBreakdown,
      weakSkills: input.weakSkills,
      summaryVi: input.summaryVi,
      createdAt: new Date().toISOString(),
    };
    all.unshift(record);
    writeJson(KEYS.assessments, all);
    const xpEarned = Math.min(90, Math.max(20, 20 + input.correctCount * 6));
    await webStorageAdapter.recordActivity({
      profileId: input.profileId,
      skill: "reading",
      lessonId: input.assessmentId,
      title: `Đánh giá năng lực: ${input.title}`,
      score: input.score,
      xpEarned,
      durationSeconds: input.durationSeconds ?? 300,
    });
    await webStorageAdapter.recordCompetencySnapshot(input.profileId);
    return record;
  },

  addMistakeNote: async (input: AddMistakeNoteInput): Promise<MistakeNoteRecord> => {
    const itemTrimmed = input.itemText.trim();
    if (!itemTrimmed) throw new Error("Nội dung cần lưu không được để trống.");
    const all = readJson<MistakeNoteRecord[]>(KEYS.mistakes, []);
    const dup = all.find(
      (m) =>
        m.profileId === input.profileId &&
        !m.resolved &&
        m.itemText.toLowerCase() === itemTrimmed.toLowerCase()
    );
    if (dup) return dup;
    const rec: MistakeNoteRecord = {
      id: makeId("mst"),
      profileId: input.profileId,
      sourceSkill: input.sourceSkill,
      itemText: itemTrimmed,
      correctionText: input.correctionText.trim(),
      noteVi: input.noteVi.trim(),
      resolved: false,
      createdAt: new Date().toISOString(),
    };
    all.unshift(rec);
    writeJson(KEYS.mistakes, all);
    return rec;
  },

  listMistakeNotes: async (
    profileId: string,
    includeResolved = false
  ): Promise<MistakeNoteRecord[]> => {
    const all = readJson<MistakeNoteRecord[]>(KEYS.mistakes, []).filter(
      (m) => m.profileId === profileId && (includeResolved || !m.resolved)
    );
    return all.slice(0, includeResolved ? 40 : 20);
  },

  resolveMistakeNote: async (noteId: string): Promise<void> => {
    const all = readJson<MistakeNoteRecord[]>(KEYS.mistakes, []);
    const next = all.map((m) => (m.id === noteId ? { ...m, resolved: true } : m));
    writeJson(KEYS.mistakes, next);
  },

  recordCompetencySnapshot: async (profileId: string): Promise<CompetencySnapshot> => {
    const overview = await webStorageAdapter.getProgressOverview(profileId);
    const scoreOf = (sk: string) =>
      Math.round(overview.skillStats.find((s) => s.skill === sk)?.averageScore ?? 0);
    const listeningScore = scoreOf("listening");
    const speakingScore = scoreOf("speaking");
    const readingScore = scoreOf("reading");
    const writingScore = scoreOf("writing");
    const roleplayScore = scoreOf("roleplay");
    const vocabScore =
      overview.totalVocab > 0
        ? Math.min(100, Math.max(20, Math.round((overview.masteredVocab / overview.totalVocab) * 100)))
        : 0;
    const nonzero = [
      listeningScore,
      speakingScore,
      readingScore,
      writingScore,
      roleplayScore,
      vocabScore,
    ].filter((v) => v > 0);
    const overallScore =
      nonzero.length > 0
        ? Math.round(nonzero.reduce((a, b) => a + b, 0) / nonzero.length)
        : 0;

    const snap: CompetencySnapshot = {
      id: makeId("snp"),
      profileId,
      overallScore,
      listeningScore,
      speakingScore,
      readingScore,
      writingScore,
      roleplayScore,
      vocabScore,
      createdAt: new Date().toISOString(),
    };
    const all = readJson<CompetencySnapshot[]>(KEYS.snapshots, []);
    all.push(snap);
    writeJson(KEYS.snapshots, all);
    return snap;
  },

  getMascotConfig: async (profileId: string): Promise<MascotProfileConfig> => {
    const all = readJson<MascotProfileConfig[]>(KEYS.mascot, []);
    return (
      all.find((c) => c.profileId === profileId) ?? {
        profileId,
        equippedAccessory: "none",
        unlockedAccessories: ["none"],
        themeAccent: "default",
      }
    );
  },

  saveMascotConfig: async (config: MascotProfileConfig): Promise<MascotProfileConfig> => {
    const all = readJson<MascotProfileConfig[]>(KEYS.mascot, []);
    const idx = all.findIndex((c) => c.profileId === config.profileId);
    if (idx >= 0) all[idx] = config;
    else all.push(config);
    writeJson(KEYS.mascot, all);
    return config;
  },

  getCompetencyReport: async (profileId: string): Promise<CompetencyReport> => {
    const overview = await webStorageAdapter.getProgressOverview(profileId);
    const profile = overview.profile;
    const progress = await webStorageAdapter.listLessonProgress(profile.id);
    const recentAssessments = await webStorageAdapter.listAssessmentAttempts(profile.id);
    const levelLessons = await webStorageAdapter.listLessons(profile.schoolLevel);
    const completedIds = new Set(progress.map((p) => p.lessonId));

    const skillMeta: Array<{ skill: SkillKind; label: string }> = [
      { skill: "listening", label: "Nghe hiểu" },
      { skill: "speaking", label: "Nói & Phát âm" },
      { skill: "reading", label: "Đọc hiểu" },
      { skill: "writing", label: "Viết" },
      { skill: "roleplay", label: "Giao tiếp AI" },
    ];

    const radarAxes: SkillDiagnosticItem[] = skillMeta.map(({ skill, label }) => {
      const stat = overview.skillStats.find((s) => s.skill === skill) ?? {
        skill,
        completedCount: 0,
        averageScore: 0,
      };
      const score = Math.round(stat.averageScore);
      const status =
        stat.completedCount === 0 || score < 68
          ? "needs_focus"
          : score >= 85
            ? "strong"
            : "steady";
      const rec =
        levelLessons.find((l) => l.skill === skill && !completedIds.has(l.id)) ??
        levelLessons.find((l) => l.skill === skill);

      const weaknessNoteVi =
        stat.completedCount === 0
          ? `Chưa có bài luyện ${label} gần đây — nên bắt đầu 1 bài ngắn.`
          : score < 68
            ? `Điểm trung bình ${label} là ${score}/100 — cần luyện chậm và củng cố nền tảng.`
            : score < 85
              ? `Khá vững (${score}/100) — tăng tốc độ & độ chính xác để đạt xuất sắc.`
              : `Rất tốt (${score}/100) — duy trì phong độ với bài nâng cao.`;

      return {
        skill,
        labelVi: label,
        score,
        completedCount: stat.completedCount,
        status,
        weaknessNoteVi,
        recommendedLessonId: rec?.id ?? null,
        recommendedLessonTitle: rec?.titleVi ?? null,
      };
    });

    const vocabScore =
      overview.totalVocab > 0
        ? Math.min(100, Math.max(20, Math.round((overview.masteredVocab / overview.totalVocab) * 100)))
        : 0;
    radarAxes.push({
      skill: "vocab",
      labelVi: "Từ vựng SRS",
      score: vocabScore,
      completedCount: overview.masteredVocab,
      status: overview.dueVocab >= 5 || vocabScore < 50 ? "needs_focus" : vocabScore >= 80 ? "strong" : "steady",
      weaknessNoteVi:
        overview.dueVocab > 0
          ? `Hiện có ${overview.dueVocab} thẻ đến hạn ôn hôm nay (${overview.masteredVocab}/${overview.totalVocab} từ đã nhớ bền).`
          : `Đã thuộc ${overview.masteredVocab}/${overview.totalVocab} thẻ từ vựng SRS rất đều đặn!`,
      recommendedLessonId: null,
      recommendedLessonTitle: "Ôn thẻ SRS (Quick Quiz / Gõ từ)",
    });

    const activeScores = radarAxes.filter((a) => a.score > 0).map((a) => a.score);
    const overallScore =
      activeScores.length > 0
        ? Math.round(activeScores.reduce((a, b) => a + b, 0) / activeScores.length)
        : 0;

    const estimatedCefr =
      profile.schoolLevel === "cap1"
        ? overallScore >= 85
          ? "A1+"
          : profile.cefrLevel
        : profile.schoolLevel === "cap2"
          ? overallScore >= 85
            ? "B1"
            : profile.cefrLevel
          : overallScore >= 88
            ? "B2+"
            : profile.cefrLevel;

    const today = new Date().toISOString().slice(0, 10);
    const allLogs = readJson<ActivityLog[]>(KEYS.logs, []).filter((l) => l.profileId === profile.id);
    const allCards = readJson<VocabCard[]>(KEYS.vocab, []).filter((c) => c.profileId === profile.id);
    const todaySkills = allLogs.filter((l) => l.createdAt.startsWith(today) && l.skill !== "roleplay").length;
    const todayRoleplay = allLogs.filter((l) => l.createdAt.startsWith(today) && l.skill === "roleplay").length;
    const todayVocab = allCards.filter((c) => c.lastReviewedAt?.startsWith(today)).length;
    const assessedToday = recentAssessments[0]?.createdAt.startsWith(today) ?? false;

    const dailyQuests: DailyQuestItem[] = [
      {
        id: "dq-skill",
        titleVi: "Khởi động 1 bài kỹ năng hôm nay",
        descriptionVi: "Hoàn thành ít nhất 1 bài Nghe, Nói, Đọc hoặc Viết.",
        current: Math.min(1, todaySkills),
        target: 1,
        xpReward: 30,
        completed: todaySkills >= 1,
        targetTab: "path",
      },
      {
        id: "dq-vocab",
        titleVi: "Ôn 5 thẻ từ vựng SRS",
        descriptionVi: "Luyện Flashcard, Trắc nghiệm hoặc Gõ từ trong Sổ tay SRS.",
        current: Math.min(5, todayVocab),
        target: 5,
        xpReward: 25,
        completed: todayVocab >= 5,
        targetTab: "vocab",
      },
      {
        id: "dq-roleplay",
        titleVi: "Thực hành Giao tiếp AI hoặc Đánh giá năng lực",
        descriptionVi: "Tự tin nói tiếng Anh theo tình huống thực tế với Gia sư AI.",
        current: Math.min(1, todayRoleplay + (assessedToday ? 1 : 0)),
        target: 1,
        xpReward: 35,
        completed: todayRoleplay >= 1 || assessedToday,
        targetTab: "roleplay",
      },
    ];

    const speakingCnt = overview.skillStats.find((s) => s.skill === "speaking")?.completedCount ?? 0;
    const writingCnt = overview.skillStats.find((s) => s.skill === "writing")?.completedCount ?? 0;
    const roleplayCnt = overview.skillStats.find((s) => s.skill === "roleplay")?.completedCount ?? 0;
    const completedTotal = overview.skillStats.reduce((acc, s) => acc + s.completedCount, 0);

    const achievements: AchievementBadge[] = [
      { id: "ach-xp-50", icon: "🌱", titleVi: "Mầm Xanh Chăm Chỉ", descriptionVi: "Tích lũy từ 50 XP đầu tiên", category: "xp", unlocked: profile.xp >= 50, progress: Math.min(50, profile.xp), target: 50 },
      { id: "ach-xp-250", icon: "🏆", titleVi: "Chiến Binh Ngôi Sao", descriptionVi: "Chinh phục 250 XP học tập", category: "xp", unlocked: profile.xp >= 250, progress: Math.min(250, profile.xp), target: 250 },
      { id: "ach-xp-600", icon: "👑", titleVi: "Quán Quân BrightPath", descriptionVi: "Đạt 600 XP trở lên", category: "xp", unlocked: profile.xp >= 600, progress: Math.min(600, profile.xp), target: 600 },
      { id: "ach-streak-3", icon: "🔥", titleVi: "Ngọn Lửa Bền Bỉ", descriptionVi: "Duy trì chuỗi học 3 ngày liên tiếp", category: "streak", unlocked: profile.streakDays >= 3, progress: Math.min(3, profile.streakDays), target: 3 },
      { id: "ach-streak-7", icon: "⚡", titleVi: "Siêu Sao Tuần Vàng", descriptionVi: "Học đều đặn 7 ngày liên tiếp", category: "streak", unlocked: profile.streakDays >= 7, progress: Math.min(7, profile.streakDays), target: 7 },
      { id: "ach-vocab-10", icon: "📚", titleVi: "Thủ Thư Từ Vựng", descriptionVi: "Thuộc bền vững 10 thẻ SRS", category: "vocab", unlocked: overview.masteredVocab >= 10, progress: Math.min(10, overview.masteredVocab), target: 10 },
      { id: "ach-speak-3", icon: "🎙️", titleVi: "Giọng Đọc Tự Tin", descriptionVi: "Hoàn thành 3 lượt luyện Nói & Phát âm", category: "skill", unlocked: speakingCnt >= 3, progress: Math.min(3, speakingCnt), target: 3 },
      { id: "ach-write-3", icon: "✍️", titleVi: "Cây Bút Sáng Tạo", descriptionVi: "Hoàn thành 3 bài Viết được chấm", category: "skill", unlocked: writingCnt >= 3, progress: Math.min(3, writingCnt), target: 3 },
      { id: "ach-roleplay-3", icon: "💬", titleVi: "Nhà Giao Tiếp Nhí", descriptionVi: "Hoàn thành 3 buổi Giao tiếp AI", category: "skill", unlocked: roleplayCnt >= 3, progress: Math.min(3, roleplayCnt), target: 3 },
      { id: "ach-assess-1", icon: "🎯", titleVi: "Vượt Thử Thách Năng Lực", descriptionVi: "Hoàn thành ít nhất 1 bài Kiểm tra Đánh giá Tổng hợp", category: "assessment", unlocked: recentAssessments.length > 0, progress: Math.min(1, recentAssessments.length), target: 1 },
    ];

    const strengthsVi = radarAxes
      .filter((a) => a.status === "strong")
      .map((a) => `${a.labelVi}: ${a.weaknessNoteVi} (${a.score}/100 điểm)`);
    if (strengthsVi.length === 0) {
      const top = [...radarAxes].sort((a, b) => b.score - a.score)[0];
      if (top && top.score > 0) {
        strengthsVi.push(`${top.labelVi} đang dẫn đầu với mức điểm ${top.score}/100.`);
      } else {
        strengthsVi.push("Học sinh sẵn sàng khởi động lộ trình học và bài kiểm tra đầu tiên!");
      }
    }

    const skillGapsVi = radarAxes
      .filter((a) => a.status === "needs_focus")
      .slice(0, 3)
      .map((a) => `${a.labelVi}: ${a.weaknessNoteVi}`);
    if (skillGapsVi.length === 0) {
      skillGapsVi.push("Các kỹ năng hiện đang phát triển cân bằng — tiếp tục duy trì chuỗi ngày học đều!");
    }

    const weeklyMinutes = (overview.dailyActivity ?? [])
      .slice(-7)
      .reduce((sum, d) => sum + d.minutes, 0);

    const parentSummaryVi = `Học sinh ${profile.name} (Lớp ${profile.grade}, cấp ${profile.schoolLevel.toUpperCase()}, trình độ ước tính ${estimatedCefr}) đã hoàn thành ${completedTotal} bài luyện tập với ${weeklyMinutes} phút học trong 7 ngày gần nhất, điểm năng lực trung bình ${overallScore}/100 và ${overview.masteredVocab}/${overview.totalVocab} từ vựng SRS đã nhớ bền.`;

    const snapshots = readJson<CompetencySnapshot[]>(KEYS.snapshots, [])
      .filter((s) => s.profileId === profile.id)
      .slice(-12);
    const recentMistakes = await webStorageAdapter.listMistakeNotes(profile.id, false);
    const speakMistakes = recentMistakes.filter((m) => m.sourceSkill === "speaking").length;
    const writeChatMistakes = recentMistakes.filter(
      (m) => m.sourceSkill === "writing" || m.sourceSkill === "roleplay"
    ).length;

    const vietnameseErrorSummary: string[] = [
      speakMistakes > 0
        ? `Phát âm / âm cuối cần lưu ý: ${speakMistakes} từ/cụm câu đang chờ luyện lại trong Sổ tay Lỗi.`
        : "Phát âm âm cuối (/s/, /t/, -ed): Chưa ghi nhận lỗi tồn đọng — duy trì nghe Shadowing 0.75x.",
    ];
    if (writeChatMistakes > 0) {
      vietnameseErrorSummary.push(
        `Ngữ pháp & trật tự câu (Viết/Giao tiếp): ${writeChatMistakes} mẫu câu sửa cần ôn lại và đưa vào SRS.`
      );
    }
    if (overview.dueVocab > 0) {
      vietnameseErrorSummary.push(
        `Trí nhớ từ vựng SRS: Hiện có ${overview.dueVocab} thẻ đến hạn — nên ôn chế độ Trắc nghiệm hoặc Gõ từ ngay.`
      );
    }

    const weakestLabel = [...radarAxes].sort((a, b) => a.score - b.score)[0]?.labelVi ?? "Nghe hiểu";
    const sevenDayPlanVi = [
      `Ngày 1–2: Tập trung 15 phút/ngày vào kỹ năng ưu tiên '${weakestLabel}' và ôn Sổ tay Lỗi.`,
      "Ngày 3–4: Chơi Mini-Games (Xếp câu & Ghép từ) 10 phút + ôn 5 thẻ từ vựng SRS mỗi tối.",
      "Ngày 5–7: Luyện 1 kịch bản Giao tiếp AI Rảnh tay và làm lại Đề Kiểm tra Tổng hợp để xem biểu đồ tăng trưởng.",
    ];

    return {
      profile,
      overallScore,
      estimatedCefr,
      weeklyMinutes,
      totalLessonsCompleted: completedIds.size,
      radarAxes,
      strengthsVi,
      skillGapsVi,
      recentAssessments,
      dailyQuests,
      achievements,
      parentSummaryVi,
      snapshots,
      recentMistakes,
      vietnameseErrorSummary,
      sevenDayPlanVi,
    };
  },

  listGuidedTutorTracks: async (schoolLevel: SchoolLevel): Promise<GuidedTutorTrack[]> =>
    ((await loadSeed()).guidedTutorTracks ?? []).filter((t) => t.schoolLevel === schoolLevel),

  listGuidedTutorSessions: async (profileId: string): Promise<GuidedTutorSessionRecord[]> =>
    readJson<GuidedTutorSessionRecord[]>(KEYS.tutorSessions, [])
      .filter((s) => s.profileId === profileId)
      .sort((a, b) => (a.createdAt < b.createdAt ? 1 : -1))
      .slice(0, 20),

  startGuidedTutorSession: async (
    input: StartGuidedTutorInput
  ): Promise<GuidedTutorSessionStartResponse> => {
    const levelTracks = ((await loadSeed()).guidedTutorTracks ?? []).filter(
      (t) => t.schoolLevel === input.schoolLevel
    );
    let track: GuidedTutorTrack | undefined;

    if (input.customTopic && input.customTopic.trim()) {
      if (!isSafeText(input.customTopic)) {
        throw new Error(
          "Chủ đề này chưa phù hợp với môi trường học tập K-12. Bạn hãy chọn chủ đề học tập hoặc giao tiếp tích cực nhé!"
        );
      }
      track = buildCustomGuidedTrackWeb(input.schoolLevel, input.customTopic);
      const customList = readJson<GuidedTutorTrack[]>(KEYS.customTutorTracks, []);
      customList.unshift(track);
      writeJson(KEYS.customTutorTracks, customList.slice(0, 20));
    } else if (input.trackId) {
      track = levelTracks.find((t) => t.id === input.trackId);
    }

    if (!track) {
      track = levelTracks[0] ?? buildCustomGuidedTrackWeb(input.schoolLevel, "Everyday English");
    }

    const session: GuidedTutorSessionRecord = {
      id: makeId("gts"),
      profileId: input.profileId,
      trackId: track.id,
      topicTitle: track.title,
      schoolLevel: input.schoolLevel,
      currentStep: 1,
      avgAccuracy: 0,
      phrasesMastered: [],
      status: "active",
      createdAt: new Date().toISOString(),
      completedAt: null,
    };
    const sessions = readJson<GuidedTutorSessionRecord[]>(KEYS.tutorSessions, []);
    sessions.unshift(session);
    writeJson(KEYS.tutorSessions, sessions.slice(0, 50));

    const personaMap = {
      cap1: {
        name: "Cô Mai (Gia sư Tiểu học thân thiện)",
        en: `Hello! Today we'll practice '${track.title}' in 4 easy steps. Listen to me first and repeat happily!`,
        vi: `Chào con! Cô Mai đã chia chủ đề '${track.topicVi}' thành 4 chặng thật dễ. Con nghe cô đọc mẫu rồi nói theo nhé!`,
        speed: 0.8,
      },
      cap2: {
        name: "Gia sư Alex (THCS Coach)",
        en: `Hey! Welcome to '${track.title}'. I've mapped out 4 quick steps—we'll polish your pronunciation and upgrade your phrasing!`,
        vi: `Chào bạn! Mình cùng luyện '${track.topicVi}' qua 4 bước ngắn: nói mẫu, chỉnh từng từ, đối đáp và nâng cấp bản xứ!`,
        speed: 0.95,
      },
      cap3: {
        name: "Coach Claire (THPT Academic & Executive Coach)",
        en: `Welcome to your 1-on-1 coaching session on '${track.title}'. Let's sharpen pronunciation precision and native-level phrasing.`,
        vi: `Chào mừng bạn đến với buổi Coaching 1-kèm-1 về '${track.topicVi}'. Mục tiêu là trau chuốt phát âm, ngữ điệu và cách diễn đạt chuẩn bản xứ.`,
        speed: 1.0,
      },
    }[input.schoolLevel];

    return {
      session,
      track,
      teacherPersonaName: personaMap.name,
      teacherIntroEn: personaMap.en,
      teacherIntroVi: personaMap.vi,
      recommendedSpeed: personaMap.speed,
    };
  },

  submitGuidedTutorTurn: async (
    input: GuidedTutorTurnInput
  ): Promise<GuidedTutorTurnResponse> => {
    if (input.userMessage.trim() && !isSafeText(input.userMessage)) {
      const levelTracks = ((await loadSeed()).guidedTutorTracks ?? []).filter(
        (t) => t.schoolLevel === input.schoolLevel
      );
      const track = levelTracks[0] ?? buildCustomGuidedTrackWeb(input.schoolLevel, "Everyday English");
      return evaluateGuidedTurnOfflineWeb(input, track, "safety-guard");
    }

    const customList = readJson<GuidedTutorTrack[]>(KEYS.customTutorTracks, []);
    const allTracks = [...customList, ...((await loadSeed()).guidedTutorTracks ?? [])];
    const track =
      allTracks.find((t) => t.id === input.trackId) ??
      allTracks.find((t) => t.schoolLevel === input.schoolLevel) ??
      buildCustomGuidedTrackWeb(input.schoolLevel, "Everyday English");

    const cur = {
      ...defaultStoredSettings(),
      ...readJson<Partial<StoredAiSettings>>(KEYS.settings, {}),
    };

    const stepDef =
      track.steps[Math.max(0, Math.min(track.steps.length - 1, input.stepIndex - 1))];
    const nextStep = track.steps[input.stepIndex] ?? null;

    let response = evaluateGuidedTurnOfflineWeb(input, track, "mobile-offline");

    if (cur.provider === "gemini" && cur.geminiApiKey.trim() && input.audioBase64) {
      try {
        const url = `https://generativelanguage.googleapis.com/v1beta/models/${encodeURIComponent(
          cur.geminiModel || "gemini-2.5-flash"
        )}:generateContent?key=${encodeURIComponent(cur.geminiApiKey.trim())}`;
        const res = await fetch(url, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            contents: [
              {
                role: "user",
                parts: [
                  {
                    text: `You are a 1-on-1 K-12 English Voice Teacher (${input.schoolLevel}). Step ${input.stepIndex}/4 (${stepDef.phase}). Target: "${input.expectedPhraseEn || stepDef.targetPhraseEn}". Student transcript hint: "${input.userMessage}". Listen closely to the audio and return ONLY JSON: {"transcript":"...","accuracyScore":0-100,"fluencyScore":0-100,"wordScores":[{"word":"...","status":"exact|close|missing|stress_issue","ipa":"/.../","tipVi":"..."}],"pronunciationTipsVi":["..."],"correctedEn":null,"nativeUpgradeEn":"...","nativeWhyVi":"...","teacherReplyEn":"...","teacherReplyVi":"...","shouldRetry":false}`,
                  },
                  {
                    inlineData: {
                      mimeType: input.audioMimeType || "audio/wav",
                      data: input.audioBase64,
                    },
                  },
                ],
              },
            ],
            generationConfig: { temperature: 0.2, responseMimeType: "application/json" },
          }),
        });
        if (res.ok) {
          const data = (await res.json()) as {
            candidates?: Array<{ content?: { parts?: Array<{ text?: string }> } }>;
          };
          const raw = data.candidates?.[0]?.content?.parts?.[0]?.text ?? "";
          const parsed = JSON.parse(raw) as Record<string, unknown>;
          const transcript = String(parsed.transcript || input.userMessage || "").trim();
          const shouldRetry = Boolean(parsed.shouldRetry);
          const wordScores = Array.isArray(parsed.wordScores)
            ? (parsed.wordScores as GuidedTutorWordScore[])
            : response.wordScores;
          response = {
            ...response,
            transcript,
            accuracyScore: Number(parsed.accuracyScore ?? response.accuracyScore),
            fluencyScore: Number(parsed.fluencyScore ?? response.fluencyScore),
            wordScores: wordScores.length > 0 ? wordScores : response.wordScores,
            pronunciationTipsVi: Array.isArray(parsed.pronunciationTipsVi)
              ? (parsed.pronunciationTipsVi as string[])
              : response.pronunciationTipsVi,
            correctedEn: parsed.correctedEn ? String(parsed.correctedEn) : null,
            nativeUpgradeEn: String(parsed.nativeUpgradeEn || response.nativeUpgradeEn),
            nativeWhyVi: String(parsed.nativeWhyVi || response.nativeWhyVi),
            teacherReplyEn: String(parsed.teacherReplyEn || response.teacherReplyEn),
            teacherReplyVi: String(parsed.teacherReplyVi || response.teacherReplyVi),
            shouldRetry,
            stepCompleted: !shouldRetry,
            nextStepIndex: shouldRetry ? stepDef.stepIndex : nextStep?.stepIndex ?? stepDef.stepIndex,
            sessionCompleted: !shouldRetry && !nextStep,
            nextTargetPhraseEn: shouldRetry
              ? stepDef.targetPhraseEn
              : nextStep?.targetPhraseEn ?? null,
            nextTargetIpa: shouldRetry ? stepDef.targetIpa : nextStep?.targetIpa ?? null,
            providerUsed: `gemini-voice:${cur.geminiModel}`,
          };
        }
      } catch {
        // Keep deterministic offline baseline
      }
    } else if (cur.provider !== "offline" && input.userMessage.trim()) {
      const llm = await callDirectLlmJson(
        cur,
        `You are a 1-on-1 Live English Teacher for Vietnamese ${input.schoolLevel} learners.`,
        `Step ${input.stepIndex}/4 (${stepDef.phase}). Expected: "${input.expectedPhraseEn || stepDef.targetPhraseEn}". Student said: "${input.userMessage}". Return ONLY JSON with keys: transcript, accuracyScore, fluencyScore, wordScores ([{word,status,ipa,tipVi}]), pronunciationTipsVi ([string]), correctedEn (string|null), nativeUpgradeEn, nativeWhyVi, teacherReplyEn, teacherReplyVi, shouldRetry (boolean).`
      );
      if (llm) {
        const v = llm.val;
        const shouldRetry = Boolean(v.shouldRetry);
        response = {
          ...response,
          transcript: String(v.transcript || input.userMessage),
          accuracyScore: Number(v.accuracyScore ?? response.accuracyScore),
          fluencyScore: Number(v.fluencyScore ?? response.fluencyScore),
          wordScores: Array.isArray(v.wordScores)
            ? (v.wordScores as GuidedTutorWordScore[])
            : response.wordScores,
          pronunciationTipsVi: Array.isArray(v.pronunciationTipsVi)
            ? (v.pronunciationTipsVi as string[])
            : response.pronunciationTipsVi,
          correctedEn: v.correctedEn ? String(v.correctedEn) : null,
          nativeUpgradeEn: String(v.nativeUpgradeEn || response.nativeUpgradeEn),
          nativeWhyVi: String(v.nativeWhyVi || response.nativeWhyVi),
          teacherReplyEn: String(v.teacherReplyEn || response.teacherReplyEn),
          teacherReplyVi: String(v.teacherReplyVi || response.teacherReplyVi),
          shouldRetry,
          stepCompleted: !shouldRetry,
          nextStepIndex: shouldRetry ? stepDef.stepIndex : nextStep?.stepIndex ?? stepDef.stepIndex,
          sessionCompleted: !shouldRetry && !nextStep,
          nextTargetPhraseEn: shouldRetry
            ? stepDef.targetPhraseEn
            : nextStep?.targetPhraseEn ?? null,
          nextTargetIpa: shouldRetry ? stepDef.targetIpa : nextStep?.targetIpa ?? null,
          providerUsed: llm.used,
        };
      }
    }

    const sessions = readJson<GuidedTutorSessionRecord[]>(KEYS.tutorSessions, []);
    const sIdx = sessions.findIndex((s) => s.id === input.sessionId);
    if (sIdx >= 0) {
      const mastered = new Set(sessions[sIdx].phrasesMastered);
      if (!response.shouldRetry && response.nativeUpgradeEn) {
        mastered.add(response.nativeUpgradeEn);
      }
      sessions[sIdx] = {
        ...sessions[sIdx],
        currentStep: response.nextStepIndex,
        avgAccuracy: response.accuracyScore,
        phrasesMastered: Array.from(mastered),
      };
      writeJson(KEYS.tutorSessions, sessions);
    }

    return response;
  },

  completeGuidedTutorSession: async (
    input: CompleteGuidedTutorInput
  ): Promise<GuidedTutorSummary> => {
    const sessions = readJson<GuidedTutorSessionRecord[]>(KEYS.tutorSessions, []);
    const sIdx = sessions.findIndex((s) => s.id === input.sessionId);
    const topicTitle =
      sIdx >= 0 ? sessions[sIdx].topicTitle : "Luyện nói cùng Gia sư AI 1-kèm-1";

    if (sIdx >= 0) {
      sessions[sIdx] = {
        ...sessions[sIdx],
        status: "completed",
        currentStep: 4,
        avgAccuracy: input.avgAccuracy,
        phrasesMastered: input.phrasesMastered,
        completedAt: new Date().toISOString(),
      };
      writeJson(KEYS.tutorSessions, sessions);
    }

    const xpEarned = input.avgAccuracy >= 85 ? 60 : input.avgAccuracy >= 70 ? 45 : 30;
    const profile = await webStorageAdapter.recordActivity({
      profileId: input.profileId,
      skill: "speaking",
      lessonId: `tutor:${input.sessionId}`,
      title: `Gia sư 1-kèm-1: ${topicTitle}`,
      score: input.avgAccuracy,
      xpEarned,
      durationSeconds: Math.max(60, input.durationSeconds),
    });

    const coachSummaryVi =
      input.avgAccuracy >= 85
        ? `Xuất sắc! Em đạt độ chính xác phát âm ${input.avgAccuracy}/100 và chinh phục ${input.phrasesMastered.length} câu nói chuẩn bản xứ.`
        : input.avgAccuracy >= 68
          ? `Tiến bộ rất rõ (${input.avgAccuracy}/100)! Hãy lưu các câu bản xứ vừa học vào SRS để ôn lại ngày mai.`
          : `Hoàn thành bước đầu (${input.avgAccuracy}/100)! Em nghe lại mẫu chậm 0.75x thêm 1 lượt để tròn âm cuối nhé.`;

    return {
      sessionId: input.sessionId,
      avgAccuracy: input.avgAccuracy,
      xpEarned,
      phrasesMastered: input.phrasesMastered,
      coachSummaryVi,
      profile,
    };
  },

  listGrammarTopics: async (grade?: number): Promise<GrammarTopic[]> => {
    const all = (await loadSeed()).grammarTopics ?? [];
    return typeof grade === "number" ? all.filter((t) => t.grade === grade) : all;
  },

  submitGrammarAttempt: async (input: GrammarAttemptInput): Promise<GrammarAttemptRecord> => {
    const all = readJson<GrammarAttemptRecord[]>(KEYS.grammarAttempts, []);
    const record: GrammarAttemptRecord = {
      id: makeId("gram"),
      profileId: input.profileId,
      topicId: input.topicId,
      grade: input.grade,
      title: input.title,
      isExam: input.isExam,
      totalQuestions: input.totalQuestions,
      correctCount: input.correctCount,
      score: input.score,
      wrongPoints: input.wrongPoints,
      createdAt: new Date().toISOString(),
    };
    all.unshift(record);
    writeJson(KEYS.grammarAttempts, all);

    const xpEarned = input.isExam
      ? input.score >= 80
        ? 70
        : 45
      : input.score >= 80
        ? 35
        : 20;

    await webStorageAdapter.recordActivity({
      profileId: input.profileId,
      skill: "writing",
      lessonId: input.topicId,
      title: `Ngữ pháp Lớp ${input.grade}: ${input.title}`,
      score: input.score,
      xpEarned,
      durationSeconds: Math.max(30, input.durationSeconds),
    });
    await webStorageAdapter.recordCompetencySnapshot(input.profileId);
    return record;
  },

  listGrammarProgress: async (profileId: string): Promise<GrammarProgressItem[]> => {
    const all = readJson<GrammarAttemptRecord[]>(KEYS.grammarAttempts, []).filter(
      (g) => g.profileId === profileId
    );
    const byTopic = new Map<string, GrammarProgressItem>();
    for (const item of all) {
      const existing = byTopic.get(item.topicId);
      if (!existing) {
        byTopic.set(item.topicId, {
          topicId: item.topicId,
          grade: item.grade,
          attempts: 1,
          bestScore: item.score,
          lastScore: item.score,
          lastAttemptAt: item.createdAt,
        });
      } else {
        existing.attempts += 1;
        existing.bestScore = Math.max(existing.bestScore, item.score);
        if (item.createdAt > existing.lastAttemptAt) {
          existing.lastScore = item.score;
          existing.lastAttemptAt = item.createdAt;
        }
      }
    }
    return Array.from(byTopic.values()).sort((a, b) =>
      b.lastAttemptAt.localeCompare(a.lastAttemptAt)
    );
  },

  explainGrammarMistake: async (input: {
    schoolLevel: SchoolLevel;
    topicId: string;
    prompt: string;
    userAnswer: string;
    correctAnswer: string;
    baseExplanationVi: string;
  }): Promise<GrammarMistakeExplainResponse> => {
    const topic = ((await loadSeed()).grammarTopics ?? []).find((t) => t.id === input.topicId);
    return buildOfflineGrammarExplanation(
      topic,
      input.prompt,
      input.userAnswer,
      input.correctAnswer,
      input.baseExplanationVi
    );
  },

  generateCustomGrammarDrill: async (
    grade: number,
    focusTopic: string
  ): Promise<GrammarExercise[]> => {
    if (!isSafeText(focusTopic)) {
      throw new Error("Chủ đề luyện tập không phù hợp môi trường học đường K-12.");
    }
    const clampedGrade = Math.max(1, Math.min(9, grade));
    const topics = ((await loadSeed()).grammarTopics ?? []).filter((t) => t.grade === clampedGrade);
    const kw = focusTopic.trim().toLowerCase();
    const out: GrammarExercise[] = [];
    for (const t of topics) {
      const hit =
        !kw ||
        t.title.toLowerCase().includes(kw) ||
        t.titleVi.toLowerCase().includes(kw) ||
        t.exercises.some((e) => e.grammarPoint.toLowerCase().includes(kw));
      if (hit) {
        for (const e of t.exercises) {
          if (out.length >= 5) return out;
          out.push(e);
        }
      }
    }
    for (const t of topics) {
      for (const e of t.exercises) {
        if (!out.some((x) => x.id === e.id)) {
          out.push(e);
          if (out.length >= 5) return out;
        }
      }
    }
    return out;
  },

  listGradeVocabPack: async (grade: number): Promise<AddVocabInput[]> => {
    const g = String(Math.max(1, Math.min(9, grade)));
    return (await loadSeed()).gradeVocabPacks?.[g] ?? [];
  },

  seedGradeVocabToProfile: async (
    profileId: string,
    grade: number
  ): Promise<VocabCard[]> => {
    const pack = await webStorageAdapter.listGradeVocabPack(grade);
    const out: VocabCard[] = [];
    for (const item of pack) {
      out.push(
        await webStorageAdapter.addVocabCard({
          ...item,
          profileId,
        })
      );
    }
    return out;
  },
};


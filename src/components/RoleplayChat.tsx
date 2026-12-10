import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Award,
  BookmarkPlus,
  CheckCircle2,
  Circle,
  Headphones,
  Languages,
  Lightbulb,
  MessageCircle,
  Mic,
  Plus,
  Send,
  ShieldCheck,
  Sparkles,
  Square,
  Trash2,
  Volume2,
  X,
} from "lucide-react";
import { api } from "../services/api";
import {
  ParallelSpeechTranscriber,
  speakEnglish,
  speakText,
  stopSpeaking,
  subscribeSpeakingState,
  WavMicRecorder,
} from "../services/audio";
import { filterLessonsByGradeAndTier, getTierMeta, type GradeFilter, type TierFilter } from "../services/curriculum";
import { LEVEL_THEMES } from "../theme";
import { GradeTierFilter } from "./GradeTierFilter";
import type {
  ChatMessageRecord,
  LessonProgressItem,
  LessonRecord,
  ReadingWordLookup,
  RoleplayHint,
  RoleplaySessionSummary,
  SchoolLevel,
  StudentProfile,
  UsefulPhraseItem,
  VoiceRole,
} from "../types";

interface RoleplayContent {
  persona: string;
  voiceRole?: VoiceRole;
  openingEn: string;
  openingVi: string;
  goals?: string[];
  starterHints: Array<RoleplayHint | string>;
}

interface RoleplayChatProps {
  profile: StudentProfile;
  defaultAccent: "en-US" | "en-GB";
  initialScenarioId?: string | null;
  onProfileUpdated: (p: StudentProfile) => void;
}

function normalizeHints(raw: Array<RoleplayHint | string> | undefined): RoleplayHint[] {
  if (!raw) return [];
  return raw.map((item) =>
    typeof item === "string" ? { en: item, vi: "" } : item
  );
}

export function RoleplayChat({
  profile,
  defaultAccent,
  initialScenarioId,
  onProfileUpdated,
}: RoleplayChatProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const [filterLevel, setFilterLevel] = useState<SchoolLevel>(profile.schoolLevel);
  const [scenarios, setScenarios] = useState<LessonRecord[]>([]);
  const [selected, setSelected] = useState<LessonRecord | null>(null);
  const [messages, setMessages] = useState<ChatMessageRecord[]>([]);
  const [input, setInput] = useState("");
  const [sending, setSending] = useState(false);

  const [showVi, setShowVi] = useState(true);
  const [showHints, setShowHints] = useState(true);
  const [goalsExpanded, setGoalsExpanded] = useState(false);
  const [gradeFilter, setGradeFilter] = useState<GradeFilter>("all");
  const [tierFilter, setTierFilter] = useState<TierFilter>("all");
  const [progressMap, setProgressMap] = useState<Record<string, LessonProgressItem>>({});

  const refreshProgress = () => {
    api
      .listLessonProgress(profile.id)
      .then((items) => {
        const next: Record<string, LessonProgressItem> = {};
        items.forEach((it) => {
          next[it.lessonId] = it;
        });
        setProgressMap(next);
      })
      .catch(console.error);
  };

  const filteredScenarios = filterLessonsByGradeAndTier(scenarios, gradeFilter, tierFilter);

  useEffect(() => {
    if (filteredScenarios.length === 0) return;
    if (!selected || !filteredScenarios.some((s) => s.id === selected.id)) {
      setSelected(filteredScenarios[0]);
    }
  }, [gradeFilter, tierFilter, scenarios]);

  useEffect(() => {
    refreshProgress();
  }, [profile.id]);

  // Voice & Hands-Free State
  const [isRecording, setIsRecording] = useState(false);
  const [handsFree, setHandsFree] = useState(false);
  const [aiSpeaking, setAiSpeaking] = useState(false);
  const [waveBars, setWaveBars] = useState<number[]>(Array(20).fill(10));
  const [voiceNotice, setVoiceNotice] = useState<string | null>(null);
  const [voiceBlobs, setVoiceBlobs] = useState<Record<string, string>>({});

  // Word Lookup in Chat
  const [lookupWord, setLookupWord] = useState<ReadingWordLookup | null>(null);
  const [lookingUp, setLookingUp] = useState(false);
  const [savedWordMsg, setSavedWordMsg] = useState<string | null>(null);

  // Custom Scenario Modal
  const [customOpen, setCustomOpen] = useState(false);
  const [customTitle, setCustomTitle] = useState("");
  const [customPersona, setCustomPersona] = useState("");
  const [customDesc, setCustomDesc] = useState("");
  const [creatingCustom, setCreatingCustom] = useState(false);
  const [customErr, setCustomErr] = useState<string | null>(null);

  // Session Summary Modal
  const [summary, setSummary] = useState<RoleplaySessionSummary | null>(null);
  const [evaluatingSession, setEvaluatingSession] = useState(false);
  const [savedPhraseMap, setSavedPhraseMap] = useState<Record<string, boolean>>({});
  const [savedChatMistake, setSavedChatMistake] = useState<Record<string, boolean>>({});

  const recorderRef = useRef<WavMicRecorder | null>(null);
  const speechRecRef = useRef<ParallelSpeechTranscriber | null>(null);
  const handsFreeRef = useRef(handsFree);
  const isRecordingRef = useRef(isRecording);
  const sendingRef = useRef(sending);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  handsFreeRef.current = handsFree;
  isRecordingRef.current = isRecording;
  sendingRef.current = sending;

  useEffect(() => subscribeSpeakingState(setAiSpeaking), []);

  useEffect(() => {
    setFilterLevel(profile.schoolLevel);
  }, [profile.id, profile.schoolLevel]);

  useEffect(() => {
    api
      .listLessons(filterLevel, "roleplay")
      .then((list) => {
        setScenarios(list);
        setSelected((prev) => {
          if (initialScenarioId) {
            const matched = list.find((l) => l.id === initialScenarioId);
            if (matched) return matched;
          }
          if (prev && list.some((l) => l.id === prev.id)) return prev;
          return list[0] ?? null;
        });
      })
      .catch(console.error);
  }, [filterLevel, initialScenarioId]);

  useEffect(() => {
    if (!selected) return;
    setSummary(null);
    setLookupWord(null);
    setVoiceNotice(null);
    api
      .listChatMessages(profile.id, selected.id)
      .then(setMessages)
      .catch(console.error);
  }, [profile.id, selected?.id]);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages.length, sending]);

  // Clean up on unmount
  useEffect(() => {
    return () => {
      handsFreeRef.current = false;
      stopSpeaking();
      if (recorderRef.current && isRecordingRef.current) {
        recorderRef.current.stop().catch(() => {});
      }
    };
  }, []);

  const scenarioContent = (selected?.content ?? {}) as unknown as RoleplayContent;
  const goals = scenarioContent.goals ?? [];
  const voiceRole: VoiceRole =
    scenarioContent.voiceRole ??
    (profile.schoolLevel === "cap1"
      ? "kid_friendly"
      : profile.schoolLevel === "cap2"
      ? "teacher"
      : "academic");

  const completedGoals = useMemo(() => {
    const set = new Set<number>();
    for (const m of messages) {
      for (const idx of m.completedGoals ?? []) {
        set.add(idx);
      }
    }
    return Array.from(set).sort((a, b) => a - b);
  }, [messages]);

  const latestHints: RoleplayHint[] = useMemo(() => {
    const lastAssistant = [...messages]
      .reverse()
      .find((m) => m.role === "assistant" && m.hints && m.hints.length > 0);
    if (lastAssistant) return lastAssistant.hints;
    return normalizeHints(scenarioContent.starterHints);
  }, [messages, scenarioContent.starterHints]);

  const submitTurn = useCallback(
    async (opts: {
      text?: string;
      audioBase64?: string;
      localBlobUrl?: string;
    }) => {
      if (!selected || sendingRef.current) return;
      const cleanText = (opts.text ?? "").trim();
      if (!cleanText && !opts.audioBase64) return;

      setSending(true);
      sendingRef.current = true;
      setVoiceNotice(null);

      try {
        const resp = await api.sendRoleplayTurn({
          profileId: profile.id,
          scenarioId: selected.id,
          scenarioTitle: selected.title,
          schoolLevel: profile.schoolLevel,
          persona: scenarioContent.persona,
          goals,
          completedGoals,
          userMessage: cleanText,
          audioBase64: opts.audioBase64,
        });

        const updatedMsgs = await api.listChatMessages(profile.id, selected.id);
        setMessages(updatedMsgs);

        if (opts.localBlobUrl) {
          const lastUserMsg = [...updatedMsgs].reverse().find((m) => m.role === "user");
          if (lastUserMsg) {
            setVoiceBlobs((prev) => ({
              ...prev,
              [lastUserMsg.id]: opts.localBlobUrl!,
            }));
          }
        }

        const ov = await api.getProgressOverview(profile.id);
        onProfileUpdated(ov.profile);
        refreshProgress();

        await speakEnglish(
          resp.replyEn,
          defaultAccent,
          theme.defaultSpeechRate,
          voiceRole
        );

        // If hands-free mode is still enabled, automatically re-arm microphone after AI finishes speaking
        if (handsFreeRef.current && !resp.safetyFlagged) {
          setTimeout(() => {
            if (handsFreeRef.current && !isRecordingRef.current && !sendingRef.current) {
              void startRecording(true);
            }
          }, 250);
        }
      } catch (e) {
        setVoiceNotice(`Không gửi được lượt hội thoại: ${String(e)}`);
        setHandsFree(false);
      } finally {
        setSending(false);
        sendingRef.current = false;
      }
    },
    [
      selected,
      profile.id,
      profile.schoolLevel,
      scenarioContent.persona,
      goals,
      completedGoals,
      defaultAccent,
      theme.defaultSpeechRate,
      voiceRole,
      onProfileUpdated,
    ]
  );

  const stopRecordingAndSend = useCallback(
    async (fromVad = false) => {
      const rec = recorderRef.current;
      if (!rec || !isRecordingRef.current) return;

      setIsRecording(false);
      isRecordingRef.current = false;
      setWaveBars(Array(20).fill(10));

      const sttText = speechRecRef.current?.stopAndGet() ?? "";
      const res = await rec.stop();
      recorderRef.current = null;

      if (fromVad && !res.heardSpeech && !sttText.trim()) {
        setVoiceNotice(
          "Chế độ Rảnh tay tạm dừng do chưa nghe thấy giọng nói. Bấm Micro để nói tiếp nhé!"
        );
        setHandsFree(false);
        return;
      }

      await submitTurn({
        text: sttText,
        audioBase64: res.wavBase64,
        localBlobUrl: res.blobUrl,
      });
    },
    [submitTurn]
  );

  const startRecording = useCallback(
    async (withVad: boolean) => {
      if (isRecordingRef.current || sendingRef.current) return;
      setVoiceNotice(null);
      // Barge-in: immediately silence AI before opening mic
      stopSpeaking();

      const rec = new WavMicRecorder();
      recorderRef.current = rec;
      const stt = new ParallelSpeechTranscriber();
      speechRecRef.current = stt;

      try {
        await rec.start(
          (bars) => setWaveBars(bars),
          withVad
            ? {
                onAutoStop: () => {
                  void stopRecordingAndSend(true);
                },
                options: {
                  speechThreshold: 10,
                  silenceTimeoutMs: 1300,
                  minSpeechMs: 320,
                  maxTurnMs: 14000,
                },
              }
            : undefined
        );
        stt.start(defaultAccent);
        setIsRecording(true);
        isRecordingRef.current = true;
      } catch (e) {
        recorderRef.current = null;
        setHandsFree(false);
        setVoiceNotice(
          `Không mở được micro (${
            e instanceof Error ? e.message : String(e)
          }). Bạn vẫn có thể gõ câu tiếng Anh hoặc bấm Gợi ý để trò chuyện!`
        );
      }
    },
    [defaultAccent, stopRecordingAndSend]
  );

  // Spacebar Push-to-Talk shortcut (when focus is NOT inside text inputs)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.code !== "Space" || e.repeat) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      e.preventDefault();
      if (!isRecordingRef.current && !sendingRef.current) {
        void startRecording(false);
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code !== "Space") return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
      if (isRecordingRef.current && !handsFreeRef.current) {
        e.preventDefault();
        void stopRecordingAndSend(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
    };
  }, [startRecording, stopRecordingAndSend]);

  const handleToggleHandsFree = async () => {
    if (handsFree) {
      setHandsFree(false);
      handsFreeRef.current = false;
      if (isRecordingRef.current && recorderRef.current) {
        setIsRecording(false);
        isRecordingRef.current = false;
        speechRecRef.current?.stopAndGet();
        await recorderRef.current.stop();
        recorderRef.current = null;
        setWaveBars(Array(20).fill(10));
      }
    } else {
      setHandsFree(true);
      handsFreeRef.current = true;
      await startRecording(true);
    }
  };

  const handleMicButton = async () => {
    if (isRecording) {
      await stopRecordingAndSend(false);
    } else {
      await startRecording(handsFree);
    }
  };

  const handleSendText = async (customText?: string) => {
    const msg = (customText ?? input).trim();
    if (!msg) return;
    if (!customText) setInput("");
    await submitTurn({ text: msg });
  };

  const handleClear = async () => {
    if (!selected) return;
    stopSpeaking();
    setHandsFree(false);
    await api.clearChatHistory(profile.id, selected.id);
    setMessages([]);
    setVoiceBlobs({});
    setSummary(null);
  };

  const handleWordClick = async (rawToken: string, contextSentence: string) => {
    const clean = rawToken.replace(/[^a-zA-Z'-]/g, "").trim();
    if (!clean) return;
    setSavedWordMsg(null);
    setLookingUp(true);
    void speakEnglish(clean, defaultAccent, 0.85, voiceRole);
    try {
      const res = await api.lookupReadingWord({
        word: clean,
        contextSentence,
        schoolLevel: profile.schoolLevel,
      });
      setLookupWord(res);
    } catch (e) {
      console.error(e);
    } finally {
      setLookingUp(false);
    }
  };

  const handleSaveWordToSrs = async () => {
    if (!lookupWord) return;
    await api.addVocabCard({
      profileId: profile.id,
      word: lookupWord.word,
      phonetic: lookupWord.phonetic,
      meaningVi: lookupWord.meaningVi,
      partOfSpeech: lookupWord.partOfSpeech,
      exampleEn: lookupWord.exampleEn,
      exampleVi: lookupWord.exampleVi,
      schoolLevel: profile.schoolLevel,
    });
    setSavedWordMsg(`Đã lưu "${lookupWord.word}" vào Sổ tay SRS!`);
  };

  const handleCreateCustomScenario = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!customTitle.trim() || !customPersona.trim() || !customDesc.trim()) return;
    setCreatingCustom(true);
    setCustomErr(null);
    try {
      const created = await api.createCustomRoleplayScenario({
        schoolLevel: filterLevel,
        titleVi: customTitle.trim(),
        persona: customPersona.trim(),
        settingDesc: customDesc.trim(),
      });
      setScenarios((prev) => [created, ...prev]);
      setSelected(created);
      setCustomTitle("");
      setCustomPersona("");
      setCustomDesc("");
      setCustomOpen(false);
    } catch (err) {
      setCustomErr(String(err));
    } finally {
      setCreatingCustom(false);
    }
  };

  const handleEvaluateSession = async () => {
    if (!selected) return;
    setHandsFree(false);
    stopSpeaking();
    setEvaluatingSession(true);
    try {
      const res = await api.evaluateRoleplaySession({
        profileId: profile.id,
        scenarioId: selected.id,
        scenarioTitle: selected.title,
        schoolLevel: profile.schoolLevel,
        goalsCount: goals.length,
        completedGoalsCount: completedGoals.length,
      });
      setSummary(res);
      setSavedPhraseMap({});
      const ov = await api.getProgressOverview(profile.id);
      onProfileUpdated(ov.profile);
    } catch (e) {
      setVoiceNotice(String(e));
    } finally {
      setEvaluatingSession(false);
    }
  };

  const handleSavePhraseToSrs = async (item: UsefulPhraseItem) => {
    await api.addVocabCard({
      profileId: profile.id,
      word: item.phrase,
      phonetic: item.phonetic,
      meaningVi: item.meaningVi,
      partOfSpeech: "phrase",
      exampleEn: item.exampleEn,
      exampleVi: item.exampleVi,
      schoolLevel: profile.schoolLevel,
    });
    setSavedPhraseMap((prev) => ({ ...prev, [item.phrase]: true }));
  };

  const renderClickableTokens = (text: string) =>
    text.split(/(\s+)/).map((part, idx) => {
      if (/^\s+$/.test(part)) return <span key={idx}>{part}</span>;
      return (
        <button
          key={idx}
          type="button"
          onClick={() => void handleWordClick(part, text)}
          className="inline rounded px-0.5 text-left transition hover:bg-violet-100 hover:text-violet-950 cursor-pointer"
          title="Bấm để nghe & tra nghĩa từ này"
        >
          {part}
        </button>
      );
    });

  return (
    <div className="space-y-4">
      {/* Top Scenario Selection */}
      <div className={`border border-slate-200 bg-white p-5 shadow-sm ${theme.cardRadius}`}>
        <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
          <div>
            <h2 className="flex items-center gap-2 text-xl font-bold text-slate-900">
              <MessageCircle className="h-6 w-6 text-violet-600" />
              Gia sư Giao tiếp Giọng nói & Nhập vai AI
            </h2>
            <p className="mt-0.5 flex items-center gap-1.5 text-xs font-medium text-emerald-700">
              <ShieldCheck className="h-4 w-4" />
              Hỗ trợ Push-to-Talk (giữ Space), Rảnh tay (VAD), sửa câu tự nhiên & bảo vệ an toàn K-12.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            {(["cap1", "cap2", "cap3"] as const).map((lv) => (
              <button
                key={lv}
                onClick={() => setFilterLevel(lv)}
                className={`rounded-lg px-3 py-1.5 text-xs font-bold cursor-pointer ${
                  filterLevel === lv
                    ? `${theme.accentBg} text-white`
                    : "bg-slate-100 text-slate-600 hover:bg-slate-200"
                }`}
              >
                {lv.toUpperCase()}
              </button>
            ))}
            <button
              onClick={() => setCustomOpen(true)}
              className="inline-flex items-center gap-1 rounded-lg border border-violet-300 bg-violet-50 px-3 py-1.5 text-xs font-bold text-violet-800 hover:bg-violet-100 cursor-pointer"
            >
              <Plus className="h-3.5 w-3.5" />
              Tạo tình huống
            </button>
          </div>
        </div>

        <GradeTierFilter
          gradeFilter={gradeFilter}
          tierFilter={tierFilter}
          profileGrade={profile.grade}
          onChangeGrade={(g) => {
            setGradeFilter(g);
            if (typeof g === "number") {
              setFilterLevel(g <= 5 ? "cap1" : "cap2");
            }
          }}
          onChangeTier={setTierFilter}
        />

        <div className="mt-3 flex flex-wrap gap-2">
          {filterLessonsByGradeAndTier(scenarios, gradeFilter, tierFilter).map((sc) => {
            const done = progressMap[sc.id];
            const tm = getTierMeta(sc.difficultyTier);
            return (
              <button
                key={sc.id}
                onClick={() => setSelected(sc)}
                className={`inline-flex items-center gap-1.5 rounded-xl border px-3.5 py-2 text-left text-sm transition cursor-pointer ${
                  selected?.id === sc.id
                    ? "border-violet-500 bg-violet-50 font-semibold text-violet-900 shadow-xs"
                    : "border-slate-200 bg-slate-50 text-slate-700 hover:bg-slate-100"
                }`}
              >
                <span>
                  {sc.isCustom && "✨ "}
                  {sc.titleVi}
                </span>
                <span className={`rounded border px-1.5 py-0 text-[10px] font-bold ${tm.badgeCls}`}>{tm.labelVi}</span>
                <span className="text-[11px] text-slate-400">{sc.cefr}</span>
                {done && (
                  <span className="rounded-full bg-emerald-100 px-1.5 py-0.5 text-[10px] font-bold text-emerald-800">
                    ✓ {done.bestScore}%
                  </span>
                )}
              </button>
            );
          })}
        </div>
      </div>

      {selected && (
        <div className={`flex flex-col border border-slate-200 bg-white shadow-sm ${theme.cardRadius} overflow-hidden`}>
          {/* Chat Header + Voice Controls */}
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-200 bg-slate-50 px-5 py-3">
            <div className="flex items-center gap-3">
              <div
                className={`flex h-9 w-9 items-center justify-center rounded-full text-base transition ${
                  aiSpeaking
                    ? "bg-violet-600 text-white ring-4 ring-violet-200 animate-pulse"
                    : "bg-violet-100 text-violet-800"
                }`}
              >
                🎭
              </div>
              <div>
                <div className="text-sm font-bold text-slate-900">
                  {scenarioContent.persona}
                  <span className="ml-2 text-xs font-medium text-slate-500">
                    ({selected.cefr})
                  </span>
                </div>
                <div className="text-[11px] font-semibold text-slate-500">
                  {aiSpeaking
                    ? "🔊 AI đang nói (bấm Micro để ngắt lời)..."
                    : isRecording
                    ? handsFree
                      ? "🎙️ Chế độ Rảnh tay đang nghe — hãy nói xong và nghỉ 1 giây..."
                      : "🎙️ Đang thu âm..."
                    : sending
                    ? "🤖 Gia sư AI đang phản hồi..."
                    : "Bấm Micro hoặc giữ phím Space để nói"}
                </div>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2">
              <button
                onClick={handleToggleHandsFree}
                className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-bold transition cursor-pointer ${
                  handsFree
                    ? "bg-emerald-600 text-white shadow-xs"
                    : "bg-white border border-slate-200 text-slate-700 hover:bg-slate-100"
                }`}
                title="Tự động ngắt khi dừng nói và lắng nghe tiếp sau khi AI trả lời"
              >
                <Headphones className="h-3.5 w-3.5" />
                {handsFree ? "Rảnh tay: BẬT" : "Rảnh tay"}
              </button>

              <button
                onClick={() => setShowVi((v) => !v)}
                className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-bold cursor-pointer ${
                  showVi
                    ? "bg-sky-100 text-sky-800"
                    : "bg-white border border-slate-200 text-slate-600"
                }`}
              >
                <Languages className="h-3.5 w-3.5" />
                {showVi ? "Dịch Việt" : "Ẩn dịch"}
              </button>

              <button
                onClick={() => setShowHints((v) => !v)}
                className={`inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-bold cursor-pointer ${
                  showHints
                    ? "bg-amber-100 text-amber-800"
                    : "bg-white border border-slate-200 text-slate-600"
                }`}
              >
                <Lightbulb className="h-3.5 w-3.5" />
                Gợi ý
              </button>

              <button
                onClick={handleEvaluateSession}
                disabled={evaluatingSession || messages.length === 0}
                className="inline-flex items-center gap-1 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-bold text-white hover:bg-indigo-700 disabled:opacity-45 cursor-pointer"
              >
                <Award className="h-3.5 w-3.5" />
                {evaluatingSession ? "Đang tổng kết..." : "Tổng kết"}
              </button>

              <button
                onClick={handleClear}
                className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-semibold text-slate-600 hover:bg-rose-50 hover:text-rose-700 cursor-pointer"
              >
                <Trash2 className="h-3.5 w-3.5" />
                Làm mới
              </button>
            </div>
          </div>

          {/* Conversation Goals Checklist */}
          {goals.length > 0 && (
            <div className="border-b border-slate-200 bg-indigo-50/50 px-4 py-2.5 sm:px-5">
              <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
                <button
                  type="button"
                  onClick={() => setGoalsExpanded((v) => !v)}
                  className="flex items-center gap-2 font-bold text-indigo-900 md:cursor-default cursor-pointer"
                >
                  <span>
                    🎯 Nhiệm vụ giao tiếp ({completedGoals.length}/{goals.length}):
                  </span>
                  <span className="rounded-md bg-white px-2 py-0.5 text-[10px] text-indigo-700 border border-indigo-200 md:hidden">
                    {goalsExpanded ? "Thu gọn ▲" : "Xem chi tiết ▼"}
                  </span>
                </button>
                <div className={`${goalsExpanded ? "flex" : "hidden"} md:flex flex-wrap gap-2`}>
                  {goals.map((g, i) => {
                    const done = completedGoals.includes(i);
                    return (
                      <span
                        key={i}
                        className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 font-medium ${
                          done
                            ? "bg-emerald-100 text-emerald-800 line-through decoration-emerald-500/60"
                            : "bg-white text-slate-700 border border-slate-200"
                        }`}
                      >
                        {done ? (
                          <CheckCircle2 className="h-3.5 w-3.5 text-emerald-600" />
                        ) : (
                          <Circle className="h-3.5 w-3.5 text-slate-400" />
                        )}
                        {g}
                      </span>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {/* Messages Stream */}
          <div className="h-[370px] overflow-y-auto p-5 space-y-4 bg-slate-50/40">
            {/* Opening AI Bubble */}
            <div className="flex flex-col items-start max-w-[88%]">
              <div className="rounded-2xl rounded-tl-sm border border-violet-200 bg-white p-4 shadow-sm space-y-1.5">
                <div className="flex items-start justify-between gap-3">
                  <div className="text-sm font-semibold text-slate-900 leading-relaxed">
                    {renderClickableTokens(scenarioContent.openingEn || "")}
                  </div>
                  <div className="flex shrink-0 gap-1">
                    <button
                      onClick={() =>
                        void speakEnglish(
                          scenarioContent.openingEn || "",
                          defaultAccent,
                          theme.defaultSpeechRate,
                          voiceRole
                        )
                      }
                      className="rounded-lg bg-violet-50 p-1.5 text-violet-700 hover:bg-violet-100 cursor-pointer"
                      title="Nghe tốc độ chuẩn"
                    >
                      <Volume2 className="h-4 w-4" />
                    </button>
                    <button
                      onClick={() =>
                        void speakEnglish(
                          scenarioContent.openingEn || "",
                          defaultAccent,
                          0.75,
                          voiceRole
                        )
                      }
                      className="rounded-lg bg-amber-50 px-2 py-1 text-[11px] font-bold text-amber-800 hover:bg-amber-100 cursor-pointer"
                      title="Nghe chậm 0.75x"
                    >
                      0.75x
                    </button>
                  </div>
                </div>
                {showVi && (
                  <div className="flex items-start justify-between gap-2">
                    <p className="text-xs text-slate-500">{scenarioContent.openingVi}</p>
                    <button
                      type="button"
                      onClick={() =>
                        void speakText(scenarioContent.openingVi || "", {
                          lang: "vi",
                          rate: theme.defaultSpeechRate,
                          kidEmotionCue: profile.schoolLevel === "cap1",
                        })
                      }
                      className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-slate-100 px-2 py-0.5 text-[11px] font-bold text-slate-700 hover:bg-slate-200 cursor-pointer"
                      title="Nghe dịch tiếng Việt"
                    >
                      <Volume2 className="h-3 w-3" /> Nghe dịch
                    </button>
                  </div>
                )}
              </div>
            </div>

            {messages.map((m) => (
              <div
                key={m.id}
                className={`flex flex-col ${
                  m.role === "user" ? "items-end" : "items-start"
                }`}
              >
                <div
                  className={`max-w-[88%] rounded-2xl p-4 shadow-sm ${
                    m.role === "user"
                      ? "rounded-tr-sm bg-indigo-600 text-white"
                      : "rounded-tl-sm border border-violet-200 bg-white text-slate-900"
                  }`}
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="text-sm font-medium leading-relaxed">
                      {m.role === "assistant"
                        ? renderClickableTokens(m.contentEn)
                        : m.contentEn}
                    </div>
                    {m.role === "assistant" && (
                      <div className="flex shrink-0 gap-1">
                        <button
                          onClick={() =>
                            void speakEnglish(
                              m.contentEn,
                              defaultAccent,
                              theme.defaultSpeechRate,
                              voiceRole
                            )
                          }
                          className="rounded-lg bg-violet-50 p-1.5 text-violet-700 hover:bg-violet-100 cursor-pointer"
                          title="Nghe lại"
                        >
                          <Volume2 className="h-4 w-4" />
                        </button>
                        <button
                          onClick={() =>
                            void speakEnglish(
                              m.contentEn,
                              defaultAccent,
                              0.75,
                              voiceRole
                            )
                          }
                          className="rounded-lg bg-amber-50 px-2 py-1 text-[11px] font-bold text-amber-800 hover:bg-amber-100 cursor-pointer"
                          title="Nghe chậm 0.75x"
                        >
                          0.75x
                        </button>
                      </div>
                    )}
                  </div>

                  {m.role === "user" && voiceBlobs[m.id] && (
                    <div className="mt-2">
                      <audio
                        controls
                        src={voiceBlobs[m.id]}
                        className="h-7 w-52 opacity-95"
                      />
                    </div>
                  )}

                  {showVi && m.contentVi && (
                    <div className="mt-1.5 flex items-start justify-between gap-2">
                      <p className="text-xs text-slate-500">{m.contentVi}</p>
                      <button
                        type="button"
                        onClick={() =>
                          void speakText(m.contentVi!, {
                            lang: "vi",
                            rate: theme.defaultSpeechRate,
                            kidEmotionCue: profile.schoolLevel === "cap1",
                          })
                        }
                        className="shrink-0 inline-flex items-center gap-1 rounded-lg bg-slate-100 px-2 py-0.5 text-[11px] font-bold text-slate-700 hover:bg-slate-200 cursor-pointer"
                        title="Nghe dịch tiếng Việt"
                      >
                        <Volume2 className="h-3 w-3" /> Nghe dịch
                      </button>
                    </div>
                  )}

                  {/* Inline Grammar, Natural Upgrade & Pronunciation Coaching */}
                  {(m.correctedEn || m.nativeUpgradeEn || m.pronunciationNoteVi || m.feedbackVi) && (
                    <div className="mt-2.5 space-y-1.5 border-t border-slate-100 pt-2 text-xs">
                      {m.correctedEn && (
                        <div className="flex items-center justify-between gap-2 rounded-lg bg-rose-50 px-2.5 py-1.5 text-rose-900">
                          <span>
                            ✏️ <strong>Chỉnh ngữ pháp:</strong>{" "}
                            <span className="font-semibold text-emerald-800">
                              {m.correctedEn}
                            </span>
                          </span>
                          <button
                            type="button"
                            disabled={Boolean(savedChatMistake[m.id])}
                            onClick={async () => {
                              await api.addMistakeNote({
                                profileId: profile.id,
                                sourceSkill: "roleplay",
                                itemText: m.correctedEn!,
                                correctionText: m.nativeUpgradeEn ?? m.correctedEn!,
                                noteVi: m.feedbackVi ?? "Mẫu câu cần nhớ khi giao tiếp AI.",
                              });
                              setSavedChatMistake((prev) => ({ ...prev, [m.id]: true }));
                            }}
                            className="shrink-0 rounded bg-white px-2 py-0.5 text-[11px] font-bold text-rose-800 border border-rose-200 hover:bg-rose-100 disabled:opacity-60 cursor-pointer"
                          >
                            {savedChatMistake[m.id] ? "✓ Đã lưu" : "+ Lưu câu sửa"}
                          </button>
                        </div>
                      )}
                      {m.nativeUpgradeEn && (
                        <div className="flex items-center justify-between gap-2 rounded-lg bg-emerald-50 px-2.5 py-1.5 text-emerald-950">
                          <span>
                            ✨ <strong>Nói tự nhiên hơn:</strong> {m.nativeUpgradeEn}
                          </span>
                          <button
                            onClick={() =>
                              void speakEnglish(
                                m.nativeUpgradeEn!,
                                defaultAccent,
                                0.9,
                                voiceRole
                              )
                            }
                            className="shrink-0 rounded bg-white px-1.5 py-0.5 text-[11px] font-bold text-emerald-700 border border-emerald-200 cursor-pointer"
                          >
                            Nghe
                          </button>
                        </div>
                      )}
                      {m.pronunciationNoteVi && (
                        <div className="flex items-start justify-between gap-2 rounded-lg bg-sky-50 px-2.5 py-1.5 text-sky-900">
                          <span>
                            🎙️ <strong>Phát âm:</strong> {m.pronunciationNoteVi}
                          </span>
                          <button
                            type="button"
                            onClick={() =>
                              void speakText(m.pronunciationNoteVi!, {
                                lang: "vi",
                                kidEmotionCue: profile.schoolLevel === "cap1",
                              })
                            }
                            className="shrink-0 inline-flex items-center gap-1 rounded-md bg-white px-2 py-0.5 text-[11px] font-bold text-sky-800 border border-sky-200 hover:bg-sky-100 cursor-pointer"
                          >
                            <Volume2 className="h-3 w-3" /> Nghe
                          </button>
                        </div>
                      )}
                      {m.feedbackVi && (
                        <div className="flex items-start justify-between gap-2 rounded-lg bg-amber-50 px-2.5 py-1.5 text-amber-900">
                          <span>💡 {m.feedbackVi}</span>
                          <button
                            type="button"
                            onClick={() =>
                              void speakText(m.feedbackVi!, {
                                lang: "vi",
                                kidEmotionCue: profile.schoolLevel === "cap1",
                              })
                            }
                            className="shrink-0 inline-flex items-center gap-1 rounded-md bg-white px-2 py-0.5 text-[11px] font-bold text-amber-900 border border-amber-200 hover:bg-amber-100 cursor-pointer"
                          >
                            <Volume2 className="h-3 w-3" /> Nghe giải thích
                          </button>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              </div>
            ))}
            <div ref={bottomRef} />
          </div>

          {/* Click-to-Lookup Dictionary Strip */}
          {(lookingUp || lookupWord) && (
            <div className="flex flex-wrap items-center justify-between gap-3 border-t border-emerald-200 bg-emerald-50/80 px-5 py-2.5 text-xs">
              {lookingUp ? (
                <span className="font-medium text-emerald-800">
                  Đang tra từ & ngữ cảnh...
                </span>
              ) : (
                lookupWord && (
                  <>
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-extrabold text-emerald-900">
                        {lookupWord.word}
                      </span>
                      <span className="font-mono text-slate-600">
                        {lookupWord.phonetic}
                      </span>
                      <span className="rounded bg-white px-2 py-0.5 font-bold text-emerald-800">
                        {lookupWord.meaningVi}
                      </span>
                      <span className="text-slate-600">{lookupWord.explanationVi}</span>
                    </div>
                    <div className="flex items-center gap-2">
                      <button
                        onClick={handleSaveWordToSrs}
                        className="inline-flex items-center gap-1 rounded-lg bg-sky-600 px-3 py-1 font-bold text-white hover:bg-sky-700 cursor-pointer"
                      >
                        <BookmarkPlus className="h-3.5 w-3.5" />
                        Lưu SRS
                      </button>
                      {savedWordMsg && (
                        <span className="font-bold text-emerald-800">
                          {savedWordMsg}
                        </span>
                      )}
                      <button
                        onClick={() => setLookupWord(null)}
                        className="text-slate-400 hover:text-slate-700 cursor-pointer"
                      >
                        <X className="h-4 w-4" />
                      </button>
                    </div>
                  </>
                )
              )}
            </div>
          )}

          {/* Scaffolded Hints Bar */}
          {showHints && latestHints.length > 0 && (
            <div className="border-t border-slate-200 bg-amber-50/60 px-5 py-2.5">
              <div className="mb-1.5 text-[11px] font-bold uppercase text-amber-800">
                Gợi ý câu trả lời (Bấm loa để nghe trước, bấm câu để gửi):
              </div>
              <div className="flex flex-wrap gap-2">
                {latestHints.map((h, i) => (
                  <div
                    key={i}
                    className="inline-flex items-center overflow-hidden rounded-xl border border-amber-200 bg-white shadow-2xs"
                  >
                    <button
                      type="button"
                      onClick={() =>
                        void speakEnglish(h.en, defaultAccent, 0.85, voiceRole)
                      }
                      className="border-r border-amber-100 px-2 py-1.5 text-amber-700 hover:bg-amber-50 cursor-pointer"
                      title="Nghe mẫu trước khi nói"
                    >
                      <Volume2 className="h-3.5 w-3.5" />
                    </button>
                    <button
                      type="button"
                      onClick={() => void handleSendText(h.en)}
                      className="px-3 py-1 text-left hover:bg-amber-50 cursor-pointer"
                    >
                      <div className="text-xs font-semibold text-slate-900">{h.en}</div>
                      {h.vi && (
                        <div className="text-[11px] text-slate-500">{h.vi}</div>
                      )}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          {/* Live Recording Waveform & Voice Notice */}
          {(isRecording || voiceNotice) && (
            <div className="border-t border-slate-200 bg-slate-50 px-5 py-2">
              {isRecording && (
                <div className="flex items-center justify-between gap-4">
                  <span className="text-xs font-bold text-rose-600 animate-pulse">
                    🎙️ Đang thu âm 16kHz WAV...{" "}
                    {handsFree
                      ? "(Im lặng 1.3s để tự gửi)"
                      : "(Bấm Dừng hoặc thả Space để gửi)"}
                  </span>
                  <div className="flex h-7 items-end gap-1">
                    {waveBars.map((h, i) => (
                      <div
                        key={i}
                        className="w-1.5 rounded-full bg-rose-500 transition-all duration-75"
                        style={{ height: `${Math.max(15, h)}%` }}
                      />
                    ))}
                  </div>
                </div>
              )}
              {voiceNotice && (
                <p className="text-xs font-medium text-amber-800">{voiceNotice}</p>
              )}
            </div>
          )}

          {/* Composer */}
          <div className="flex items-center gap-2 border-t border-slate-200 bg-white p-3 sm:p-3.5">
            <button
              onClick={handleMicButton}
              disabled={sending}
              className={`inline-flex min-h-[48px] shrink-0 items-center gap-1.5 rounded-xl px-4 py-2.5 text-xs font-bold transition cursor-pointer ${
                isRecording
                  ? "bg-rose-600 text-white shadow-sm animate-pulse"
                  : "bg-rose-50 text-rose-700 border border-rose-200 hover:bg-rose-100"
              }`}
              title="Bấm để nói (hoặc nhấn giữ phím Space)"
            >
              {isRecording ? (
                <>
                  <Square className="h-4 w-4" /> Dừng & Gửi
                </>
              ) : (
                <>
                  <Mic className="h-4 w-4" /> Nói (Space)
                </>
              )}
            </button>

            <input
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                  e.preventDefault();
                  void handleSendText();
                }
              }}
              placeholder="Nói bằng Micro hoặc gõ câu tiếng Anh của bạn..."
              className="flex-1 rounded-xl border border-slate-300 px-4 py-2.5 text-sm focus:border-violet-500 focus:outline-none"
            />

            <button
              onClick={() => void handleSendText()}
              disabled={sending || !input.trim()}
              className="inline-flex items-center gap-1.5 rounded-xl bg-violet-600 px-5 py-2.5 text-sm font-bold text-white hover:bg-violet-700 disabled:opacity-50 cursor-pointer"
            >
              <Send className="h-4 w-4" />
              {sending ? "Đang gửi..." : "Gửi"}
            </button>
          </div>
        </div>
      )}

      {/* Session Summary Card */}
      {summary && (
        <div className={`border-2 border-indigo-200 bg-white p-6 shadow-md space-y-4 ${theme.cardRadius}`}>
          <div className="flex items-start justify-between gap-4">
            <div>
              <span className="inline-flex items-center gap-1 rounded-full bg-indigo-100 px-3 py-0.5 text-xs font-bold text-indigo-800">
                <Sparkles className="h-3.5 w-3.5" />
                Tổng kết buổi giao tiếp (+{summary.xpAwarded} XP)
              </span>
              <h3 className="mt-2 text-lg font-bold text-slate-900">
                {summary.summaryVi}
              </h3>
            </div>
            <button
              onClick={() => setSummary(null)}
              className="rounded-lg p-1 text-slate-400 hover:bg-slate-100 cursor-pointer"
            >
              <X className="h-5 w-5" />
            </button>
          </div>

          <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <div className="rounded-xl bg-indigo-50 p-3 text-center">
              <div className="text-xs font-semibold text-indigo-700">Tổng điểm</div>
              <div className="text-2xl font-extrabold text-indigo-900">
                {summary.overallScore}/100
              </div>
            </div>
            <div className="rounded-xl bg-sky-50 p-3 text-center">
              <div className="text-xs font-semibold text-sky-700">Độ trôi chảy</div>
              <div className="text-2xl font-extrabold text-sky-900">
                {summary.fluencyScore}%
              </div>
            </div>
            <div className="rounded-xl bg-emerald-50 p-3 text-center">
              <div className="text-xs font-semibold text-emerald-700">Ngữ pháp</div>
              <div className="text-2xl font-extrabold text-emerald-900">
                {summary.grammarScore}%
              </div>
            </div>
            <div className="rounded-xl bg-amber-50 p-3 text-center">
              <div className="text-xs font-semibold text-amber-700">Mục tiêu</div>
              <div className="text-2xl font-extrabold text-amber-900">
                {summary.goalCompletionPercent}%
              </div>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <div className="rounded-xl bg-slate-50 p-4 space-y-1.5 text-sm">
              <div className="font-bold text-slate-800">🌟 Điểm mạnh nổi bật:</div>
              <ul className="list-disc pl-5 text-slate-700 space-y-1">
                {summary.strengthsVi.map((s, i) => (
                  <li key={i}>{s}</li>
                ))}
              </ul>
              <p className="pt-2 text-xs font-semibold text-indigo-700">
                🎯 Gợi ý tiếp theo: {summary.nextFocusVi}
              </p>
            </div>

            <div className="rounded-xl bg-emerald-50/70 p-4 space-y-2">
              <div className="text-sm font-bold text-emerald-900">
                📚 Cụm từ hay nên lưu vào SRS:
              </div>
              {summary.usefulPhrases.map((p) => (
                <div
                  key={p.phrase}
                  className="flex items-center justify-between gap-2 rounded-lg bg-white p-2.5 text-xs border border-emerald-100"
                >
                  <div>
                    <div className="font-bold text-slate-900">
                      {p.phrase}{" "}
                      <span className="font-mono font-normal text-slate-500">
                        {p.phonetic}
                      </span>
                    </div>
                    <div className="text-emerald-800">{p.meaningVi}</div>
                  </div>
                  <button
                    disabled={savedPhraseMap[p.phrase]}
                    onClick={() => void handleSavePhraseToSrs(p)}
                    className="shrink-0 rounded-lg bg-sky-600 px-2.5 py-1.5 font-bold text-white hover:bg-sky-700 disabled:bg-emerald-600 cursor-pointer"
                  >
                    {savedPhraseMap[p.phrase] ? "Đã lưu ✓" : "+ Lưu SRS"}
                  </button>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* Custom Scenario Modal */}
      {customOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/50 p-4 backdrop-blur-xs">
          <div className="w-full max-w-md rounded-2xl bg-white p-6 shadow-xl">
            <div className="flex items-center justify-between">
              <h3 className="text-lg font-bold text-slate-900">
                Tạo tình huống giao tiếp mới
              </h3>
              <button
                onClick={() => setCustomOpen(false)}
                className="rounded-lg p-1 text-slate-400 hover:bg-slate-100 cursor-pointer"
              >
                <X className="h-5 w-5" />
              </button>
            </div>

            <form onSubmit={handleCreateCustomScenario} className="mt-4 space-y-3.5">
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Tên tình huống (Tiếng Việt)
                </label>
                <input
                  required
                  value={customTitle}
                  onChange={(e) => setCustomTitle(e.target.value)}
                  placeholder="VD: Mua sách ở hiệu sách ngoại văn"
                  className="mt-1 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm"
                />
              </div>
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Vai diễn của AI (Persona)
                </label>
                <input
                  required
                  value={customPersona}
                  onChange={(e) => setCustomPersona(e.target.value)}
                  placeholder="VD: Friendly Bookstore Clerk"
                  className="mt-1 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm"
                />
              </div>
              <div>
                <label className="text-xs font-bold text-slate-700">
                  Mô tả bối cảnh ngắn gọn
                </label>
                <textarea
                  required
                  rows={3}
                  value={customDesc}
                  onChange={(e) => setCustomDesc(e.target.value)}
                  placeholder="VD: Học sinh muốn tìm một cuốn truyện phiêu lưu tiếng Anh và hỏi giá."
                  className="mt-1 w-full rounded-xl border border-slate-300 px-3.5 py-2 text-sm"
                />
              </div>

              {customErr && (
                <p className="rounded-xl bg-rose-50 p-2.5 text-xs font-semibold text-rose-700">
                  {customErr}
                </p>
              )}

              <div className="flex justify-end gap-2 pt-2">
                <button
                  type="button"
                  onClick={() => setCustomOpen(false)}
                  className="rounded-xl border border-slate-300 px-4 py-2 text-sm font-semibold text-slate-600 cursor-pointer"
                >
                  Huỷ
                </button>
                <button
                  type="submit"
                  disabled={creatingCustom}
                  className="rounded-xl bg-violet-600 px-5 py-2 text-sm font-bold text-white hover:bg-violet-700 disabled:opacity-50 cursor-pointer"
                >
                  {creatingCustom ? "Đang tạo..." : "Tạo tình huống"}
                </button>
              </div>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}

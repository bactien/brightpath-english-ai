import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowRight,
  Award,
  BookmarkPlus,
  CheckCircle2,
  GraduationCap,
  Headphones,
  Languages,
  Loader2,
  Mic,
  MicOff,
  Play,
  Radio,
  RotateCcw,
  Send,
  Sparkles,
  Square,
  Volume2,
  Wand2,
} from "lucide-react";
import { api } from "../services/api";
import {
  ParallelSpeechTranscriber,
  WavMicRecorder,
  prefetchTtsBatch,
  speakBilingualSequence,
  speakText,
  stopSpeaking,
  subscribeSpeakingState,
  type VoiceInstructionMode,
} from "../services/audio";
import {
  buildRespeakPrompt,
  buildTutorGuidanceSegments,
  computeRoadmapProgress,
  getDefaultVoiceInstructionMode,
  getWordStatusClasses,
} from "../services/guidedTutor";
import {
  playCelebrationChime,
  playClickPop,
  playCorrectChime,
  playTryAgainTone,
} from "../services/sfx";
import { LEVEL_THEMES } from "../theme";
import type {
  CompetencyReport,
  GuidedTutorSessionRecord,
  GuidedTutorSessionStartResponse,
  GuidedTutorSummary,
  GuidedTutorTrack,
  GuidedTutorTurnResponse,
  StudentProfile,
  VoiceRole,
} from "../types";

interface GuidedTutorViewProps {
  profile: StudentProfile;
  competency: CompetencyReport | null;
  defaultAccent: "en-US" | "en-GB";
  onProfileUpdated: (p: StudentProfile) => void;
}

function getVoiceRole(level: StudentProfile["schoolLevel"]): VoiceRole {
  if (level === "cap1") return "kid_friendly";
  if (level === "cap3") return "academic";
  return "teacher";
}

function phaseLabel(phase: string): string {
  switch (phase) {
    case "warmup":
      return "Chặng 1 • Khởi động";
    case "drill":
      return "Chặng 2 • Nói theo từng từ";
    case "dialogue":
      return "Chặng 3 • Hội thoại dẫn dắt";
    case "polish":
      return "Chặng 4 • Nâng cấp bản xứ";
    default:
      return "Lộ trình Gia sư";
  }
}

export function GuidedTutorView({
  profile,
  competency,
  defaultAccent,
  onProfileUpdated,
}: GuidedTutorViewProps) {
  const theme = LEVEL_THEMES[profile.schoolLevel] ?? LEVEL_THEMES.cap1;
  const voiceRole = getVoiceRole(profile.schoolLevel);

  const [tracks, setTracks] = useState<GuidedTutorTrack[]>([]);
  const [recentSessions, setRecentSessions] = useState<GuidedTutorSessionRecord[]>([]);
  const [customTopic, setCustomTopic] = useState("");
  const [loadingLobby, setLoadingLobby] = useState(true);
  const [starting, setStarting] = useState(false);
  const [lobbyError, setLobbyError] = useState<string | null>(null);

  // Active session state
  const [activeStart, setActiveStart] = useState<GuidedTutorSessionStartResponse | null>(null);
  const [currentStepIdx, setCurrentStepIdx] = useState(1);
  const [attemptInStep, setAttemptInStep] = useState(1);
  const [isRespeakMode, setIsRespeakMode] = useState(false);
  const [respeakTargetEn, setRespeakTargetEn] = useState<string | null>(null);
  const [showViSubtitles, setShowViSubtitles] = useState(profile.schoolLevel !== "cap3");
  const [voiceMode, setVoiceMode] = useState<VoiceInstructionMode>(() => {
    try {
      const saved = localStorage.getItem(`bp_tutor_voice_mode_v1_${profile.id}`);
      if (saved === "en_only" || saved === "bilingual") return saved;
    } catch {
      // ignore storage error
    }
    return getDefaultVoiceInstructionMode(profile.schoolLevel);
  });

  const handleChangeVoiceMode = (next: VoiceInstructionMode) => {
    playClickPop();
    stopSpeaking();
    setVoiceMode(next);
    try {
      localStorage.setItem(`bp_tutor_voice_mode_v1_${profile.id}`, next);
    } catch {
      // ignore storage error
    }
  };

  const [textInput, setTextInput] = useState("");
  const [sending, setSending] = useState(false);
  const [lastTurn, setLastTurn] = useState<GuidedTutorTurnResponse | null>(null);
  const [lastStudentAudioUrl, setLastStudentAudioUrl] = useState<string | null>(null);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);
  const [voiceNotice, setVoiceNotice] = useState<string | null>(null);

  const [accuracyHistory, setAccuracyHistory] = useState<number[]>([]);
  const [masteredPhrases, setMasteredPhrases] = useState<string[]>([]);
  const [summary, setSummary] = useState<GuidedTutorSummary | null>(null);
  const sessionStartedAtRef = useRef<number>(Date.now());

  // Audio / Mic / Hands-free state
  const [isAiSpeaking, setIsAiSpeaking] = useState(false);
  const [isRecording, setIsRecording] = useState(false);
  const [handsFree, setHandsFree] = useState(false);
  const [waveBars, setWaveBars] = useState<number[]>(() => Array(20).fill(10));

  const recorderRef = useRef<WavMicRecorder | null>(null);
  const speechRecRef = useRef<ParallelSpeechTranscriber | null>(null);
  const isRecordingRef = useRef(false);
  const sendingRef = useRef(false);
  const handsFreeRef = useRef(false);

  useEffect(() => {
    handsFreeRef.current = handsFree;
  }, [handsFree]);

  useEffect(() => {
    const unsub = subscribeSpeakingState(setIsAiSpeaking);
    return () => {
      unsub();
      stopSpeaking();
    };
  }, []);

  const loadLobby = useCallback(async () => {
    setLoadingLobby(true);
    try {
      const [tr, sess] = await Promise.all([
        api.listGuidedTutorTracks(profile.schoolLevel),
        api.listGuidedTutorSessions(profile.id),
      ]);
      setTracks(tr);
      setRecentSessions(sess);
    } catch (err) {
      setLobbyError(String(err));
    } finally {
      setLoadingLobby(false);
    }
  }, [profile.id, profile.schoolLevel]);

  useEffect(() => {
    setActiveStart(null);
    setSummary(null);
    setLastTurn(null);
    setShowViSubtitles(profile.schoolLevel !== "cap3");
    try {
      const saved = localStorage.getItem(`bp_tutor_voice_mode_v1_${profile.id}`);
      if (saved === "en_only" || saved === "bilingual") {
        setVoiceMode(saved);
      } else {
        setVoiceMode(getDefaultVoiceInstructionMode(profile.schoolLevel));
      }
    } catch {
      setVoiceMode(getDefaultVoiceInstructionMode(profile.schoolLevel));
    }
    loadLobby();
  }, [profile.id, profile.schoolLevel, loadLobby]);

  const currentStep = useMemo(() => {
    if (!activeStart) return null;
    return (
      activeStart.track.steps.find((s) => s.stepIndex === currentStepIdx) ??
      activeStart.track.steps[0] ??
      null
    );
  }, [activeStart, currentStepIdx]);

  const activeExpectedPhrase = useMemo(() => {
    if (isRespeakMode && respeakTargetEn) return respeakTargetEn;
    return currentStep?.targetPhraseEn ?? "";
  }, [isRespeakMode, respeakTargetEn, currentStep]);

  // Background TTS prefetch for current step phrases so 0.75x / 1.0x listen buttons play instantaneously
  useEffect(() => {
    if (!currentStep) return;
    void prefetchTtsBatch([
      { text: currentStep.targetPhraseEn, lang: "en", accent: defaultAccent, voiceRole },
      { text: currentStep.nativeUpgradeEn, lang: "en", accent: defaultAccent, voiceRole },
      {
        text: currentStep.teacherPromptVi,
        lang: "vi",
        voiceRole,
        kidEmotionCue: profile.schoolLevel === "cap1",
      },
    ]);
  }, [currentStep, defaultAccent, profile.schoolLevel, voiceRole]);

  const speakTeacherLine = useCallback(
    async (textEn: string, slow = false) => {
      if (!textEn.trim()) return;
      const baseRate = activeStart?.recommendedSpeed ?? 0.95;
      const rate = slow ? Math.max(0.7, Number((baseRate * 0.78).toFixed(2))) : baseRate;
      await speakText(textEn, {
        lang: "en",
        accent: defaultAccent,
        rate,
        voiceRole,
      });
    },
    [activeStart?.recommendedSpeed, defaultAccent, voiceRole]
  );

  const speakTeacherGuidance = useCallback(
    async (params: {
      promptEn: string;
      promptVi: string;
      targetPhraseEn?: string | null;
      slow?: boolean;
      recommendedSpeed?: number;
      modeOverride?: VoiceInstructionMode;
    }) => {
      const mode = params.modeOverride ?? voiceMode;
      const baseRate = params.recommendedSpeed ?? activeStart?.recommendedSpeed ?? 0.95;
      const enRate = params.slow
        ? Math.max(0.7, Number((baseRate * 0.78).toFixed(2)))
        : baseRate;
      const segments = buildTutorGuidanceSegments({
        voiceMode: mode,
        promptEn: params.promptEn,
        promptVi: params.promptVi,
        targetPhraseEn: params.targetPhraseEn,
      });
      await speakBilingualSequence(segments, {
        accent: defaultAccent,
        rate: enRate,
        viRate: profile.schoolLevel === "cap1" ? 0.95 : 1.0,
        voiceRole,
        kidEmotionCue: profile.schoolLevel === "cap1",
      });
    },
    [activeStart?.recommendedSpeed, defaultAccent, profile.schoolLevel, voiceMode, voiceRole]
  );

  const handleStartSession = async (opts: {
    trackId?: string;
    custom?: string;
    autoPick?: boolean;
  }) => {
    playClickPop();
    setStarting(true);
    setLobbyError(null);
    try {
      const started = await api.startGuidedTutorSession({
        profileId: profile.id,
        schoolLevel: profile.schoolLevel,
        trackId: opts.trackId,
        customTopic: opts.custom,
        autoPickWeakness: opts.autoPick,
      });
      setActiveStart(started);
      setCurrentStepIdx(1);
      setAttemptInStep(1);
      setIsRespeakMode(false);
      setRespeakTargetEn(null);
      setLastTurn(null);
      setSummary(null);
      setSavedNotice(null);
      setVoiceNotice(null);
      setAccuracyHistory([]);
      setMasteredPhrases([]);
      sessionStartedAtRef.current = Date.now();

      const firstStep = started.track.steps[0];
      if (firstStep) {
        void speakTeacherGuidance({
          promptEn: firstStep.teacherPromptEn,
          promptVi: firstStep.teacherPromptVi,
          targetPhraseEn: firstStep.targetPhraseEn,
          recommendedSpeed: started.recommendedSpeed,
        });
      }
    } catch (err) {
      setLobbyError(err instanceof Error ? err.message : String(err));
    } finally {
      setStarting(false);
    }
  };

  const handleFinishSession = async () => {
    if (!activeStart) return;
    stopSpeaking();
    const avg =
      accuracyHistory.length > 0
        ? Math.round(accuracyHistory.reduce((a, b) => a + b, 0) / accuracyHistory.length)
        : 80;
    const durationSeconds = Math.max(
      60,
      Math.round((Date.now() - sessionStartedAtRef.current) / 1000)
    );
    const res = await api.completeGuidedTutorSession({
      sessionId: activeStart.session.id,
      profileId: profile.id,
      avgAccuracy: avg,
      phrasesMastered: masteredPhrases,
      durationSeconds,
    });
    playCelebrationChime();
    setSummary(res);
    onProfileUpdated(res.profile);
    void loadLobby();
  };

  const submitStudentTurn = useCallback(
    async (payload: { text: string; audioBase64?: string; localBlobUrl?: string }) => {
      if (!activeStart || !currentStep || sendingRef.current) return;
      if (!payload.text.trim() && !payload.audioBase64) return;

      setSending(true);
      sendingRef.current = true;
      setSavedNotice(null);
      setVoiceNotice(null);
      if (payload.localBlobUrl) {
        setLastStudentAudioUrl(payload.localBlobUrl);
      }

      try {
        const res = await api.submitGuidedTutorTurn({
          sessionId: activeStart.session.id,
          profileId: profile.id,
          schoolLevel: profile.schoolLevel,
          trackId: activeStart.track.id,
          stepIndex: currentStep.stepIndex,
          attemptInStep,
          isRespeakMode,
          expectedPhraseEn: activeExpectedPhrase,
          userMessage: payload.text,
          audioBase64: payload.audioBase64,
          audioMimeType: payload.audioBase64 ? "audio/wav" : undefined,
        });

        setLastTurn(res);
        setTextInput("");
        setAccuracyHistory((prev) => [...prev, res.accuracyScore]);

        if (!res.shouldRetry && res.nativeUpgradeEn) {
          setMasteredPhrases((prev) =>
            prev.includes(res.nativeUpgradeEn) ? prev : [...prev, res.nativeUpgradeEn]
          );
          playCorrectChime();
        } else if (res.shouldRetry) {
          playTryAgainTone();
          setAttemptInStep((n) => n + 1);
        }

        await speakTeacherGuidance({
          promptEn: res.teacherReplyEn,
          promptVi: res.teacherReplyVi,
          targetPhraseEn: res.shouldRetry ? activeExpectedPhrase : res.nativeUpgradeEn,
        });

        if (isRespeakMode && !res.shouldRetry) {
          setIsRespeakMode(false);
          setRespeakTargetEn(null);
          if (res.nextStepIndex > currentStep.stepIndex) {
            setCurrentStepIdx(res.nextStepIndex);
            setAttemptInStep(1);
          }
        }
      } catch (err) {
        setVoiceNotice(`Không gửi được lượt nói: ${String(err)}`);
      } finally {
        setSending(false);
        sendingRef.current = false;
      }
    },
    [
      activeExpectedPhrase,
      activeStart,
      attemptInStep,
      currentStep,
      isRespeakMode,
      profile.id,
      profile.schoolLevel,
      speakTeacherGuidance,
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
      const recRes = await rec.stop();
      recorderRef.current = null;

      if (fromVad && !recRes.heardSpeech && !sttText.trim()) {
        setVoiceNotice("Chế độ Rảnh tay tạm dừng vì chưa nghe thấy giọng nói. Bấm Mic để nói tiếp!");
        setHandsFree(false);
        return;
      }

      await submitStudentTurn({
        text: sttText,
        audioBase64: recRes.wavBase64,
        localBlobUrl: recRes.blobUrl,
      });
    },
    [submitStudentTurn]
  );

  const startRecording = useCallback(
    async (withVad: boolean) => {
      if (isRecordingRef.current || sendingRef.current) return;
      setVoiceNotice(null);
      // Barge-in: immediately stop teacher audio when learner speaks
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
      } catch (err) {
        recorderRef.current = null;
        setHandsFree(false);
        setVoiceNotice(
          `Không mở được micro (${err instanceof Error ? err.message : String(err)
          }). Em vẫn có thể gõ câu tiếng Anh bên dưới để Gia sư chấm từng chữ!`
        );
      }
    },
    [defaultAccent, stopRecordingAndSend]
  );

  // Spacebar Push-to-Talk while session is active
  useEffect(() => {
    if (!activeStart || summary) return;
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
  }, [activeStart, summary, startRecording, stopRecordingAndSend]);

  const handleAdvanceStep = () => {
    if (!activeStart || !currentStep) return;
    playClickPop();
    stopSpeaking();
    setIsRespeakMode(false);
    setRespeakTargetEn(null);
    setAttemptInStep(1);
    setLastTurn(null);

    if (currentStep.stepIndex < activeStart.track.steps.length) {
      const nxt = activeStart.track.steps[currentStep.stepIndex];
      setCurrentStepIdx(nxt.stepIndex);
      void speakTeacherGuidance({
        promptEn: nxt.teacherPromptEn,
        promptVi: nxt.teacherPromptVi,
        targetPhraseEn: nxt.targetPhraseEn,
      });
    } else {
      void handleFinishSession();
    }
  };

  const handleEnterRespeak = () => {
    if (!lastTurn?.nativeUpgradeEn) return;
    playClickPop();
    const target = lastTurn.nativeUpgradeEn;
    setIsRespeakMode(true);
    setRespeakTargetEn(target);
    const prompt = buildRespeakPrompt(target, profile.schoolLevel);
    void speakTeacherGuidance({
      promptEn: prompt.promptEn,
      promptVi: prompt.promptVi,
      targetPhraseEn: target,
    });
  };

  const handleSaveToSrsAndMistakes = async (phrase: string, tipVi: string) => {
    try {
      await Promise.all([
        api.addMistakeNote({
          profileId: profile.id,
          sourceSkill: "speaking",
          itemText: phrase,
          correctionText: lastTurn?.nativeUpgradeEn ?? phrase,
          noteVi: tipVi,
        }),
        api.addVocabCard({
          profileId: profile.id,
          word: phrase,
          phonetic: currentStep?.targetIpa ?? "",
          meaningVi: lastTurn?.nativeWhyVi ?? tipVi,
          partOfSpeech: "phrase",
          exampleEn: lastTurn?.nativeUpgradeEn ?? phrase,
          exampleVi: lastTurn?.teacherReplyVi ?? tipVi,
          schoolLevel: profile.schoolLevel,
        }),
      ]);
      playCorrectChime();
      setSavedNotice("Đã lưu câu bản xứ vào Sổ tay Lỗi & Thẻ từ vựng SRS!");
    } catch (err) {
      setSavedNotice(`Không lưu được: ${String(err)}`);
    }
  };

  // ================= SUMMARY VIEW =================
  if (summary && activeStart) {
    return (
      <div className="space-y-6">
        <div className="rounded-3xl border border-emerald-200 bg-white p-6 shadow-sm space-y-5">
          <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <div className="flex items-center gap-3">
              <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-emerald-100 text-emerald-700">
                <Award className="h-8 w-8" />
              </div>
              <div>
                <h2 className="text-xl font-extrabold text-slate-900">
                  Hoàn thành Buổi học Gia sư 1-kèm-1!
                </h2>
                <p className="text-sm text-slate-600">{activeStart.track.title}</p>
              </div>
            </div>
            <div className="flex items-center gap-3">
              <div className="rounded-2xl bg-amber-50 px-4 py-2 text-center border border-amber-200">
                <div className="text-xs font-bold text-amber-700">Độ chuẩn</div>
                <div className="text-lg font-extrabold text-amber-900">{summary.avgAccuracy}%</div>
              </div>
              <div className="rounded-2xl bg-emerald-50 px-4 py-2 text-center border border-emerald-200">
                <div className="text-xs font-bold text-emerald-700">Thưởng XP</div>
                <div className="text-lg font-extrabold text-emerald-900">+{summary.xpEarned} XP</div>
              </div>
            </div>
          </div>

          <div className="rounded-2xl bg-slate-50 p-4 text-sm text-slate-700">
            <span className="font-bold text-slate-900">Nhận xét từ Gia sư: </span>
            {summary.coachSummaryVi}
          </div>

          {summary.phrasesMastered.length > 0 && (
            <div className="space-y-2">
              <div className="text-xs font-bold uppercase tracking-wider text-slate-500">
                Các câu chuẩn bản xứ đã chinh phục
              </div>
              <div className="grid gap-2 sm:grid-cols-2">
                {summary.phrasesMastered.map((phrase) => (
                  <div
                    key={phrase}
                    className="flex items-center justify-between gap-2 rounded-xl border border-emerald-200 bg-emerald-50/60 px-3.5 py-2.5"
                  >
                    <span className="text-sm font-semibold text-emerald-950">{phrase}</span>
                    <button
                      type="button"
                      onClick={() => void speakTeacherLine(phrase, false)}
                      className="rounded-lg bg-white p-2 text-emerald-700 shadow-sm hover:bg-emerald-100 cursor-pointer"
                      title="Nghe lại"
                    >
                      <Volume2 className="h-4 w-4" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="flex flex-wrap gap-3 pt-2">
            <button
              type="button"
              onClick={() => void handleStartSession({ trackId: activeStart.track.id })}
              className={`inline-flex min-h-[44px] items-center gap-2 rounded-xl px-5 py-2.5 text-sm font-bold text-white cursor-pointer ${theme.accentBg}`}
            >
              <RotateCcw className="h-4 w-4" />
              Luyện lại chủ đề này
            </button>
            <button
              type="button"
              onClick={() => {
                setActiveStart(null);
                setSummary(null);
              }}
              className="inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-slate-300 bg-white px-5 py-2.5 text-sm font-bold text-slate-700 hover:bg-slate-50 cursor-pointer"
            >
              Chọn lộ trình khác
            </button>
          </div>
        </div>
      </div>
    );
  }

  // ================= LOBBY VIEW =================
  if (!activeStart || !currentStep) {
    const weakestAxis = competency?.radarAxes
      ? [...competency.radarAxes].sort((a, b) => a.score - b.score)[0]
      : null;

    return (
      <div className="space-y-6">
        <div
          className={`bg-gradient-to-r ${theme.heroGradient} ${theme.cardRadius} p-6 text-white shadow-md`}
        >
          <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
            <div className="space-y-2 max-w-2xl">
              <div className="inline-flex items-center gap-2 rounded-full bg-white/20 px-3 py-1 text-xs font-bold">
                <GraduationCap className="h-4 w-4" />
                <span>Gia sư Tiếng Anh Giọng nói 1-kèm-1</span>
              </div>
              <h1 className="text-2xl font-extrabold">
                Học Nói & Phát Âm Chuẩn Bản Xứ Từng Câu Từng Chữ
              </h1>
              <p className="text-sm text-white/90">
                Giáo viên AI tự chia lộ trình 4 chặng nhỏ, đọc mẫu để bạn nói theo, nghe kiểm tra
                từng âm tiết và nâng cấp câu nói chuyên nghiệp như người bản xứ.
              </p>
            </div>
            <button
              type="button"
              disabled={starting}
              onClick={() => void handleStartSession({ autoPick: true })}
              className="inline-flex min-h-[48px] shrink-0 items-center justify-center gap-2 rounded-2xl bg-white px-5 py-3 text-sm font-extrabold text-slate-900 shadow-sm hover:bg-slate-100 disabled:opacity-60 cursor-pointer"
            >
              {starting ? <Loader2 className="h-4 w-4 animate-spin" /> : <Wand2 className="h-4 w-4 text-indigo-600" />}
              <span>
                {weakestAxis
                  ? `Tự chọn bài bù '${weakestAxis.labelVi}'`
                  : "Để Gia sư chọn lộ trình ngay"}
              </span>
            </button>
          </div>
        </div>

        {lobbyError && (
          <div className="rounded-2xl border border-rose-200 bg-rose-50 px-4 py-3 text-sm font-semibold text-rose-700">
            {lobbyError}
          </div>
        )}

        {/* Custom topic builder */}
        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm space-y-3">
          <div className="flex items-center gap-2 text-sm font-extrabold text-slate-900">
            <Sparkles className="h-4 w-4 text-indigo-600" />
            <span>Hoặc nhập bất kỳ chủ đề nào em muốn Gia sư dạy hôm nay</span>
          </div>
          <div className="flex flex-col gap-2.5 sm:flex-row">
            <input
              type="text"
              value={customTopic}
              onChange={(e) => setCustomTopic(e.target.value)}
              placeholder="VD: Giới thiệu món Phở, Phỏng vấn CLB Khoa học, Hỏi đường đi xe buýt..."
              className="flex-1 rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm focus:border-indigo-500 focus:outline-none"
            />
            <button
              type="button"
              disabled={starting || !customTopic.trim()}
              onClick={() => void handleStartSession({ custom: customTopic })}
              className={`inline-flex min-h-[44px] items-center justify-center gap-2 rounded-xl px-5 py-2.5 text-sm font-bold text-white disabled:opacity-50 cursor-pointer ${theme.accentBg}`}
            >
              <Play className="h-4 w-4" />
              Chia lộ trình & Bắt đầu
            </button>
          </div>
        </div>

        {/* Built-in guided tracks */}
        <div className="space-y-3">
          <h2 className="text-base font-extrabold text-slate-900">
            5 Lộ trình Gia sư Cấp {profile.schoolLevel.toUpperCase()} (4 chặng/buổi)
          </h2>
          {loadingLobby ? (
            <div className="rounded-2xl border border-slate-200 bg-white p-6 text-sm text-slate-500">
              Đang tải lộ trình Gia sư...
            </div>
          ) : (
            <div className="grid gap-4 md:grid-cols-2">
              {tracks.map((tr) => (
                <div
                  key={tr.id}
                  className="flex flex-col justify-between rounded-2xl border border-slate-200 bg-white p-5 shadow-sm transition hover:border-indigo-300"
                >
                  <div className="space-y-2">
                    <div className="flex items-center justify-between gap-2">
                      <span className={`rounded-lg border px-2.5 py-0.5 text-xs font-bold ${theme.badgeColor}`}>
                        {tr.cefr} • ~{tr.estimatedMinutes} phút
                      </span>
                      <span className="text-xs font-semibold text-slate-500">4 chặng dẫn dắt</span>
                    </div>
                    <h3 className="text-base font-extrabold text-slate-900">{tr.title}</h3>
                    <p className="text-sm font-semibold text-indigo-700">{tr.topicVi}</p>
                    <p className="text-xs text-slate-600">Trọng tâm: {tr.focusSkillVi}</p>
                  </div>
                  <button
                    type="button"
                    disabled={starting}
                    onClick={() => void handleStartSession({ trackId: tr.id })}
                    className={`mt-4 inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-sm font-bold text-white cursor-pointer ${theme.accentBg}`}
                  >
                    <Mic className="h-4 w-4" />
                    Vào học 1-kèm-1 ngay
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        {recentSessions.length > 0 && (
          <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm space-y-3">
            <h3 className="text-sm font-extrabold text-slate-900">Lịch sử buổi học Gia sư gần đây</h3>
            <div className="space-y-2">
              {recentSessions.slice(0, 5).map((s) => (
                <div
                  key={s.id}
                  className="flex items-center justify-between rounded-xl border border-slate-100 bg-slate-50 px-3.5 py-2.5 text-xs"
                >
                  <div>
                    <div className="font-bold text-slate-800">{s.topicTitle}</div>
                    <div className="text-slate-500">
                      Chặng {s.currentStep}/4 • {s.phrasesMastered.length} câu bản xứ
                    </div>
                  </div>
                  <span
                    className={`rounded-full px-2.5 py-1 font-bold ${s.status === "completed"
                        ? "bg-emerald-100 text-emerald-800"
                        : "bg-amber-100 text-amber-800"
                      }`}
                  >
                    {s.status === "completed" ? `${s.avgAccuracy}% • Hoàn tất` : "Đang học"}
                  </span>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    );
  }

  // ================= LIVE 1-ON-1 SESSION VIEW =================
  const roadmapPct = computeRoadmapProgress(
    currentStep.stepIndex,
    activeStart.track.steps.length,
    Boolean(lastTurn?.sessionCompleted)
  );

  return (
    <div className="space-y-4">
      {/* Top 4-Step Micro-Roadmap Bar */}
      <div className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <div className="text-xs font-bold text-indigo-600">{activeStart.teacherPersonaName}</div>
            <h2 className="text-base font-extrabold text-slate-900">{activeStart.track.title}</h2>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {/* 2-Mode Voice Instruction Selector */}
            <div
              className="inline-flex items-center rounded-xl border border-indigo-200 bg-indigo-50/70 p-0.5 text-xs font-bold"
              role="group"
              aria-label="Chế độ giọng đọc hướng dẫn"
            >
              <button
                type="button"
                onClick={() => handleChangeVoiceMode("en_only")}
                className={`inline-flex min-h-[32px] items-center gap-1 rounded-lg px-2.5 py-1 transition cursor-pointer ${voiceMode === "en_only"
                    ? "bg-indigo-600 text-white shadow-sm"
                    : "text-slate-600 hover:text-slate-900"
                  }`}
                title="Đọc toàn bộ lời giảng và câu mẫu bằng giọng Tiếng Anh"
              >
                <span>🇬🇧 100% Tiếng Anh</span>
              </button>
              <button
                type="button"
                onClick={() => handleChangeVoiceMode("bilingual")}
                className={`inline-flex min-h-[32px] items-center gap-1 rounded-lg px-2.5 py-1 transition cursor-pointer ${voiceMode === "bilingual"
                    ? "bg-emerald-600 text-white shadow-sm"
                    : "text-slate-600 hover:text-slate-900"
                  }`}
                title="Chỗ tiếng Việt đọc giọng Việt, chỗ tiếng Anh tự chuyển sang giọng Anh"
              >
                <Languages className="h-3.5 w-3.5" />
                <span>Song ngữ Anh–Việt</span>
              </button>
            </div>
            <button
              type="button"
              onClick={() => setShowViSubtitles((v) => !v)}
              className="rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-bold text-slate-600 hover:bg-slate-50 cursor-pointer"
            >
              {showViSubtitles ? "Ẩn dịch VI" : "Hiện dịch VI"}
            </button>
            <button
              type="button"
              onClick={() => {
                stopSpeaking();
                setActiveStart(null);
              }}
              className="rounded-lg border border-slate-200 px-2.5 py-1.5 text-xs font-bold text-slate-600 hover:bg-slate-50 cursor-pointer"
            >
              Đổi chủ đề
            </button>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
          {activeStart.track.steps.map((st) => {
            const done = st.stepIndex < currentStep.stepIndex || Boolean(lastTurn?.sessionCompleted && st.stepIndex === 4);
            const active = st.stepIndex === currentStep.stepIndex && !done;
            return (
              <div
                key={st.stepIndex}
                className={`rounded-xl border px-3 py-2 text-xs transition ${active
                    ? "border-indigo-400 bg-indigo-50 text-indigo-900 font-bold"
                    : done
                      ? "border-emerald-300 bg-emerald-50 text-emerald-800 font-semibold"
                      : "border-slate-200 bg-slate-50 text-slate-500"
                  }`}
              >
                <div className="flex items-center justify-between">
                  <span>Bước {st.stepIndex}</span>
                  {done && <CheckCircle2 className="h-3.5 w-3.5 text-emerald-600" />}
                </div>
                <div className="truncate">{st.titleVi}</div>
              </div>
            );
          })}
        </div>
        <div className="h-1.5 w-full overflow-hidden rounded-full bg-slate-100">
          <div
            className="h-full rounded-full bg-indigo-600 transition-all duration-300"
            style={{ width: `${Math.max(12, roadmapPct)}%` }}
          />
        </div>
      </div>

      {/* Teacher Stage Card */}
      <div className="rounded-2xl border border-indigo-200 bg-white p-5 shadow-sm space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2.5">
            <div
              className={`flex h-10 w-10 items-center justify-center rounded-full ${isAiSpeaking ? "bg-indigo-600 text-white animate-pulse" : "bg-indigo-100 text-indigo-700"
                }`}
            >
              <GraduationCap className="h-5 w-5" />
            </div>
            <div>
              <div className="text-xs font-bold uppercase tracking-wide text-indigo-600">
                {phaseLabel(currentStep.phase)} {isRespeakMode ? "• Lặp lại câu bản xứ" : ""}
              </div>
              <div className="text-xs text-slate-500">
                {isAiSpeaking ? "Gia sư đang đọc mẫu..." : "Nghe giáo viên và nói theo từng câu"}
              </div>
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => {
                const respeakP = isRespeakMode
                  ? buildRespeakPrompt(activeExpectedPhrase, profile.schoolLevel)
                  : null;
                void speakTeacherGuidance({
                  promptEn: respeakP ? respeakP.promptEn : currentStep.teacherPromptEn,
                  promptVi: respeakP ? respeakP.promptVi : currentStep.teacherPromptVi,
                  targetPhraseEn: activeExpectedPhrase,
                });
              }}
              className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl border border-emerald-200 bg-emerald-50 px-3 py-1.5 text-xs font-bold text-emerald-800 hover:bg-emerald-100 cursor-pointer"
              title={
                voiceMode === "bilingual"
                  ? "Đọc lời hướng dẫn tiếng Việt bằng giọng Việt và câu mẫu bằng giọng Anh"
                  : "Đọc toàn bộ lời hướng dẫn bằng giọng Tiếng Anh"
              }
            >
              <Languages className="h-3.5 w-3.5" />
              {voiceMode === "bilingual" ? "Nghe hướng dẫn (Việt+Anh)" : "Nghe hướng dẫn (EN)"}
            </button>
            <button
              type="button"
              onClick={() => void speakTeacherLine(activeExpectedPhrase, true)}
              className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50 px-3 py-1.5 text-xs font-bold text-slate-700 hover:bg-slate-100 cursor-pointer"
            >
              <Headphones className="h-3.5 w-3.5" />
              Nghe chậm 0.75x
            </button>
            <button
              type="button"
              onClick={() => void speakTeacherLine(activeExpectedPhrase, false)}
              className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl bg-indigo-600 px-3 py-1.5 text-xs font-bold text-white hover:bg-indigo-700 cursor-pointer"
            >
              <Volume2 className="h-3.5 w-3.5" />
              Nghe mẫu
            </button>
          </div>
        </div>

        <div className="space-y-1.5">
          <p className="text-sm font-semibold text-slate-800">
            {isRespeakMode
              ? buildRespeakPrompt(activeExpectedPhrase, profile.schoolLevel).promptEn
              : currentStep.teacherPromptEn}
          </p>
          {showViSubtitles && (
            <p className="text-xs text-slate-600">
              {isRespeakMode
                ? buildRespeakPrompt(activeExpectedPhrase, profile.schoolLevel).promptVi
                : currentStep.teacherPromptVi}
            </p>
          )}
        </div>

        <div className="rounded-2xl border border-indigo-100 bg-indigo-50/70 p-4 space-y-1">
          <div className="text-[11px] font-bold uppercase tracking-wider text-indigo-600">
            {isRespeakMode
              ? "Câu chuẩn bản xứ cần lặp lại ngay:"
              : currentStep.phase === "dialogue"
                ? "Câu gợi ý mẫu (hoặc tự trả lời theo ý em):"
                : "Câu mục tiêu (Nói theo cô/thầy):"}
          </div>
          <div className="text-lg font-extrabold text-slate-900">“{activeExpectedPhrase}”</div>
          {!isRespeakMode && (
            <div className="text-xs font-mono text-indigo-700">{currentStep.targetIpa}</div>
          )}
        </div>
      </div>

      {/* 4-Layer Native Coaching Card */}
      {lastTurn && (
        <div className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 pb-3">
            <div>
              <div className="text-sm font-extrabold text-slate-900">
                Phân tích Từng chữ & Sửa chuẩn Bản xứ
              </div>
              <div className="text-xs text-slate-500">
                Động cơ: {lastTurn.providerUsed} • Độ chuẩn:{" "}
                <span className="font-bold text-indigo-700">{lastTurn.accuracyScore}%</span> • Trôi chảy:{" "}
                <span className="font-bold text-emerald-700">{lastTurn.fluencyScore}%</span>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() =>
                  void speakTeacherGuidance({
                    promptEn: lastTurn.teacherReplyEn,
                    promptVi: [
                      lastTurn.teacherReplyVi,
                      ...(lastTurn.pronunciationTipsVi.slice(0, 1)),
                      lastTurn.nativeWhyVi,
                    ]
                      .filter(Boolean)
                      .join(" "),
                    targetPhraseEn: lastTurn.nativeUpgradeEn,
                  })
                }
                className="inline-flex min-h-[34px] items-center gap-1.5 rounded-xl border border-indigo-200 bg-indigo-50 px-3 py-1 text-xs font-bold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
              >
                <Volume2 className="h-3.5 w-3.5" />
                Nghe nhận xét
              </button>
              {lastStudentAudioUrl && (
                <audio controls src={lastStudentAudioUrl} className="h-8 max-w-[220px]" />
              )}
            </div>
          </div>

          {/* Layer 1: Word-by-word */}
          <div className="space-y-2">
            <div className="text-xs font-bold text-slate-600">
              1. Nghe từng chữ ({lastTurn.transcript || "Chưa nhận được lời"}):
            </div>
            <div className="flex flex-wrap gap-2">
              {lastTurn.wordScores.map((ws, i) => (
                <div
                  key={`${ws.word}-${i}`}
                  title={ws.tipVi ?? undefined}
                  className={`rounded-xl border px-3 py-1.5 text-xs font-bold ${getWordStatusClasses(ws.status)}`}
                >
                  <span>{ws.word}</span>
                  {ws.ipa && <span className="ml-1.5 font-mono opacity-75">{ws.ipa}</span>}
                </div>
              ))}
            </div>
            {lastTurn.wordScores.some((w) => w.tipVi) && (
              <div className="text-xs text-amber-800 bg-amber-50/70 rounded-xl px-3 py-2 space-y-1">
                {lastTurn.wordScores
                  .filter((w) => w.tipVi)
                  .slice(0, 3)
                  .map((w, idx) => (
                    <div key={idx}>
                      • <b>{w.word}</b>: {w.tipVi}
                    </div>
                  ))}
              </div>
            )}
          </div>

          {/* Layer 2: Pronunciation tips */}
          {lastTurn.pronunciationTipsVi.length > 0 && (
            <div className="rounded-xl border border-sky-200 bg-sky-50 px-3.5 py-2.5 text-xs text-sky-900 space-y-1">
              <div className="font-extrabold">2. Mẹo chỉnh khẩu hình & âm cuối:</div>
              {lastTurn.pronunciationTipsVi.map((t, i) => (
                <div key={i}>• {t}</div>
              ))}
            </div>
          )}

          {/* Layer 3: Corrected grammar */}
          {lastTurn.correctedEn && (
            <div className="rounded-xl border border-amber-200 bg-amber-50 px-3.5 py-2.5 text-xs text-amber-950">
              <span className="font-extrabold">3. Sửa đúng ngữ pháp: </span>
              <span className="font-semibold">{lastTurn.correctedEn}</span>
            </div>
          )}

          {/* Layer 4: Native Professional Upgrade + Re-speak loop */}
          <div className="rounded-2xl border border-emerald-200 bg-emerald-50/80 p-4 space-y-2.5">
            <div className="text-xs font-extrabold uppercase tracking-wide text-emerald-800">
              4. Nâng cấp Chuyên nghiệp như Người Bản Xứ
            </div>
            <div className="text-base font-extrabold text-emerald-950">
              “{lastTurn.nativeUpgradeEn}”
            </div>
            <p className="text-xs text-emerald-900">{lastTurn.nativeWhyVi}</p>

            <div className="flex flex-wrap gap-2 pt-1">
              <button
                type="button"
                onClick={() => void speakTeacherLine(lastTurn.nativeUpgradeEn, true)}
                className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl border border-emerald-300 bg-white px-3 py-1.5 text-xs font-bold text-emerald-800 hover:bg-emerald-100 cursor-pointer"
              >
                <Volume2 className="h-3.5 w-3.5" />
                Nghe chậm 0.75x
              </button>
              <button
                type="button"
                onClick={() => void speakTeacherLine(lastTurn.nativeUpgradeEn, false)}
                className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl border border-emerald-300 bg-white px-3 py-1.5 text-xs font-bold text-emerald-800 hover:bg-emerald-100 cursor-pointer"
              >
                <Volume2 className="h-3.5 w-3.5" />
                Nghe chuẩn 1.0x
              </button>
              <button
                type="button"
                onClick={handleEnterRespeak}
                className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl bg-emerald-600 px-3.5 py-1.5 text-xs font-bold text-white hover:bg-emerald-700 cursor-pointer"
              >
                <Mic className="h-3.5 w-3.5" />
                Nói lại câu này ngay
              </button>
              <button
                type="button"
                onClick={() =>
                  void handleSaveToSrsAndMistakes(
                    lastTurn.nativeUpgradeEn,
                    lastTurn.nativeWhyVi
                  )
                }
                className="inline-flex min-h-[38px] items-center gap-1.5 rounded-xl border border-indigo-300 bg-indigo-50 px-3 py-1.5 text-xs font-bold text-indigo-800 hover:bg-indigo-100 cursor-pointer"
              >
                <BookmarkPlus className="h-3.5 w-3.5" />
                Lưu Sổ tay Lỗi & SRS
              </button>
            </div>
            {savedNotice && <div className="text-xs font-bold text-indigo-700">{savedNotice}</div>}
          </div>

          {/* Teacher reply + Step navigation */}
          <div className="flex flex-col gap-3 rounded-xl bg-slate-50 p-3.5 sm:flex-row sm:items-center sm:justify-between">
            <div className="space-y-0.5 text-xs">
              <div className="font-bold text-slate-900">{lastTurn.teacherReplyEn}</div>
              {showViSubtitles && <div className="text-slate-600">{lastTurn.teacherReplyVi}</div>}
            </div>
            <button
              type="button"
              onClick={handleAdvanceStep}
              className={`inline-flex min-h-[42px] shrink-0 items-center justify-center gap-1.5 rounded-xl px-4 py-2 text-xs font-extrabold text-white cursor-pointer ${theme.accentBg}`}
            >
              <span>
                {currentStep.stepIndex < activeStart.track.steps.length
                  ? "Qua bước tiếp theo"
                  : "Hoàn thành & Chấm điểm"}
              </span>
              <ArrowRight className="h-4 w-4" />
            </button>
          </div>
        </div>
      )}

      {/* Voice Input Bar */}
      <div className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm space-y-3">
        {voiceNotice && (
          <div className="rounded-xl bg-amber-50 px-3 py-2 text-xs font-semibold text-amber-800">
            {voiceNotice}
          </div>
        )}

        {/* Waveform */}
        {isRecording && (
          <div className="flex h-10 items-center justify-center gap-1 rounded-xl bg-rose-50 px-4">
            {waveBars.map((bar, idx) => (
              <div
                key={idx}
                className="w-1.5 rounded-full bg-rose-500 transition-all duration-75"
                style={{ height: `${Math.max(18, Math.min(100, bar))}%` }}
              />
            ))}
          </div>
        )}

        <div className="flex flex-wrap items-center gap-2.5">
          {!isRecording ? (
            <button
              type="button"
              disabled={sending}
              onClick={() => void startRecording(handsFree)}
              className="inline-flex min-h-[48px] flex-1 sm:flex-none items-center justify-center gap-2 rounded-2xl bg-rose-600 px-6 py-3 text-sm font-extrabold text-white shadow-sm hover:bg-rose-700 disabled:opacity-50 cursor-pointer"
            >
              {sending ? <Loader2 className="h-4 w-4 animate-spin" /> : <Mic className="h-5 w-5" />}
              <span>{sending ? "Gia sư đang nghe..." : "Bấm để Nói (hoặc giữ Space)"}</span>
            </button>
          ) : (
            <button
              type="button"
              onClick={() => void stopRecordingAndSend(false)}
              className="inline-flex min-h-[48px] flex-1 sm:flex-none items-center justify-center gap-2 rounded-2xl bg-slate-900 px-6 py-3 text-sm font-extrabold text-white shadow-sm hover:bg-slate-800 cursor-pointer"
            >
              <Square className="h-4 w-4 fill-current" />
              <span>Dừng & Gửi cho Gia sư</span>
            </button>
          )}

          <button
            type="button"
            onClick={() => setHandsFree((v) => !v)}
            className={`inline-flex min-h-[44px] items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-bold cursor-pointer ${handsFree
                ? "border-emerald-300 bg-emerald-50 text-emerald-800"
                : "border-slate-200 bg-slate-50 text-slate-600"
              }`}
          >
            {handsFree ? <Radio className="h-4 w-4 text-emerald-600" /> : <MicOff className="h-4 w-4" />}
            <span>Rảnh tay VAD: {handsFree ? "Bật" : "Tắt"}</span>
          </button>

          {!lastTurn && currentStep.stepIndex === activeStart.track.steps.length && (
            <button
              type="button"
              onClick={() => void handleFinishSession()}
              className="inline-flex min-h-[44px] items-center gap-1.5 rounded-xl border border-indigo-200 bg-indigo-50 px-3.5 py-2 text-xs font-bold text-indigo-700 cursor-pointer"
            >
              Hoàn tất sớm
            </button>
          )}
        </div>

        {/* Optional text fallback */}
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (!textInput.trim()) return;
            void submitStudentTurn({ text: textInput });
          }}
          className="flex gap-2"
        >
          <input
            type="text"
            value={textInput}
            onChange={(e) => setTextInput(e.target.value)}
            placeholder="Hoặc gõ câu tiếng Anh muốn nói để Gia sư sửa như người bản xứ..."
            className="flex-1 rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="submit"
            disabled={sending || !textInput.trim()}
            className={`inline-flex min-h-[44px] items-center justify-center gap-1.5 rounded-xl px-4 py-2 text-sm font-bold text-white disabled:opacity-50 cursor-pointer ${theme.accentBg}`}
          >
            <Send className="h-4 w-4" />
            <span className="hidden sm:inline">Gửi</span>
          </button>
        </form>
      </div>
    </div>
  );
}

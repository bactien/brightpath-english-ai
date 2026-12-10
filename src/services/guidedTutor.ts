import {
  splitBilingualSegments,
  type BilingualSegment,
  type VoiceInstructionMode,
} from "./audio";
import type {
  GuidedTutorStep,
  GuidedTutorTrack,
  GuidedTutorTurnInput,
  GuidedTutorTurnResponse,
  GuidedTutorWordScore,
  SchoolLevel,
} from "../types";

export function getDefaultVoiceInstructionMode(
  schoolLevel: SchoolLevel
): VoiceInstructionMode {
  return schoolLevel === "cap3" ? "en_only" : "bilingual";
}

function normalizeForContainment(s: string): string {
  return s
    .toLowerCase()
    .replace(/[^a-z0-9\s']/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

/**
 * Builds ordered language-tagged TTS segments for Guided Tutor instructions or turn feedback.
 * - "en_only": speaks everything in crisp English.
 * - "bilingual": speaks Vietnamese instructions with Vietnamese voice and automatically switches
 *   to English voice for embedded English phrases & the target phrase.
 */
export function buildTutorGuidanceSegments(params: {
  voiceMode: VoiceInstructionMode;
  promptEn: string;
  promptVi: string;
  targetPhraseEn?: string | null;
}): BilingualSegment[] {
  const { voiceMode, promptEn, promptVi, targetPhraseEn } = params;
  const cleanTarget = (targetPhraseEn ?? "").trim();

  if (voiceMode === "en_only") {
    const base = promptEn.trim();
    const out: BilingualSegment[] = [];
    if (base) out.push({ text: base, lang: "en" });
    if (
      cleanTarget &&
      !normalizeForContainment(base).includes(normalizeForContainment(cleanTarget))
    ) {
      out.push({ text: cleanTarget, lang: "en" });
    }
    return out;
  }

  const baseVi = promptVi.trim() || promptEn.trim();
  const segments = splitBilingualSegments(baseVi, "vi");

  if (
    cleanTarget &&
    !normalizeForContainment(baseVi).includes(normalizeForContainment(cleanTarget))
  ) {
    segments.push({ text: cleanTarget, lang: "en" });
  }
  return segments;
}

function tokenizeWords(input: string): string[] {
  return input
    .split(/[^a-zA-Z0-9']+/)
    .map((w) => w.replace(/^'+|'+$/g, "").toLowerCase())
    .filter(Boolean);
}

function levenshtein(a: string, b: string): number {
  const m = a.length;
  const n = b.length;
  const dp: number[][] = Array.from({ length: m + 1 }, (_, i) =>
    Array.from({ length: n + 1 }, (__, j) => (i === 0 ? j : j === 0 ? i : 0))
  );
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1;
      dp[i][j] = Math.min(dp[i - 1][j] + 1, dp[i][j - 1] + 1, dp[i - 1][j - 1] + cost);
    }
  }
  return dp[m][n];
}

export function getWordStatusClasses(status: string): string {
  switch (status) {
    case "exact":
      return "border-emerald-300 bg-emerald-50 text-emerald-800";
    case "stress_issue":
    case "close":
      return "border-amber-300 bg-amber-50 text-amber-800";
    default:
      return "border-rose-300 bg-rose-50 text-rose-800";
  }
}

export function computeRoadmapProgress(
  currentStep: number,
  totalSteps: number,
  completed: boolean
): number {
  const safeTotal = Math.max(1, totalSteps);
  if (completed) return 100;
  const clamped = Math.max(1, Math.min(safeTotal, currentStep));
  return Math.round(((clamped - 1) / safeTotal) * 100);
}

export function buildRespeakPrompt(nativeUpgradeEn: string, schoolLevel: SchoolLevel): {
  promptEn: string;
  promptVi: string;
} {
  if (schoolLevel === "cap1") {
    return {
      promptEn: `Now try saying this natural sentence like a native friend: "${nativeUpgradeEn}"`,
      promptVi: `Giờ con thử nói lại câu chuẩn bản xứ này nhé: "${nativeUpgradeEn}"`,
    };
  }
  return {
    promptEn: `Your turn! Repeat this native upgrade smoothly: "${nativeUpgradeEn}"`,
    promptVi: `Đến lượt bạn! Hãy nói lại câu đã nâng cấp chuẩn bản xứ dưới đây:`,
  };
}

export function buildCustomGuidedTrackWeb(
  schoolLevel: SchoolLevel,
  topic: string
): GuidedTutorTrack {
  const clean = topic.trim().slice(0, 64) || "Everyday Speaking";
  const p1 =
    schoolLevel === "cap1"
      ? `Today let's talk about ${clean}`
      : schoolLevel === "cap2"
        ? `I'd like to practice speaking about ${clean}`
        : `Let's examine ${clean} from a practical angle`;
  const p1Native =
    schoolLevel === "cap1"
      ? `Hi! I'm really excited to talk about ${clean}!`
      : schoolLevel === "cap2"
        ? `I'm really keen on exploring ${clean} today.`
        : `I'd like to unpack ${clean} from a practical standpoint.`;

  const steps: GuidedTutorStep[] = [
    {
      stepIndex: 1,
      phase: "warmup",
      titleVi: "Khởi động & Câu mẫu",
      teacherPromptEn: `Welcome! Let's practice "${clean}". Say this first: ${p1}`,
      teacherPromptVi: `Chào em! Chủ đề hôm nay là "${clean}". Nghe mẫu rồi nói theo nhé!`,
      targetPhraseEn: p1,
      targetIpa: "/ˈpræktɪs ˈklɪrli/",
      nativeUpgradeEn: p1Native,
      nativeWhyVi: "Mở đầu bằng cụm tự nhiên giúp câu nói có cảm xúc và mạch lạc ngay.",
      modelHintEn: p1,
    },
    {
      stepIndex: 2,
      phase: "drill",
      titleVi: "Nói theo từng câu",
      teacherPromptEn: "Focus on crisp ending consonants: It helps us communicate clearly every day.",
      teacherPromptVi: "Luyện bật rõ âm cuối từng từ trong câu sau:",
      targetPhraseEn: "It helps us communicate clearly every day",
      targetIpa: "/ɪt helps ʌs kəˈmjuːnɪkeɪt ˈklɪrli/",
      nativeUpgradeEn: "It really helps us get our point across naturally.",
      nativeWhyVi: "'get our point across' là cụm bản xứ rất tự nhiên.",
      modelHintEn: "It helps us communicate clearly every day.",
    },
    {
      stepIndex: 3,
      phase: "dialogue",
      titleVi: "Hội thoại dẫn dắt",
      teacherPromptEn: `What do you find most interesting about ${clean}?`,
      teacherPromptVi: `Em thấy điều gì thú vị hoặc hữu ích nhất về "${clean}"?`,
      targetPhraseEn: "I find it useful because we learn new ideas",
      targetIpa: "/aɪ faɪnd ɪt ˈjuːsfəl/",
      nativeUpgradeEn: "What stands out to me is how much we learn from it!",
      nativeWhyVi: "Mở câu bằng 'What stands out to me is...' giúp nhấn trọng tâm chuyên nghiệp.",
      modelHintEn: "I find it useful because I can practice with friends.",
    },
    {
      stepIndex: 4,
      phase: "polish",
      titleVi: "Nâng cấp Bản xứ & Tổng kết",
      teacherPromptEn: "Final native polish! Repeat: Consistent practice turns effort into confidence.",
      teacherPromptVi: "Bước cuối! Lặp lại câu chốt chuẩn bản xứ này nhé:",
      targetPhraseEn: "Consistent practice turns effort into confidence",
      targetIpa: "/kənˈsɪstənt ˈpræktɪs/",
      nativeUpgradeEn: "Daily consistency turns steady effort into real confidence!",
      nativeWhyVi: "Nhịp câu cân đối giúp kết bài ấn tượng.",
      modelHintEn: "Consistent practice turns effort into confidence.",
    },
  ];

  return {
    id: `custom-${Date.now()}`,
    schoolLevel,
    title: `Chủ đề tự chọn: ${clean}`,
    topicVi: clean,
    focusSkillVi: "Nói theo mẫu, chỉnh âm từng từ & nâng cấp bản xứ",
    cefr: schoolLevel === "cap1" ? "Pre-A1 – A1" : schoolLevel === "cap2" ? "A2 – B1" : "B1 – B2+",
    estimatedMinutes: 6,
    steps,
  };
}

export function evaluateGuidedTurnOfflineWeb(
  input: GuidedTutorTurnInput,
  track: GuidedTutorTrack,
  providerLabel = "mobile-offline"
): GuidedTutorTurnResponse {
  const idx = Math.max(1, Math.min(track.steps.length, input.stepIndex)) - 1;
  const stepDef = track.steps[idx];
  const nextStep = track.steps[idx + 1] ?? null;
  const expected = (input.expectedPhraseEn || stepDef.targetPhraseEn).trim();
  const spoken = input.userMessage.trim();

  if (!spoken) {
    return {
      transcript: "",
      accuracyScore: 0,
      fluencyScore: 0,
      wordScores: expected.split(/\s+/).map((w) => ({
        word: w,
        status: "missing",
        ipa: null,
        tipVi: "Thử nói to rõ hơn hoặc nhập câu vừa nói.",
      })),
      pronunciationTipsVi: [
        "Chưa nhận được lời nói rõ — bạn hãy giữ nút Mic, nói gần hơn hoặc gõ nhanh câu vừa đọc nhé.",
      ],
      correctedEn: expected,
      nativeUpgradeEn: stepDef.nativeUpgradeEn,
      nativeWhyVi: stepDef.nativeWhyVi,
      teacherReplyEn: "I didn't quite catch that—take a breath and try again!",
      teacherReplyVi: "Gia sư chưa nghe rõ câu vừa rồi — bạn thử nói lại chậm rãi nhé!",
      nextTargetPhraseEn: expected,
      nextTargetIpa: stepDef.targetIpa,
      shouldRetry: true,
      stepCompleted: false,
      nextStepIndex: stepDef.stepIndex,
      sessionCompleted: false,
      providerUsed: providerLabel,
    };
  }

  const expWords = tokenizeWords(expected);
  const spkWords = tokenizeWords(spoken);
  const isFreeDialogue = stepDef.phase === "dialogue" && !input.isRespeakMode;

  let wordScores: GuidedTutorWordScore[] = [];
  let sum = 0;

  if (isFreeDialogue && spkWords.length >= 3) {
    wordScores = spoken.split(/\s+/).map((w) => ({
      word: w,
      status: "exact",
      ipa: null,
      tipVi: w.endsWith("s") || w.endsWith("ed") ? "Chú ý bật nhẹ âm cuối." : null,
    }));
    sum = expWords.length;
  } else {
    let cursor = 0;
    for (const exp of expWords) {
      let bestDist = Infinity;
      let bestIdx = -1;
      for (let i = cursor; i < Math.min(spkWords.length, cursor + 4); i++) {
        const d = levenshtein(exp, spkWords[i]);
        if (d < bestDist) {
          bestDist = d;
          bestIdx = i;
        }
      }
      if (bestDist > 2) {
        for (let i = 0; i < spkWords.length; i++) {
          const d = levenshtein(exp, spkWords[i]);
          if (d < bestDist) {
            bestDist = d;
            bestIdx = i;
          }
        }
      }

      if (bestDist === 0) {
        sum += 1;
        if (bestIdx >= cursor) cursor = bestIdx + 1;
        wordScores.push({ word: exp, status: "exact", ipa: null, tipVi: null });
      } else if (bestDist <= Math.max(1, Math.floor(exp.length / 2))) {
        sum += 0.65;
        if (bestIdx >= cursor) cursor = bestIdx + 1;
        wordScores.push({
          word: exp,
          status: "close",
          ipa: null,
          tipVi: `Kiểm tra âm cuối / trọng âm của '${exp}'.`,
        });
      } else {
        wordScores.push({
          word: exp,
          status: "missing",
          ipa: null,
          tipVi: `Bật rõ từ '${exp}'.`,
        });
      }
    }
  }

  const accuracyScore = isFreeDialogue && spkWords.length >= 4
    ? Math.max(82, Math.round((sum / Math.max(1, expWords.length)) * 100))
    : Math.max(0, Math.min(100, Math.round((sum / Math.max(1, expWords.length)) * 100)));
  const fluencyScore = Math.max(
    0,
    Math.min(100, Math.round(accuracyScore * 0.78 + Math.min(1, spkWords.length / Math.max(1, expWords.length)) * 22))
  );

  const shouldRetry = !(accuracyScore >= 78 || input.attemptInStep >= 2 || input.isRespeakMode);
  const stepCompleted = !shouldRetry;
  const sessionCompleted = stepCompleted && !nextStep;
  const nextStepIndex = stepCompleted && nextStep ? nextStep.stepIndex : stepDef.stepIndex;

  return {
    transcript: spoken,
    accuracyScore,
    fluencyScore,
    wordScores,
    pronunciationTipsVi:
      accuracyScore >= 85
        ? ["Phát âm rõ ràng! Thử nói lại câu Nâng cấp Bản xứ để tăng độ tự nhiên."]
        : ["Chú ý bật âm cuối (/s/, /t/, /d/, -ed) và giữ nhịp đều từng cụm."],
    correctedEn: accuracyScore < 92 && !isFreeDialogue ? expected : null,
    nativeUpgradeEn: stepDef.nativeUpgradeEn,
    nativeWhyVi: stepDef.nativeWhyVi,
    teacherReplyEn: shouldRetry
      ? `Nice try! Check the highlighted words and repeat: "${expected}"`
      : input.isRespeakMode
        ? nextStep
          ? `Spot on! Let's move to Step ${nextStep.stepIndex}: ${nextStep.teacherPromptEn}`
          : "Bravo! You nailed the native version and completed all 4 steps!"
        : nextStep
          ? `Well done! Try the native upgrade below, or move to Step ${nextStep.stepIndex}.`
          : "Fantastic work! Repeat the native polish line or finish to claim your XP!",
    teacherReplyVi: shouldRetry
      ? `Khá tốt! Bạn xem các từ tô màu vàng/đỏ rồi đọc lại chậm rãi 1 lượt nữa nhé.`
      : input.isRespeakMode
        ? nextStep
          ? `Chuẩn bản xứ! Giờ mình sang Bước ${nextStep.stepIndex}: ${nextStep.teacherPromptVi}`
          : "Xuất sắc! Bạn đã nói chuẩn câu bản xứ và hoàn thành trọn vẹn lộ trình!"
        : nextStep
          ? `Làm tốt lắm! Bạn có thể bấm 'Nói lại câu bản xứ' hoặc sang Bước ${nextStep.stepIndex}: ${nextStep.titleVi}.`
          : "Tuyệt vời! Bạn đã hoàn thành 4 chặng — hãy nói lại câu bản xứ hoặc bấm Hoàn thành!",
    nextTargetPhraseEn: shouldRetry ? expected : nextStep?.targetPhraseEn ?? null,
    nextTargetIpa: shouldRetry ? stepDef.targetIpa : nextStep?.targetIpa ?? null,
    shouldRetry,
    stepCompleted,
    nextStepIndex,
    sessionCompleted,
    providerUsed: providerLabel,
  };
}


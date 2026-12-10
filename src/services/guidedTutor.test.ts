import { describe, expect, it } from "vitest";
import {
  buildCustomGuidedTrackWeb,
  buildRespeakPrompt,
  buildTutorGuidanceSegments,
  computeRoadmapProgress,
  evaluateGuidedTurnOfflineWeb,
  getDefaultVoiceInstructionMode,
  getWordStatusClasses,
} from "./guidedTutor";

describe("guidedTutor helpers", () => {
  it("maps word pronunciation statuses to expected badge styles", () => {
    expect(getWordStatusClasses("exact")).toContain("emerald");
    expect(getWordStatusClasses("stress_issue")).toContain("amber");
    expect(getWordStatusClasses("close")).toContain("amber");
    expect(getWordStatusClasses("missing")).toContain("rose");
  });

  it("computes micro-roadmap completion percentages", () => {
    expect(computeRoadmapProgress(1, 4, false)).toBe(0);
    expect(computeRoadmapProgress(3, 4, false)).toBe(50);
    expect(computeRoadmapProgress(4, 4, true)).toBe(100);
  });

  it("evaluates word-by-word turns, retry thresholds, and native respeak flow", () => {
    const track = buildCustomGuidedTrackWeb("cap1", "Favorite Pets");
    expect(track.steps).toHaveLength(4);

    const retryTurn = evaluateGuidedTurnOfflineWeb(
      {
        sessionId: "s1",
        profileId: "p1",
        schoolLevel: "cap1",
        trackId: track.id,
        stepIndex: 1,
        attemptInStep: 1,
        isRespeakMode: false,
        expectedPhraseEn: track.steps[0].targetPhraseEn,
        userMessage: "hello",
      },
      track
    );
    expect(retryTurn.shouldRetry).toBe(true);
    expect(retryTurn.stepCompleted).toBe(false);

    const passTurn = evaluateGuidedTurnOfflineWeb(
      {
        sessionId: "s1",
        profileId: "p1",
        schoolLevel: "cap1",
        trackId: track.id,
        stepIndex: 1,
        attemptInStep: 1,
        isRespeakMode: false,
        expectedPhraseEn: track.steps[0].targetPhraseEn,
        userMessage: track.steps[0].targetPhraseEn,
      },
      track
    );
    expect(passTurn.shouldRetry).toBe(false);
    expect(passTurn.stepCompleted).toBe(true);
    expect(passTurn.nextStepIndex).toBe(2);

    const respeak = buildRespeakPrompt(passTurn.nativeUpgradeEn, "cap1");
    expect(respeak.promptVi).toContain(passTurn.nativeUpgradeEn);
  });

  it("picks smart default voice instruction mode per school level and builds bilingual segments", () => {
    expect(getDefaultVoiceInstructionMode("cap1")).toBe("bilingual");
    expect(getDefaultVoiceInstructionMode("cap2")).toBe("bilingual");
    expect(getDefaultVoiceInstructionMode("cap3")).toBe("en_only");

    const enOnly = buildTutorGuidanceSegments({
      voiceMode: "en_only",
      promptEn: "Listen first: My name is Minh and I love drawing.",
      promptVi: "Con nghe cô đọc mẫu rồi nói theo: My name is Minh and I love drawing.",
      targetPhraseEn: "My name is Minh and I love drawing",
    });
    expect(enOnly).toEqual([
      { text: "Listen first: My name is Minh and I love drawing.", lang: "en" },
    ]);

    const bilingual = buildTutorGuidanceSegments({
      voiceMode: "bilingual",
      promptEn: "Listen first: My name is Minh and I love drawing.",
      promptVi: "Con nghe cô đọc mẫu rồi nói theo: My name is Minh and I love drawing.",
      targetPhraseEn: "My name is Minh and I love drawing",
    });
    expect(bilingual).toEqual([
      { text: "Con nghe cô đọc mẫu rồi nói theo:", lang: "vi" },
      { text: "My name is Minh and I love drawing.", lang: "en" },
    ]);

    const bilingualWithAppend = buildTutorGuidanceSegments({
      voiceMode: "bilingual",
      promptEn: "Repeat this politely.",
      promptVi: "Đọc rõ câu lịch sự sau nhé:",
      targetPhraseEn: "Could I have an orange juice please",
    });
    expect(bilingualWithAppend).toEqual([
      { text: "Đọc rõ câu lịch sự sau nhé:", lang: "vi" },
      { text: "Could I have an orange juice please", lang: "en" },
    ]);
  });
});


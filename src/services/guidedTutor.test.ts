import { describe, expect, it } from "vitest";
import {
  buildCustomGuidedTrackWeb,
  buildRespeakPrompt,
  computeRoadmapProgress,
  evaluateGuidedTurnOfflineWeb,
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
});


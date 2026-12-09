import { describe, expect, it } from "vitest";
import {
  computeRmsLevel,
  downsampleBuffer,
  encodeWav16kMono,
  mergeFloat32,
  prepareTtsText,
  stripEmotionTags,
  VadMonitor,
} from "./audio";

describe("WAV audio encoder", () => {
  it("merges chunks and encodes valid RIFF/WAVE header", () => {
    const a = new Float32Array([0, 0.5, -0.5]);
    const b = new Float32Array([0.25, -0.25]);
    const merged = mergeFloat32([a, b]);
    expect(merged.length).toBe(5);

    const wav = encodeWav16kMono(merged, 16000);
    const bytes = new Uint8Array(wav);
    expect(String.fromCharCode(...bytes.slice(0, 4))).toBe("RIFF");
    expect(String.fromCharCode(...bytes.slice(8, 12))).toBe("WAVE");
    expect(bytes.length).toBe(44 + 5 * 2);
  });

  it("downsamples 48kHz audio to 16kHz", () => {
    const input = new Float32Array(480).fill(0.25);
    const out = downsampleBuffer(input, 48000, 16000);
    expect(out.length).toBe(160);
    expect(out[0]).toBeCloseTo(0.25, 4);
  });
});

describe("Voice Activity Detection (VAD) & RMS energy", () => {
  it("computes normalized RMS levels", () => {
    expect(computeRmsLevel(new Float32Array(128).fill(0))).toBe(0);
    expect(computeRmsLevel(new Float32Array(128).fill(0.1))).toBeGreaterThan(20);
  });

  it("detects speech start followed by silence end_of_speech", () => {
    const vad = new VadMonitor({
      speechThreshold: 10,
      minSpeechMs: 300,
      silenceTimeoutMs: 1000,
    });
    vad.reset(0);

    expect(vad.processFrame(2, 100)).toBe("idle");
    expect(vad.processFrame(25, 200)).toBe("speaking");
    expect(vad.processFrame(28, 600)).toBe("speaking");
    expect(vad.processFrame(3, 1200)).toBe("speaking");
    expect(vad.processFrame(2, 1650)).toBe("end_of_speech");
    expect(vad.hasHeardSpeech()).toBe(true);
  });

  it("ignores brief noise bursts shorter than minSpeechMs", () => {
    const vad = new VadMonitor({
      speechThreshold: 10,
      minSpeechMs: 350,
      silenceTimeoutMs: 800,
      maxTurnMs: 5000,
    });
    vad.reset(0);

    expect(vad.processFrame(20, 100)).toBe("speaking");
    expect(vad.processFrame(2, 200)).toBe("speaking");
    expect(vad.processFrame(2, 1500)).toBe("speaking");
    expect(vad.hasHeardSpeech()).toBe(false);
  });
});

describe("Bilingual TTS text preparation", () => {
  it("strips expression cues for standard engines like WebSpeech", () => {
    expect(stripEmotionTags("[cười] Xin chào bạn nhỏ [thở dài]")).toBe("Xin chào bạn nhỏ");
    expect(
      prepareTtsText("[cười] Good morning!", { lang: "en", forBackend: false })
    ).toBe("Good morning!");
  });

  it("prepends gentle smile cue for Cấp 1 Vietnamese VieNeu prompts when requested", () => {
    expect(
      prepareTtsText("Con đọc rõ lắm!", {
        lang: "vi",
        forBackend: true,
        kidEmotionCue: true,
      })
    ).toBe("[cười] Con đọc rõ lắm!");
  });

  it("does not alter English sentences even when kidEmotionCue is true", () => {
    expect(
      prepareTtsText("Hello my friend!", {
        lang: "en",
        forBackend: true,
        kidEmotionCue: true,
      })
    ).toBe("Hello my friend!");
  });
});

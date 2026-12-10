import { describe, expect, it } from "vitest";
import {
  applyAudioPlaybackRate,
  computeRmsLevel,
  downsampleBuffer,
  encodeWav16kMono,
  mergeFloat32,
  parseNativeDialogueLines,
  prepareTtsText,
  speakBilingualSequence,
  speakNativeDialogue,
  splitBilingualSegments,
  stopSpeaking,
  stripEmotionTags,
  stripIpaAnnotations,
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

  it("strips IPA phoneme notations without damaging normal words", () => {
    expect(stripIpaAnnotations("Chú ý âm /θ/ và /ɪd/ trong từ 'visited' (/ˈvɪzɪtɪd/)")).toBe(
      "Chú ý âm và trong từ 'visited'"
    );
  });

  it("splits colon-separated and quoted bilingual Vietnamese/English sentences accurately", () => {
    const segs1 = splitBilingualSegments(
      "Chào con! Con nghe cô đọc mẫu rồi nói theo: My name is Minh and I love drawing."
    );
    expect(segs1).toEqual([
      { text: "Chào con! Con nghe cô đọc mẫu rồi nói theo:", lang: "vi" },
      { text: "My name is Minh and I love drawing.", lang: "en" },
    ]);

    const segs2 = splitBilingualSegments(
      "Chú ý bật âm cuối /s/ ở 'cats' và 'books' nhé: I like cats and comic books."
    );
    expect(segs2).toEqual([
      { text: "Chú ý bật âm cuối ở", lang: "vi" },
      { text: "cats", lang: "en" },
      { text: "và", lang: "vi" },
      { text: "books", lang: "en" },
      { text: "nhé:", lang: "vi" },
      { text: "I like cats and comic books.", lang: "en" },
    ]);

    const pureEn = splitBilingualSegments("Hey, I'm Minh, and I'm really into drawing!", "en");
    expect(pureEn).toEqual([
      { text: "Hey, I'm Minh, and I'm really into drawing!", lang: "en" },
    ]);

    const pureVi = splitBilingualSegments(
      "Hôm nay cô trò mình luyện giới thiệu bản thân thật tự tin nhé!"
    );
    expect(pureVi).toEqual([
      { text: "Hôm nay cô trò mình luyện giới thiệu bản thân thật tự tin nhé!", lang: "vi" },
    ]);
  });

  it("cancels remaining bilingual segments immediately when stopSpeaking() is called", async () => {
    const spoken: string[] = [];
    const res = await speakBilingualSequence(
      [
        { text: "Chào con!", lang: "vi" },
        { text: "My name is Minh.", lang: "en" },
        { text: "Giỏi lắm!", lang: "vi" },
      ],
      { rate: 0.85 },
      async (seg) => {
        spoken.push(`${seg.lang}:${seg.text}`);
        if (spoken.length === 1) {
          stopSpeaking();
        }
      }
    );
    expect(spoken).toEqual(["vi:Chào con!"]);
    expect(res.cancelled).toBe(true);
    expect(res.playedCount).toBe(0);
  });

  it("prefetches segment i+1 while segment i plays and preserves pitch across speeds", async () => {
    const timeline: string[] = [];
    const res = await speakBilingualSequence(
      [
        { text: "Con nghe cô đọc mẫu:", lang: "vi" },
        { text: "My name is Minh.", lang: "en" },
      ],
      { rate: 0.75 },
      async (seg) => {
        timeline.push(`speak:${seg.text}`);
      },
      async (seg) => {
        timeline.push(`prefetch:${seg.text}`);
        return null;
      }
    );
    expect(res.cancelled).toBe(false);
    expect(res.playedCount).toBe(2);
    // Segment 2 is prefetched right before/while segment 1 speaks
    const prefetchSecondIdx = timeline.indexOf("prefetch:My name is Minh.");
    const speakSecondIdx = timeline.indexOf("speak:My name is Minh.");
    expect(prefetchSecondIdx).toBeGreaterThan(-1);
    expect(prefetchSecondIdx).toBeLessThan(speakSecondIdx);

    const mockAudio = { playbackRate: 1 } as HTMLAudioElement & {
      preservesPitch?: boolean;
      webkitPreservesPitch?: boolean;
    };
    applyAudioPlaybackRate(mockAudio, 0.75);
    expect(mockAudio.playbackRate).toBe(0.75);
    expect(mockAudio.preservesPitch).toBe(true);
    expect(mockAudio.webkitPreservesPitch).toBe(true);
  });

  it("parses multi-speaker English dialogues with distinct native voices and tracks active speaker", async () => {
    const script = [
      "Emma: Hello Tom! Ready for our English club?",
      "Tom: Hi Emma! Let's practice together today.",
    ].join("\n");
    const lines = parseNativeDialogueLines(script, "en-US");
    expect(lines).toHaveLength(2);
    expect(lines[0].speaker).toBe("Emma");
    expect(lines[1].speaker).toBe("Tom");
    expect(lines[0].voicePreset).not.toBe(lines[1].voicePreset);

    const narrative = parseNativeDialogueLines("One sunny morning in Hanoi.\nLan walked to school.", "en-GB", "en-GB-LibbyNeural");
    expect(narrative).toHaveLength(1);
    expect(narrative[0].voicePreset).toBe("en-GB-LibbyNeural");

    const seenSpeakers: Array<string | null> = [];
    const res = await speakNativeDialogue(
      script,
      {
        accent: "en-US",
        rate: 0.9,
        onSpeakerChange: (sp) => seenSpeakers.push(sp),
      },
      async () => {}
    );
    expect(res.cancelled).toBe(false);
    expect(res.playedCount).toBe(2);
    expect(res.speakerCount).toBe(2);
    expect(seenSpeakers).toEqual(["Emma", "Tom", null]);
  });
});

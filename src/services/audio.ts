import { api } from "./api";
import type { VoiceRole } from "../types";

let activeAudio: HTMLAudioElement | null = null;
let activeFinishResolver: (() => void) | null = null;
let playbackToken = 0;
const speakingListeners = new Set<(speaking: boolean) => void>();
const CLIENT_AUDIO_CACHE_MAX = 48;
const clientAudioCache = new Map<
  string,
  { audioBase64: string; mimeType: string; providerUsed?: string }
>();

export type VoiceInstructionMode = "en_only" | "bilingual";

export interface BilingualSegment {
  text: string;
  lang: "vi" | "en";
}

function makeClientCacheKey(
  lang: "en" | "vi",
  accent: string,
  voiceRole: VoiceRole | undefined,
  backendText: string
): string {
  return `${lang}|${accent}|${voiceRole ?? "default"}|${backendText.replace(/\s+/g, " ").trim()}`;
}

export function clearClientAudioCache(): void {
  clientAudioCache.clear();
}

function setClientAudioCache(
  key: string,
  val: { audioBase64: string; mimeType: string; providerUsed?: string }
): void {
  if (clientAudioCache.has(key)) {
    clientAudioCache.delete(key);
  }
  while (clientAudioCache.size >= CLIENT_AUDIO_CACHE_MAX) {
    const oldest = clientAudioCache.keys().next().value;
    if (oldest !== undefined) clientAudioCache.delete(oldest);
    else break;
  }
  clientAudioCache.set(key, val);
}

/** Applies playbackRate while preserving natural voice pitch across 0.75x / 1.0x / 1.25x. */
export function applyAudioPlaybackRate(audio: HTMLAudioElement, rate: number): void {
  const clamped = Math.max(0.6, Math.min(1.5, rate));
  audio.playbackRate = clamped;
  const extended = audio as HTMLAudioElement & {
    preservesPitch?: boolean;
    mozPreservesPitch?: boolean;
    webkitPreservesPitch?: boolean;
  };
  extended.preservesPitch = true;
  extended.mozPreservesPitch = true;
  extended.webkitPreservesPitch = true;
}

function notifySpeaking(speaking: boolean): void {
  speakingListeners.forEach((fn) => fn(speaking));
}

export function subscribeSpeakingState(cb: (speaking: boolean) => void): () => void {
  speakingListeners.add(cb);
  return () => {
    speakingListeners.delete(cb);
  };
}

export function stopSpeaking(): void {
  playbackToken += 1;
  if (activeAudio) {
    activeAudio.onended = null;
    activeAudio.onerror = null;
    activeAudio.pause();
    activeAudio.currentTime = 0;
    activeAudio = null;
  }
  if (typeof window !== "undefined" && "speechSynthesis" in window) {
    window.speechSynthesis.cancel();
  }
  if (activeFinishResolver) {
    const resolve = activeFinishResolver;
    activeFinishResolver = null;
    resolve();
  }
  notifySpeaking(false);
}

/**
 * Plays TTS audio (OpenAI Neural MP3 when configured, or Web Speech API fallback).
 * Returns a Promise that resolves once playback ends (or is interrupted via stopSpeaking).
 */
export function unlockMobileAudio(): void {
  if (typeof window === "undefined") return;
  try {
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (AudioCtx) {
      const ctx = new AudioCtx();
      if (ctx.state === "suspended") {
        void ctx.resume().then(() => ctx.close()).catch(() => {});
      } else {
        void ctx.close().catch(() => {});
      }
    }
  } catch {
    // Ignore unsupported audio unlock
  }
}

export interface SpeakTextOptions {
  lang?: "en" | "vi";
  accent?: "en-US" | "en-GB";
  rate?: number;
  voiceRole?: VoiceRole;
  kidEmotionCue?: boolean;
}

export interface SpeakBilingualOptions {
  accent?: "en-US" | "en-GB";
  rate?: number;
  viRate?: number;
  voiceRole?: VoiceRole;
  kidEmotionCue?: boolean;
  defaultLang?: "vi" | "en";
}

const VI_DIACRITIC_RE =
  /[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]/i;

const IPA_SPECIAL_RE = /[ˈˌːɪʊəæɑɔɛɜʌθðʃʒŋɡɾɹ]/;

const SHORT_PHONEME_RE =
  /^\/(?:-?[a-z]{1,3}|tʃ|dʒ)(?:\s*,\s*-?[a-z]{1,3})*\/$/i;

/**
 * Strips IPA transcriptions (e.g. /ˈdrɔːɪŋ/, /θ/, /ɪd/, /s/) so TTS engines
 * never read phonetic slash symbols aloud.
 */
export function stripIpaAnnotations(text: string): string {
  const withoutParensIpa = text.replace(/\(\s*\/[^/\n]{1,80}\/\s*\)/g, " ");
  const withoutSlashIpa = withoutParensIpa.replace(
    /(^|[\s([—–-])(\/[^/\n]{1,80}\/)(?=$|[\s.,!?;:)\]—–-])/g,
    (full, prefix: string, body: string) => {
      if (IPA_SPECIAL_RE.test(body) || SHORT_PHONEME_RE.test(body)) {
        return prefix;
      }
      return full;
    }
  );
  return withoutSlashIpa.replace(/\s+/g, " ").trim();
}

function classifyChunkLang(text: string, fallback: "vi" | "en"): "vi" | "en" {
  const trimmed = text.trim();
  if (!trimmed) return fallback;
  if (VI_DIACRITIC_RE.test(trimmed)) return "vi";
  if (/[a-zA-Z]/.test(trimmed)) {
    const words = trimmed.toLowerCase().match(/[a-z]+/g) ?? [];
    const pureViUnaccented = new Set(["em", "con", "co", "ban", "nhe", "nha", "khong", "va"]);
    if (words.length > 0 && words.every((w) => pureViUnaccented.has(w))) {
      return "vi";
    }
    return "en";
  }
  return fallback;
}

/**
 * Splits mixed Vietnamese + English text into ordered language-tagged segments
 * so Vietnamese instructions are read with a Vietnamese voice and English phrases
 * automatically switch to an English voice.
 */
export function splitBilingualSegments(
  rawText: string,
  defaultLang: "vi" | "en" = "vi"
): BilingualSegment[] {
  const cleaned = stripIpaAnnotations(stripEmotionTags(rawText));
  if (!cleaned) return [];

  // Tokenize quoted phrases first ("...", “...”, or non-contraction '...')
  const quoteRegex =
    /(?:“([^”\n]{1,220})”|"([^"\n]{1,220})"|(^|[\s([—–-]):?\s*'([^'\n]{1,180})'(?=$|[\s.,!?;:)\]—–-]))/g;

  const pieces: Array<{ text: string; quoted: boolean }> = [];
  let lastIndex = 0;
  let match: RegExpExecArray | null;

  while ((match = quoteRegex.exec(cleaned)) !== null) {
    const full = match[0];
    const start = match.index;
    const leading = match[3] ?? "";
    const content = (match[1] ?? match[2] ?? match[4] ?? "").trim();

    if (start > lastIndex) {
      pieces.push({ text: cleaned.slice(lastIndex, start), quoted: false });
    }
    if (leading) {
      pieces.push({ text: leading, quoted: false });
    }
    if (content) {
      pieces.push({ text: content, quoted: true });
    }
    lastIndex = start + full.length;
  }
  if (lastIndex < cleaned.length) {
    pieces.push({ text: cleaned.slice(lastIndex), quoted: false });
  }

  const rawSegments: BilingualSegment[] = [];

  for (const piece of pieces) {
    const trimmed = piece.text.trim();
    if (!trimmed) continue;

    if (piece.quoted) {
      const lang = classifyChunkLang(trimmed, "en");
      rawSegments.push({ text: trimmed, lang });
      continue;
    }

    // Split around colons or line breaks where instruction (VI) introduces sample (EN)
    const colonParts = trimmed.split(/(?<=:)\s+|\n+/);
    for (const part of colonParts) {
      const subParts = part.split(/(?<=[.!?…])\s+/);
      for (const sub of subParts) {
        const s = sub.trim();
        if (!s || /^[:.,!?;—–\-()]+$/.test(s)) continue;
        const lang = classifyChunkLang(s, defaultLang);
        rawSegments.push({ text: s, lang });
      }
    }
  }

  // Merge adjacent segments with identical language
  const merged: BilingualSegment[] = [];
  for (const seg of rawSegments) {
    const last = merged[merged.length - 1];
    if (last && last.lang === seg.lang) {
      last.text = `${last.text} ${seg.text}`.replace(/\s+/g, " ").trim();
    } else {
      merged.push({ ...seg });
    }
  }

  return merged;
}

/** Strips VieNeu-TTS expression cue tags so standard TTS engines never pronounce brackets literally. */
export function stripEmotionTags(text: string): string {
  return text
    .replace(/\[(cười|thở dài|hắng giọng)\]/gi, " ")
    .replace(/\s+/g, " ")
    .trim();
}

/** Prepares text cleanly for TTS engines, optionally keeping or adding gentle [cười] cues for Cấp 1 VieNeu-TTS. */
export function prepareTtsText(
  rawText: string,
  options: { lang?: "en" | "vi"; forBackend?: boolean; kidEmotionCue?: boolean } = {}
): string {
  const trimmed = rawText.trim();
  if (!trimmed) return "";
  if (!options.forBackend) {
    return stripEmotionTags(trimmed);
  }
  const hasTag = /\[(cười|thở dài|hắng giọng)\]/i.test(trimmed);
  if (hasTag) return trimmed;
  if (options.kidEmotionCue && options.lang === "vi" && trimmed.length <= 220) {
    return `[cười] ${trimmed}`;
  }
  return trimmed;
}

async function fetchOrGetCachedTts(
  text: string,
  options: SpeakTextOptions
): Promise<{
  audioBase64?: string | null;
  mimeType?: string | null;
  fallbackWebSpeech: boolean;
  providerUsed?: string;
} | null> {
  const lang = options.lang ?? "en";
  const accent = options.accent ?? "en-US";
  const rate = options.rate ?? 1.0;
  const voiceRole = options.voiceRole;

  const backendText = prepareTtsText(text, {
    lang,
    forBackend: true,
    kidEmotionCue: options.kidEmotionCue,
  });
  if (!backendText) return null;

  const key = makeClientCacheKey(lang, accent, voiceRole, backendText);
  const hit = clientAudioCache.get(key);
  if (hit) {
    return {
      audioBase64: hit.audioBase64,
      mimeType: hit.mimeType,
      fallbackWebSpeech: false,
      providerUsed: hit.providerUsed ? `${hit.providerUsed}:ram` : "ram-cache",
    };
  }

  try {
    const res = await api.generateTtsAudio(backendText, accent, rate, voiceRole, lang);
    if (res.audioBase64 && !res.fallbackWebSpeech) {
      setClientAudioCache(key, {
        audioBase64: res.audioBase64,
        mimeType: res.mimeType || "audio/mpeg",
        providerUsed: res.providerUsed,
      });
    }
    return res;
  } catch {
    return null;
  }
}

/**
 * Prefetches TTS audio in the background so playback starts instantaneously when the learner taps Listen.
 */
export async function prefetchTtsBatch(
  items: Array<{
    text: string;
    lang?: "en" | "vi";
    accent?: "en-US" | "en-GB";
    voiceRole?: VoiceRole;
    kidEmotionCue?: boolean;
  }>
): Promise<void> {
  const unique = items
    .filter((it) => it.text.trim().length > 0)
    .slice(0, 4);
  if (unique.length === 0) return;

  await Promise.allSettled(
    unique.map((it) =>
      fetchOrGetCachedTts(it.text, {
        lang: it.lang ?? "en",
        accent: it.accent ?? "en-US",
        rate: 1.0,
        voiceRole: it.voiceRole,
        kidEmotionCue: it.kidEmotionCue,
      })
    )
  );
}

type PrefetchedPayload = Awaited<ReturnType<typeof fetchOrGetCachedTts>>;

async function playSingleSegment(
  text: string,
  options: SpeakTextOptions,
  token: number,
  manageSpeakingState: boolean,
  prefetched?: Promise<PrefetchedPayload>
): Promise<{ mode: "backend-audio" | "cloud-mp3" | "web-speech" | "unavailable"; providerUsed?: string }> {
  if (token !== playbackToken) {
    return { mode: "unavailable" };
  }

  const lang = options.lang ?? "en";
  const accent = options.accent ?? "en-US";
  const rate = options.rate ?? 1.0;
  const voiceRole = options.voiceRole;

  const res = prefetched ? await prefetched : await fetchOrGetCachedTts(text, options);
  if (token !== playbackToken) {
    return { mode: "unavailable" };
  }

  if (res && res.audioBase64 && !res.fallbackWebSpeech) {
    const mime = res.mimeType || "audio/wav";
    const audio = new Audio(`data:${mime};base64,${res.audioBase64}`);
    applyAudioPlaybackRate(audio, rate);
    activeAudio = audio;
    if (manageSpeakingState) notifySpeaking(true);
    await new Promise<void>((resolve) => {
      const finish = () => {
        if (activeFinishResolver === finish) activeFinishResolver = null;
        if (activeAudio === audio) activeAudio = null;
        if (manageSpeakingState) notifySpeaking(false);
        resolve();
      };
      activeFinishResolver = finish;
      audio.onended = finish;
      audio.onerror = finish;
      audio.play().catch(finish);
    });
    const isMp3 = mime.includes("mpeg");
    return {
      mode: isMp3 ? "cloud-mp3" : "backend-audio",
      providerUsed: res.providerUsed,
    };
  }

  const webSpeechText = prepareTtsText(text, { lang, forBackend: false });
  if (!webSpeechText) {
    return { mode: "unavailable" };
  }

  if (typeof window !== "undefined" && "speechSynthesis" in window) {
    if (manageSpeakingState) notifySpeaking(true);
    await new Promise<void>((resolve) => {
      const utter = new SpeechSynthesisUtterance(webSpeechText);
      const targetLang = lang === "vi" ? "vi-VN" : accent;
      utter.lang = targetLang;
      utter.rate = Math.max(0.6, Math.min(1.5, rate));
      utter.pitch =
        voiceRole === "kid_friendly" ? 1.08 : voiceRole === "academic" ? 0.96 : 1.0;

      const voices = window.speechSynthesis.getVoices();
      const matched =
        lang === "vi"
          ? voices.find((v) => v.lang.toLowerCase() === "vi-vn") ||
            voices.find((v) => v.lang.toLowerCase().startsWith("vi"))
          : voices.find((v) => v.lang.toLowerCase() === accent.toLowerCase()) ||
            voices.find((v) => v.lang.toLowerCase().startsWith("en"));
      if (matched) {
        utter.voice = matched;
      }

      const estimatedMs = Math.min(30000, Math.max(2500, webSpeechText.length * 105));
      const timer = setTimeout(() => finish(), estimatedMs);

      const finish = () => {
        clearTimeout(timer);
        if (activeFinishResolver === finish) activeFinishResolver = null;
        if (manageSpeakingState) notifySpeaking(false);
        resolve();
      };
      activeFinishResolver = finish;
      utter.onend = finish;
      utter.onerror = finish;
      window.speechSynthesis.speak(utter);
    });
    return { mode: "web-speech", providerUsed: "webspeech" };
  }

  return { mode: "unavailable" };
}

/**
 * Plays synthesized bilingual speech via VieNeu-TTS / Native Neural / OpenAI TTS backend,
 * falling back smoothly to the browser's Web Speech API when offline or unconfigured.
 */
export async function speakText(
  text: string,
  options: SpeakTextOptions = {}
): Promise<{ mode: "backend-audio" | "cloud-mp3" | "web-speech" | "unavailable"; providerUsed?: string }> {
  stopSpeaking();
  const token = ++playbackToken;
  return playSingleSegment(text, options, token, true);
}

/**
 * Plays a sequence of language-tagged segments with lookahead prefetching:
 * while segment `i` plays, segment `i + 1` is synthesized/cached in parallel so bilingual transitions
 * have near-zero gap. Supports instant cancellation via stopSpeaking().
 */
export async function speakBilingualSequence(
  segments: BilingualSegment[],
  options: SpeakBilingualOptions = {},
  customSpeaker?: (seg: BilingualSegment, opts: SpeakTextOptions) => Promise<unknown>,
  customPrefetcher?: (seg: BilingualSegment, opts: SpeakTextOptions) => Promise<PrefetchedPayload>
): Promise<{ playedCount: number; cancelled: boolean }> {
  const valid = segments.filter((s) => s.text.trim().length > 0);
  if (valid.length === 0) {
    return { playedCount: 0, cancelled: false };
  }

  stopSpeaking();
  const token = ++playbackToken;
  notifySpeaking(true);
  let playedCount = 0;

  const buildSegOpts = (seg: BilingualSegment): SpeakTextOptions => ({
    lang: seg.lang,
    accent: options.accent ?? "en-US",
    rate:
      seg.lang === "vi"
        ? Math.max(0.85, Math.min(1.2, options.viRate ?? 1.0))
        : options.rate ?? 1.0,
    voiceRole: options.voiceRole,
    kidEmotionCue: seg.lang === "vi" ? options.kidEmotionCue : false,
  });

  const startPrefetch = (seg: BilingualSegment | undefined): Promise<PrefetchedPayload> | undefined => {
    if (!seg || token !== playbackToken) return undefined;
    const opts = buildSegOpts(seg);
    if (customPrefetcher) return customPrefetcher(seg, opts);
    if (customSpeaker) return undefined;
    return fetchOrGetCachedTts(seg.text, opts);
  };

  try {
    let nextPrefetch = startPrefetch(valid[0]);

    for (let i = 0; i < valid.length; i++) {
      if (token !== playbackToken) {
        return { playedCount, cancelled: true };
      }
      const seg = valid[i];
      const segOptions = buildSegOpts(seg);
      const currentPrefetch = nextPrefetch;

      // Kick off lookahead prefetch for segment i + 1 while segment i plays!
      nextPrefetch = i + 1 < valid.length ? startPrefetch(valid[i + 1]) : undefined;

      if (customSpeaker) {
        if (currentPrefetch) await currentPrefetch;
        await customSpeaker(seg, segOptions);
      } else {
        await playSingleSegment(seg.text, segOptions, token, false, currentPrefetch);
      }

      if (token !== playbackToken) {
        return { playedCount, cancelled: true };
      }
      playedCount += 1;
    }
    return { playedCount, cancelled: false };
  } finally {
    if (token === playbackToken) {
      notifySpeaking(false);
    }
  }
}

/**
 * Splits a mixed Vietnamese + English string and speaks each part in its matching voice.
 */
export async function speakMixedText(
  text: string,
  options: SpeakBilingualOptions = {}
): Promise<{ playedCount: number; cancelled: boolean }> {
  const segments = splitBilingualSegments(text, options.defaultLang ?? "vi");
  return speakBilingualSequence(segments, options);
}

/**
 * Convenience wrapper for speaking English practice prompts and tutor replies.
 */
export async function speakEnglish(
  text: string,
  accent: "en-US" | "en-GB" = "en-US",
  rate = 1.0,
  voiceRole?: VoiceRole
): Promise<{ mode: "backend-audio" | "cloud-mp3" | "web-speech" | "unavailable"; providerUsed?: string }> {
  return speakText(text, { lang: "en", accent, rate, voiceRole });
}

export interface NativeDialogueLine {
  speaker: string | null;
  text: string;
  voicePreset: string;
  accent: "en-US" | "en-GB";
}

const MALE_SPEAKER_HINTS = [
  "tom", "nam", "minh", "hung", "phong", "ryan", "guy", "ben", "alex",
  "david", "john", "mr.", "dad", "father", "brother", "grandpa", "uncle",
  "peter", "nick", "tony", "leo", "william", "andrew",
];

function pickDialogueNativeVoice(
  speaker: string | null,
  defaultAccent: "en-US" | "en-GB",
  speakerIndex: number
): { voicePreset: string; accent: "en-US" | "en-GB" } {
  if (!speaker) {
    return {
      voicePreset: defaultAccent === "en-GB" ? "en-GB-SoniaNeural" : "en-US-AriaNeural",
      accent: defaultAccent,
    };
  }
  const lower = speaker.trim().toLowerCase();
  const isMale = MALE_SPEAKER_HINTS.some(
    (h) => lower === h || lower.startsWith(`${h} `) || lower.includes(` ${h}`)
  );
  if (isMale) {
    if (defaultAccent === "en-GB") {
      const voices = ["en-GB-RyanNeural", "en-US-GuyNeural", "en-AU-WilliamNeural"];
      const picked = voices[speakerIndex % voices.length];
      return { voicePreset: picked, accent: picked.startsWith("en-GB") ? "en-GB" : "en-US" };
    }
    const voices = ["en-US-GuyNeural", "en-GB-RyanNeural", "en-US-AndrewMultilingualNeural"];
    const picked = voices[speakerIndex % voices.length];
    return { voicePreset: picked, accent: picked.startsWith("en-GB") ? "en-GB" : "en-US" };
  }
  if (defaultAccent === "en-GB") {
    const voices = ["en-GB-SoniaNeural", "en-US-AriaNeural", "en-AU-NatashaNeural"];
    const picked = voices[speakerIndex % voices.length];
    return { voicePreset: picked, accent: picked.startsWith("en-GB") ? "en-GB" : "en-US" };
  }
  const voices = ["en-US-AriaNeural", "en-GB-SoniaNeural", "en-AU-NatashaNeural"];
  const picked = voices[speakerIndex % voices.length];
  return { voicePreset: picked, accent: picked.startsWith("en-GB") ? "en-GB" : "en-US" };
}

/**
 * Splits a lesson script into dialogue turns when formatted with speaker labels (`Emma: ...`, `Tom: ...`),
 * assigning distinct native Edge Neural voices across speakers; returns a single narrative turn otherwise.
 */
export function parseNativeDialogueLines(
  rawScript: string,
  defaultAccent: "en-US" | "en-GB" = "en-US",
  fallbackVoicePreset?: string
): NativeDialogueLine[] {
  const rawLines = rawScript
    .split(/\r?\n+/)
    .map((l) => stripEmotionTags(l).trim())
    .filter(Boolean);
  if (rawLines.length === 0) return [];
  const cleaned = rawLines.join(" ");

  const speakerRe = /^([A-Z][A-Za-zÀ-ỹ.\s]{1,22}):\s+(.+)$/;
  const speakerIndices = new Map<string, number>();
  const parsed: NativeDialogueLine[] = [];
  let hasAnySpeaker = false;

  for (const line of rawLines) {
    const m = line.match(speakerRe);
    if (m) {
      hasAnySpeaker = true;
      const speaker = m[1].trim();
      const text = m[2].trim();
      if (!speakerIndices.has(speaker)) {
        speakerIndices.set(speaker, speakerIndices.size);
      }
      const idx = speakerIndices.get(speaker) ?? 0;
      const picked = pickDialogueNativeVoice(speaker, defaultAccent, idx);
      parsed.push({
        speaker,
        text,
        voicePreset: picked.voicePreset,
        accent: picked.accent,
      });
    } else {
      parsed.push({
        speaker: null,
        text: line,
        voicePreset:
          fallbackVoicePreset ??
          (defaultAccent === "en-GB" ? "en-GB-SoniaNeural" : "en-US-AriaNeural"),
        accent: defaultAccent,
      });
    }
  }

  if (!hasAnySpeaker) {
    return [
      {
        speaker: null,
        text: cleaned.replace(/\r?\n+/g, " "),
        voicePreset:
          fallbackVoicePreset ??
          (defaultAccent === "en-GB" ? "en-GB-SoniaNeural" : "en-US-AriaNeural"),
        accent: defaultAccent,
      },
    ];
  }

  return parsed.filter((l) => l.text.length > 0);
}

/**
 * Speaks a lesson passage or multi-speaker dialogue sequentially using native voice presets
 * with lookahead prefetch and immediate cancellation via stopSpeaking().
 */
export async function speakNativeDialogue(
  script: string,
  options: {
    accent?: "en-US" | "en-GB";
    rate?: number;
    voicePreset?: string;
    onSpeakerChange?: (speaker: string | null, index: number) => void;
  } = {},
  customSpeaker?: (line: NativeDialogueLine) => Promise<void>
): Promise<{ playedCount: number; cancelled: boolean; speakerCount: number }> {
  const defaultAccent = options.accent ?? "en-US";
  const rate = options.rate ?? 1.0;
  const lines = parseNativeDialogueLines(script, defaultAccent, options.voicePreset);
  const speakerCount = new Set(lines.map((l) => l.speaker).filter(Boolean)).size;

  if (lines.length === 0) {
    options.onSpeakerChange?.(null, -1);
    return { playedCount: 0, cancelled: false, speakerCount: 0 };
  }

  stopSpeaking();
  const token = ++playbackToken;
  let playedCount = 0;
  notifySpeaking(true);

  const startPrefetch = (line: NativeDialogueLine | undefined): Promise<PrefetchedPayload> | undefined => {
    if (!line || token !== playbackToken || customSpeaker) return undefined;
    return fetchOrGetCachedTts(line.text, {
      lang: "en",
      accent: line.accent,
      rate: 1.0,
      voiceRole: line.voicePreset,
    });
  };

  try {
    let nextPrefetch = startPrefetch(lines[0]);
    for (let i = 0; i < lines.length; i++) {
      if (token !== playbackToken) {
        return { playedCount, cancelled: true, speakerCount };
      }
      const line = lines[i];
      options.onSpeakerChange?.(line.speaker, i);
      const currentPrefetch = nextPrefetch;
      nextPrefetch = i + 1 < lines.length ? startPrefetch(lines[i + 1]) : undefined;

      if (customSpeaker) {
        await customSpeaker(line);
      } else {
        await playSingleSegment(
          line.text,
          {
            lang: "en",
            accent: line.accent,
            rate,
            voiceRole: line.voicePreset,
          },
          token,
          false,
          currentPrefetch
        );
      }

      if (token !== playbackToken) {
        return { playedCount, cancelled: true, speakerCount };
      }
      playedCount += 1;
    }
    return { playedCount, cancelled: false, speakerCount };
  } finally {
    options.onSpeakerChange?.(null, -1);
    if (token === playbackToken) {
      notifySpeaking(false);
    }
  }
}

/** Computes normalized 0..100 RMS energy level from PCM audio samples. */
export function computeRmsLevel(samples: Float32Array): number {
  if (samples.length === 0) return 0;
  let sumSq = 0;
  for (let i = 0; i < samples.length; i++) {
    sumSq += samples[i] * samples[i];
  }
  const rms = Math.sqrt(sumSq / samples.length);
  return Math.min(100, Math.round(rms * 350));
}

export type VadState = "idle" | "speaking" | "end_of_speech";

export interface VadOptions {
  speechThreshold?: number;
  silenceTimeoutMs?: number;
  minSpeechMs?: number;
  maxTurnMs?: number;
}

/**
 * Pure Voice Activity Detection (VAD) state machine for hands-free conversation turn detection.
 */
export class VadMonitor {
  private readonly speechThreshold: number;
  private readonly silenceTimeoutMs: number;
  private readonly minSpeechMs: number;
  private readonly maxTurnMs: number;

  private startedSpeechAt: number | null = null;
  private lastSpeechAt: number | null = null;
  private armedAt: number | null = null;
  private triggered = false;

  constructor(opts: VadOptions = {}) {
    this.speechThreshold = opts.speechThreshold ?? 10;
    this.silenceTimeoutMs = opts.silenceTimeoutMs ?? 1250;
    this.minSpeechMs = opts.minSpeechMs ?? 350;
    this.maxTurnMs = opts.maxTurnMs ?? 15000;
  }

  reset(nowMs = Date.now()): void {
    this.startedSpeechAt = null;
    this.lastSpeechAt = null;
    this.armedAt = nowMs;
    this.triggered = false;
  }

  processFrame(rmsLevel: number, nowMs: number): VadState {
    if (this.triggered) return "end_of_speech";
    if (this.armedAt === null) {
      this.armedAt = nowMs;
    }

    if (rmsLevel >= this.speechThreshold) {
      if (this.startedSpeechAt === null) {
        this.startedSpeechAt = nowMs;
      }
      this.lastSpeechAt = nowMs;
      return "speaking";
    }

    if (this.startedSpeechAt !== null && this.lastSpeechAt !== null) {
      const speechDuration = this.lastSpeechAt - this.startedSpeechAt;
      const silenceDuration = nowMs - this.lastSpeechAt;
      if (speechDuration >= this.minSpeechMs && silenceDuration >= this.silenceTimeoutMs) {
        this.triggered = true;
        return "end_of_speech";
      }
      return "speaking";
    }

    if (nowMs - this.armedAt >= this.maxTurnMs) {
      this.triggered = true;
      return "end_of_speech";
    }

    return "idle";
  }

  hasHeardSpeech(): boolean {
    return (
      this.startedSpeechAt !== null &&
      this.lastSpeechAt !== null &&
      this.lastSpeechAt - this.startedSpeechAt >= this.minSpeechMs
    );
  }
}

export interface RecordedAudioResult {
  wavBase64: string;
  blobUrl: string;
  durationSeconds: number;
  heardSpeech: boolean;
}

/**
 * Pure Web Audio API 16kHz mono PCM WAV recorder with live waveform & optional VAD silence detection.
 */
export class WavMicRecorder {
  private stream: MediaStream | null = null;
  private audioCtx: AudioContext | null = null;
  private source: MediaStreamAudioSourceNode | null = null;
  private analyser: AnalyserNode | null = null;
  private processor: ScriptProcessorNode | null = null;
  private chunks: Float32Array[] = [];
  private rafId: number | null = null;
  private startedAt = 0;
  private inputSampleRate = 48000;
  private vad: VadMonitor | null = null;
  private vadFired = false;

  async start(
    onWaveform?: (levels: number[]) => void,
    vadConfig?: { onAutoStop: () => void; options?: VadOptions }
  ): Promise<void> {
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      throw new Error("Trình duyệt/WebView hiện tại không hỗ trợ truy cập micro.");
    }
    this.stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    this.audioCtx = new AudioCtx();
    if (this.audioCtx.state === "suspended") {
      await this.audioCtx.resume().catch(() => {});
    }
    this.inputSampleRate = this.audioCtx.sampleRate;
    this.source = this.audioCtx.createMediaStreamSource(this.stream);
    this.analyser = this.audioCtx.createAnalyser();
    this.analyser.fftSize = 64;
    this.processor = this.audioCtx.createScriptProcessor(4096, 1, 1);

    this.chunks = [];
    this.startedAt = Date.now();
    this.vadFired = false;
    this.vad = vadConfig ? new VadMonitor(vadConfig.options) : null;
    if (this.vad) {
      this.vad.reset(Date.now());
    }

    this.processor.onaudioprocess = (e) => {
      const data = e.inputBuffer.getChannelData(0);
      this.chunks.push(new Float32Array(data));

      if (this.vad && !this.vadFired && vadConfig) {
        const rms = computeRmsLevel(data);
        const state = this.vad.processFrame(rms, Date.now());
        if (state === "end_of_speech") {
          this.vadFired = true;
          vadConfig.onAutoStop();
        }
      }
    };

    this.source.connect(this.analyser);
    this.analyser.connect(this.processor);
    this.processor.connect(this.audioCtx.destination);

    if (onWaveform && this.analyser) {
      const freq = new Uint8Array(this.analyser.frequencyBinCount);
      const tick = () => {
        if (!this.analyser) return;
        this.analyser.getByteFrequencyData(freq);
        const bars = Array.from(freq.slice(0, 20)).map((v) => Math.round((v / 255) * 100));
        onWaveform(bars);
        this.rafId = requestAnimationFrame(tick);
      };
      this.rafId = requestAnimationFrame(tick);
    }
  }

  async stop(): Promise<RecordedAudioResult> {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    const heardSpeech = this.vad ? this.vad.hasHeardSpeech() : true;
    this.vad = null;

    this.processor?.disconnect();
    this.analyser?.disconnect();
    this.source?.disconnect();
    this.stream?.getTracks().forEach((t) => t.stop());
    if (this.audioCtx && this.audioCtx.state !== "closed") {
      await this.audioCtx.close();
    }

    const durationSeconds = Math.max(1, Math.round((Date.now() - this.startedAt) / 1000));
    const merged = mergeFloat32(this.chunks);
    const downsampled = downsampleBuffer(merged, this.inputSampleRate, 16000);
    const wavBytes = encodeWav16kMono(downsampled, 16000);
    const blob = new Blob([wavBytes], { type: "audio/wav" });
    const blobUrl = URL.createObjectURL(blob);
    const wavBase64 = uint8ToBase64(new Uint8Array(wavBytes));

    this.stream = null;
    this.audioCtx = null;
    this.source = null;
    this.analyser = null;
    this.processor = null;

    return { wavBase64, blobUrl, durationSeconds, heardSpeech };
  }
}

export function mergeFloat32(chunks: Float32Array[]): Float32Array {
  const total = chunks.reduce((acc, c) => acc + c.length, 0);
  const out = new Float32Array(total);
  let offset = 0;
  for (const c of chunks) {
    out.set(c, offset);
    offset += c.length;
  }
  return out;
}

export function downsampleBuffer(
  buffer: Float32Array,
  sampleRate: number,
  targetRate: number
): Float32Array {
  if (targetRate >= sampleRate || buffer.length === 0) {
    return buffer;
  }
  const ratio = sampleRate / targetRate;
  const newLength = Math.round(buffer.length / ratio);
  const result = new Float32Array(newLength);
  let offsetResult = 0;
  let offsetBuffer = 0;
  while (offsetResult < result.length) {
    const nextOffsetBuffer = Math.round((offsetResult + 1) * ratio);
    let accum = 0;
    let count = 0;
    for (let i = offsetBuffer; i < nextOffsetBuffer && i < buffer.length; i++) {
      accum += buffer[i];
      count++;
    }
    result[offsetResult] = count > 0 ? accum / count : 0;
    offsetResult++;
    offsetBuffer = nextOffsetBuffer;
  }
  return result;
}

export function encodeWav16kMono(samples: Float32Array, sampleRate = 16000): ArrayBuffer {
  const buffer = new ArrayBuffer(44 + samples.length * 2);
  const view = new DataView(buffer);

  const writeStr = (offset: number, s: string) => {
    for (let i = 0; i < s.length; i++) {
      view.setUint8(offset + i, s.charCodeAt(i));
    }
  };

  writeStr(0, "RIFF");
  view.setUint32(4, 36 + samples.length * 2, true);
  writeStr(8, "WAVE");
  writeStr(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, 1, true); // Mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  writeStr(36, "data");
  view.setUint32(40, samples.length * 2, true);

  let offset = 44;
  for (let i = 0; i < samples.length; i++) {
    const s = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7fff, true);
    offset += 2;
  }
  return buffer;
}

function uint8ToBase64(bytes: Uint8Array): string {
  let binary = "";
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize));
  }
  return btoa(binary);
}

export function isWebSpeechRecognitionSupported(): boolean {
  if (typeof window === "undefined") return false;
  return Boolean(
    (window as unknown as Record<string, unknown>).SpeechRecognition ||
      (window as unknown as Record<string, unknown>).webkitSpeechRecognition
  );
}

export function listenOnceWithWebSpeech(
  lang: "en-US" | "en-GB" = "en-US"
): Promise<string> {
  return new Promise((resolve, reject) => {
    const w = window as unknown as {
      SpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        maxAlternatives: number;
        onresult: ((e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
        onerror: ((e: { error: string }) => void) | null;
        start: () => void;
      };
      webkitSpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        maxAlternatives: number;
        onresult: ((e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
        onerror: ((e: { error: string }) => void) | null;
        start: () => void;
      };
    };
    const SR = w.SpeechRecognition || w.webkitSpeechRecognition;
    if (!SR) {
      reject(new Error("WebView không hỗ trợ nhận diện giọng nói trực tiếp."));
      return;
    }
    const rec = new SR();
    rec.lang = lang;
    rec.interimResults = false;
    rec.maxAlternatives = 1;
    rec.onresult = (e) => {
      const txt = e.results[0]?.[0]?.transcript ?? "";
      resolve(txt);
    };
    rec.onerror = (e) => {
      reject(new Error(e.error || "Speech recognition error"));
    };
    rec.start();
  });
}

/** Helper to attach a one-shot background speech recognizer alongside WAV capture when available. */
export class ParallelSpeechTranscriber {
  private rec: { stop?: () => void; abort?: () => void } | null = null;
  private transcript = "";

  start(lang: "en-US" | "en-GB"): void {
    this.transcript = "";
    const w = window as unknown as {
      SpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        continuous: boolean;
        onresult: ((e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
        onerror: (() => void) | null;
        start: () => void;
        stop: () => void;
        abort: () => void;
      };
      webkitSpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        continuous: boolean;
        onresult: ((e: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void) | null;
        onerror: (() => void) | null;
        start: () => void;
        stop: () => void;
        abort: () => void;
      };
    };
    const SR = w.SpeechRecognition || w.webkitSpeechRecognition;
    if (!SR) return;
    try {
      const r = new SR();
      r.lang = lang;
      r.interimResults = false;
      r.continuous = true;
      r.onresult = (e) => {
        const parts: string[] = [];
        for (let i = 0; i < e.results.length; i++) {
          const t = e.results[i]?.[0]?.transcript;
          if (t) parts.push(t);
        }
        this.transcript = parts.join(" ").trim();
      };
      r.onerror = () => {};
      r.start();
      this.rec = r;
    } catch {
      this.rec = null;
    }
  }

  stopAndGet(): string {
    try {
      this.rec?.stop?.();
    } catch {
      // ignore
    }
    this.rec = null;
    return this.transcript.trim();
  }
}

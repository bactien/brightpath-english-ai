/**
 * Lightweight Web Audio API sound-effects synthesizer for joyful, offline-first feedback.
 * Safe across Desktop WebView2 and Mobile Safari/Chrome without external audio files.
 */

const SFX_STORAGE_KEY = "bp_sfx_enabled_v1";

let sharedAudioCtx: AudioContext | null = null;

function getAudioContext(): AudioContext | null {
  if (typeof window === "undefined") return null;
  const Ctx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctx) return null;
  if (!sharedAudioCtx || sharedAudioCtx.state === "closed") {
    sharedAudioCtx = new Ctx();
  }
  if (sharedAudioCtx.state === "suspended") {
    sharedAudioCtx.resume().catch(() => undefined);
  }
  return sharedAudioCtx;
}

export function isSfxEnabled(): boolean {
  if (typeof window === "undefined") return true;
  try {
    const raw = window.localStorage.getItem(SFX_STORAGE_KEY);
    return raw === null ? true : raw !== "false";
  } catch {
    return true;
  }
}

export function setSfxEnabled(enabled: boolean): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(SFX_STORAGE_KEY, enabled ? "true" : "false");
  } catch {
    // ignore storage errors
  }
}

function playTone(freq: number, startOffsetSec: number, durationSec: number, type: OscillatorType = "sine", peakGain = 0.08): void {
  if (!isSfxEnabled()) return;
  const ctx = getAudioContext();
  if (!ctx) return;

  const now = ctx.currentTime + startOffsetSec;
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, now);

  gain.gain.setValueAtTime(0.0001, now);
  gain.gain.exponentialRampToValueAtTime(peakGain, now + 0.02);
  gain.gain.exponentialRampToValueAtTime(0.0001, now + durationSec);

  osc.connect(gain);
  gain.connect(ctx.destination);
  osc.start(now);
  osc.stop(now + durationSec + 0.02);
}

/** Gentle upbeat chime when a child answers correctly. */
export function playCorrectChime(): void {
  playTone(523.25, 0, 0.14, "triangle", 0.09); // C5
  playTone(659.25, 0.09, 0.18, "triangle", 0.09); // E5
}

/** Cheerful 4-note fanfare when completing a lesson, badge, or milestone >= 80%. */
export function playCelebrationChime(): void {
  playTone(523.25, 0, 0.13, "triangle", 0.09); // C5
  playTone(659.25, 0.1, 0.13, "triangle", 0.09); // E5
  playTone(783.99, 0.2, 0.15, "triangle", 0.1); // G5
  playTone(1046.5, 0.31, 0.28, "sine", 0.1); // C6
}

/** Soft, non-punitive nudge tone when trying again. */
export function playTryAgainTone(): void {
  playTone(349.23, 0, 0.14, "sine", 0.05); // F4
  playTone(311.13, 0.1, 0.18, "sine", 0.05); // Eb4
}

/** Subtle UI tap feedback. */
export function playClickPop(): void {
  playTone(680, 0, 0.05, "sine", 0.035);
}


import type { DifficultyTier, LessonRecord, VocabCard } from "../types";
import { parseNativeDialogueLines } from "./audio";

export type GradeFilter = number | "all";
export type TierFilter = DifficultyTier | "all";

export const TIER_META: Record<
  DifficultyTier,
  { labelVi: string; badgeCls: string }
> = {
  basic: {
    labelVi: "Cơ bản",
    badgeCls: "bg-emerald-100 text-emerald-800 border-emerald-200",
  },
  intermediate: {
    labelVi: "Vận dụng",
    badgeCls: "bg-sky-100 text-sky-800 border-sky-200",
  },
  advanced: {
    labelVi: "Nâng cao",
    badgeCls: "bg-amber-100 text-amber-900 border-amber-200",
  },
};

export function getTierMeta(tier?: string | null): {
  labelVi: string;
  badgeCls: string;
} {
  if (tier === "intermediate" || tier === "advanced" || tier === "basic") {
    return TIER_META[tier];
  }
  return TIER_META.basic;
}

export function filterLessonsByGradeAndTier<
  T extends Pick<LessonRecord, "grade" | "difficultyTier">
>(items: T[], gradeFilter: GradeFilter, tierFilter: TierFilter): T[] {
  return items.filter((item) => {
    if (gradeFilter !== "all" && item.grade !== gradeFilter) {
      return false;
    }
    if (
      tierFilter !== "all" &&
      (item.difficultyTier ?? "basic") !== tierFilter
    ) {
      return false;
    }
    return true;
  });
}

export function filterVocabByGradeAndTier(
  cards: VocabCard[],
  gradeFilter: GradeFilter,
  tierFilter: TierFilter
): VocabCard[] {
  return cards.filter((c) => {
    if (gradeFilter !== "all" && c.grade !== gradeFilter) {
      return false;
    }
    if (tierFilter !== "all" && (c.difficultyTier ?? "basic") !== tierFilter) {
      return false;
    }
    return true;
  });
}

export interface PrewarmItem {
  text: string;
  lang: "en";
  accent: "en-US" | "en-GB";
  voiceRole?: string;
}

/**
 * Extracts spoken English lines/sentences from a grade's lessons (honoring multi-speaker native voices)
 * so the app can pre-warm the 2-layer TTS cache for instant 0ms playback.
 */
export function collectPrewarmItems(
  lessons: LessonRecord[],
  defaultAccent: "en-US" | "en-GB",
  maxItems = 12
): PrewarmItem[] {
  const seen = new Set<string>();
  const out: PrewarmItem[] = [];

  const pushUnique = (item: PrewarmItem) => {
    const clean = item.text.trim();
    if (!clean || clean.length < 3) return;
    const key = `${item.voiceRole ?? ""}|${clean}`;
    if (seen.has(key)) return;
    seen.add(key);
    out.push({ ...item, text: clean });
  };

  for (const lesson of lessons) {
    if (out.length >= maxItems) break;
    const c = lesson.content as Record<string, unknown>;
    if (lesson.skill === "listening" && typeof c.script === "string") {
      const lines = parseNativeDialogueLines(
        c.script,
        defaultAccent,
        lesson.voicePreset ?? undefined
      );
      for (const ln of lines) {
        if (out.length >= maxItems) break;
        pushUnique({
          text: ln.text,
          lang: "en",
          accent: ln.accent,
          voiceRole: ln.voicePreset,
        });
      }
    } else if (lesson.skill === "speaking" && Array.isArray(c.sentences)) {
      for (const raw of c.sentences) {
        if (out.length >= maxItems) break;
        const txt = (raw as { text?: string })?.text;
        if (typeof txt === "string") {
          pushUnique({
            text: txt,
            lang: "en",
            accent: defaultAccent,
            voiceRole: lesson.voicePreset ?? undefined,
          });
        }
      }
    }
  }

  return out;
}


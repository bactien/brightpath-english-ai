import type {
  GrammarAttemptInput,
  GrammarExercise,
  GrammarMistakeExplainResponse,
  GrammarProgressItem,
  GrammarTopic,
} from "../types";

const CONTRACTIONS: Record<string, string> = {
  "can't": "cannot",
  "won't": "will not",
  "shan't": "shall not",
  "don't": "do not",
  "doesn't": "does not",
  "didn't": "did not",
  "isn't": "is not",
  "aren't": "are not",
  "wasn't": "was not",
  "weren't": "were not",
  "haven't": "have not",
  "hasn't": "has not",
  "hadn't": "had not",
  "wouldn't": "would not",
  "shouldn't": "should not",
  "couldn't": "could not",
  "mustn't": "must not",
  "i'm": "i am",
  "you're": "you are",
  "we're": "we are",
  "they're": "they are",
  "he's": "he is",
  "she's": "she is",
  "it's": "it is",
  "there's": "there is",
  "that's": "that is",
  "i've": "i have",
  "you've": "you have",
  "we've": "we have",
  "they've": "they have",
  "i'll": "i will",
  "you'll": "you will",
  "he'll": "he will",
  "she'll": "she will",
  "we'll": "we will",
  "they'll": "they will",
  "can not": "cannot",
};

/**
 * Normalizes student input for fair grammar evaluation:
 * trims whitespace, normalizes smart quotes, expands standard contractions
 * ("don't" <-> "do not", "I'm" <-> "I am"), and strips trailing punctuation.
 */
export function normalizeGrammarAnswer(input: string): string {
  const cleaned = input
    .trim()
    .replace(/[’‘]/g, "'")
    .toLowerCase()
    .replace(/[.!?]+$/g, "");

  if (!cleaned) return "";

  const normalizedMulti = cleaned.replace(/\bcan not\b/g, "cannot");
  const words = normalizedMulti.split(/\s+/).map((raw) => {
    const core = raw.replace(/^[,;]+|[,;]+$/g, "");
    return CONTRACTIONS[core] ?? core;
  });

  return words.filter(Boolean).join(" ");
}

export function isGrammarAnswerCorrect(
  userAnswer: string,
  exercise: Pick<GrammarExercise, "correctAnswer" | "acceptedAnswers">
): boolean {
  const normUser = normalizeGrammarAnswer(userAnswer);
  if (!normUser) return false;
  const accepted =
    exercise.acceptedAnswers && exercise.acceptedAnswers.length > 0
      ? exercise.acceptedAnswers
      : [exercise.correctAnswer];
  return accepted.some((ans) => normalizeGrammarAnswer(ans) === normUser);
}

export interface GrammarScoreSummary {
  total: number;
  correctCount: number;
  percentScore: number;
  tenPointScore: number;
  wrongPoints: string[];
  gradeLabelVi: string;
}

export function scoreGrammarSession(
  exercises: GrammarExercise[],
  answers: Record<string, string>
): GrammarScoreSummary {
  const total = exercises.length;
  if (total === 0) {
    return {
      total: 0,
      correctCount: 0,
      percentScore: 0,
      tenPointScore: 0,
      wrongPoints: [],
      gradeLabelVi: "Chưa có câu hỏi",
    };
  }

  let correctCount = 0;
  const wrongPointSet = new Set<string>();

  for (const ex of exercises) {
    const userVal = answers[ex.id] ?? "";
    if (isGrammarAnswerCorrect(userVal, ex)) {
      correctCount += 1;
    } else if (ex.grammarPoint) {
      wrongPointSet.add(ex.grammarPoint);
    }
  }

  const percentScore = Math.round((correctCount / total) * 100);
  const tenPointScore = Math.round(((correctCount / total) * 10) * 10) / 10;

  const gradeLabelVi =
    percentScore >= 90
      ? "Xuất sắc — Nắm chắc chuyên đề!"
      : percentScore >= 75
        ? "Khá giỏi — Chỉ cần lưu ý thêm vài bẫy nhỏ!"
        : percentScore >= 50
          ? "Đạt yêu cầu — Hãy xem lại công thức & làm lại câu sai!"
          : "Cần ôn lại — Đọc kỹ mẹo nhớ nhanh và thử lại nhé!";

  return {
    total,
    correctCount,
    percentScore,
    tenPointScore,
    wrongPoints: Array.from(wrongPointSet),
    gradeLabelVi,
  };
}

export function formatCountdownMmSs(remainingSeconds: number): string {
  const safe = Math.max(0, Math.floor(remainingSeconds));
  const mins = Math.floor(safe / 60);
  const secs = safe % 60;
  return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
}

export function summarizeGradeProgress(
  topics: GrammarTopic[],
  progress: GrammarProgressItem[],
  grade: number
): {
  gradeTopicsCount: number;
  completedTopicsCount: number;
  masteredTopicsCount: number;
  avgBestScore: number;
} {
  const forGrade = topics.filter((t) => t.grade === grade);
  const progMap = new Map(progress.map((p) => [p.topicId, p]));
  let completedTopicsCount = 0;
  let masteredTopicsCount = 0;
  let scoreSum = 0;

  for (const t of forGrade) {
    const p = progMap.get(t.id);
    if (p) {
      completedTopicsCount += 1;
      scoreSum += p.bestScore;
      if (p.bestScore >= 80) {
        masteredTopicsCount += 1;
      }
    }
  }

  return {
    gradeTopicsCount: forGrade.length,
    completedTopicsCount,
    masteredTopicsCount,
    avgBestScore:
      completedTopicsCount > 0 ? Math.round(scoreSum / completedTopicsCount) : 0,
  };
}

export function buildOfflineGrammarExplanation(
  topic: GrammarTopic | undefined,
  prompt: string,
  userAnswer: string,
  correctAnswer: string,
  baseExplanationVi: string
): GrammarMistakeExplainResponse {
  const shown = userAnswer.trim() || "(chưa nhập đáp án)";
  return {
    explanationVi: baseExplanationVi
      ? `${baseExplanationVi} (Em đã chọn: "${shown}" → Đáp án đúng: "${correctAnswer}")`
      : `Với câu "${prompt}", đáp án đúng là "${correctAnswer}" thay vì "${shown}".`,
    formulaTipVi:
      topic?.formulaSummary ??
      "Đọc kỹ dấu hiệu thì, chủ ngữ số ít/số nhiều và cấu trúc câu.",
    memoryTrickVi:
      topic?.commonMistakesVi[0] ??
      "Gạch chân từ khóa thời gian và kiểm tra chia động từ theo chủ ngữ.",
    providerUsed: "offline",
  };
}

export function buildGrammarAttemptPayload(
  profileId: string,
  topic: GrammarTopic,
  summary: GrammarScoreSummary,
  durationSeconds: number
): GrammarAttemptInput {
  return {
    profileId,
    topicId: topic.id,
    grade: topic.grade,
    title: topic.titleVi,
    isExam: topic.isExam,
    totalQuestions: summary.total,
    correctCount: summary.correctCount,
    score: summary.percentScore,
    wrongPoints: summary.wrongPoints,
    durationSeconds: Math.max(30, durationSeconds),
  };
}


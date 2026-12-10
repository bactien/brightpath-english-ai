export type SchoolLevel = "cap1" | "cap2" | "cap3";
export type SkillKind = "listening" | "speaking" | "reading" | "writing" | "roleplay";
export type AiProviderKind = "offline" | "gemini" | "openai" | "ollama";
export type TtsProviderKind =
  | "edge_native"
  | "webspeech"
  | "vieneu_local"
  | "vieneu_cloud"
  | "openai";
export type VoiceRole = "kid_friendly" | "teacher" | "academic" | (string & {});
export type DifficultyTier = "basic" | "intermediate" | "advanced";

export interface StudentProfile {
  id: string;
  name: string;
  grade: number;
  schoolLevel: SchoolLevel;
  cefrLevel: string;
  avatar: string;
  xp: number;
  streakDays: number;
  dailyGoalMinutes: number;
  lastStudyDate: string | null;
  createdAt: string;
}

export interface CreateProfileInput {
  name: string;
  grade: number;
  schoolLevel: SchoolLevel;
  cefrLevel: string;
  avatar: string;
  dailyGoalMinutes?: number;
}

export interface AiSettingsPublic {
  provider: AiProviderKind;
  geminiKeyMasked: string;
  hasGeminiKey: boolean;
  geminiModel: string;
  openaiKeyMasked: string;
  hasOpenaiKey: boolean;
  openaiBaseUrl: string;
  openaiModel: string;
  ollamaUrl: string;
  ollamaModel: string;
  defaultAccent: "en-US" | "en-GB";
  defaultSpeed: number;
  hasParentPin: boolean;
  ttsProvider: TtsProviderKind;
  vieneuBaseUrl: string;
  vieneuKeyMasked: string;
  hasVieneuKey: boolean;
  vieneuVoiceEn: string;
  vieneuVoiceVi: string;
  vieneuRepoPath: string;
  ttsProviderEn: TtsProviderKind;
  ttsProviderVi: TtsProviderKind;
  nativeVoiceEn: string;
  autoStartVieneu: boolean;
}

export interface UpdateAiSettingsInput {
  provider: AiProviderKind;
  geminiApiKey?: string;
  geminiModel: string;
  openaiApiKey?: string;
  openaiBaseUrl: string;
  openaiModel: string;
  ollamaUrl: string;
  ollamaModel: string;
  defaultAccent: "en-US" | "en-GB";
  defaultSpeed: number;
  parentPin?: string;
  clearParentPin?: boolean;
  ttsProvider?: TtsProviderKind;
  vieneuBaseUrl?: string;
  vieneuApiKey?: string;
  vieneuVoiceEn?: string;
  vieneuVoiceVi?: string;
  vieneuRepoPath?: string;
  ttsProviderEn?: TtsProviderKind;
  ttsProviderVi?: TtsProviderKind;
  nativeVoiceEn?: string;
  autoStartVieneu?: boolean;
}

export interface VieneuVoiceInfo {
  id: string;
  name: string;
  region: string;
  gender: string;
  description: string;
  featured: boolean;
}

export interface NativeVoiceInfo {
  id: string;
  name: string;
  locale: string;
  accentLabel: string;
  gender: string;
  recommendedLevel: string;
  descriptionVi: string;
  featured: boolean;
}

export interface TtsEngineStatus {
  vieneuRunning: boolean;
  vieneuReady: boolean;
  vieneuRepoFound: boolean;
  nativeEnReady: boolean;
  activeEnProvider: string;
  activeViProvider: string;
  cacheEntries: number;
  cacheSizeMb: number;
}

export interface LessonRecord {
  id: string;
  schoolLevel: SchoolLevel;
  skill: SkillKind;
  title: string;
  titleVi: string;
  cefr: string;
  topic: string;
  durationMinutes: number;
  content: Record<string, unknown>;
  isCustom: boolean;
  grade?: number | null;
  difficultyTier?: DifficultyTier | string;
  unitTag?: string;
  voicePreset?: string | null;
}

export interface PlacementQuestion {
  id: string;
  orderIndex: number;
  targetLevel: SchoolLevel;
  skillTag: string;
  promptEn: string;
  promptVi: string;
  options: string[];
  correctIndex: number;
  explanationVi: string;
}

export interface VocabCard {
  id: string;
  profileId: string;
  word: string;
  phonetic: string;
  meaningVi: string;
  partOfSpeech: string;
  exampleEn: string;
  exampleVi: string;
  schoolLevel: SchoolLevel;
  easeFactor: number;
  intervalDays: number;
  repetitions: number;
  dueAt: string;
  lastReviewedAt: string | null;
  grade?: number | null;
  difficultyTier?: DifficultyTier | string;
  unitTag?: string;
}

export interface AddVocabInput {
  profileId: string;
  word: string;
  phonetic: string;
  meaningVi: string;
  partOfSpeech: string;
  exampleEn: string;
  exampleVi: string;
  schoolLevel: SchoolLevel;
  grade?: number | null;
  difficultyTier?: DifficultyTier | string;
  unitTag?: string;
}

export interface ActivityLog {
  id: string;
  profileId: string;
  skill: string;
  lessonId: string | null;
  title: string;
  score: number;
  xpEarned: number;
  durationSeconds: number;
  createdAt: string;
}

export interface SkillStat {
  skill: string;
  completedCount: number;
  averageScore: number;
}

export interface DailyActivityPoint {
  date: string;
  minutes: number;
  xp: number;
  count: number;
}

export interface LessonProgressItem {
  lessonId: string;
  attempts: number;
  bestScore: number;
  lastCompletedAt: string;
}

export interface ProfileExportBundle {
  version: string;
  exportedAt: string;
  profile: StudentProfile;
  vocabCards: VocabCard[];
  activityLogs: ActivityLog[];
  writingSubmissions: WritingSubmissionRecord[];
  assessmentAttempts?: AssessmentAttemptRecord[];
  mistakeNotes?: MistakeNoteRecord[];
  competencySnapshots?: CompetencySnapshot[];
  grammarAttempts?: GrammarAttemptRecord[];
}

export interface ProgressOverview {
  profile: StudentProfile;
  skillStats: SkillStat[];
  totalVocab: number;
  masteredVocab: number;
  dueVocab: number;
  totalMinutes: number;
  recentLogs: ActivityLog[];
  badges: string[];
  dailyActivity?: DailyActivityPoint[];
}

export interface RoleplayHint {
  en: string;
  vi: string;
}

export interface ChatMessageRecord {
  id: string;
  profileId: string;
  scenarioId: string;
  role: "user" | "assistant";
  contentEn: string;
  contentVi: string | null;
  hints: RoleplayHint[];
  feedbackVi: string | null;
  correctedEn: string | null;
  nativeUpgradeEn: string | null;
  pronunciationNoteVi: string | null;
  completedGoals: number[];
  createdAt: string;
}

export interface RoleplayTurnResponse {
  userTranscript: string;
  replyEn: string;
  replyVi: string;
  hints: RoleplayHint[];
  feedbackVi: string | null;
  correctedEn: string | null;
  nativeUpgradeEn: string | null;
  pronunciationNoteVi: string | null;
  newlyCompletedGoals: number[];
  safetyFlagged: boolean;
  providerUsed: string;
}

export interface UsefulPhraseItem {
  phrase: string;
  phonetic: string;
  meaningVi: string;
  exampleEn: string;
  exampleVi: string;
}

export interface RoleplaySessionSummary {
  overallScore: number;
  fluencyScore: number;
  grammarScore: number;
  goalCompletionPercent: number;
  xpAwarded: number;
  summaryVi: string;
  strengthsVi: string[];
  nextFocusVi: string;
  usefulPhrases: UsefulPhraseItem[];
  providerUsed: string;
}

export interface CreateCustomRoleplayInput {
  schoolLevel: SchoolLevel;
  titleVi: string;
  persona: string;
  settingDesc: string;
}

export interface WritingCorrection {
  original: string;
  corrected: string;
  errorType: string;
  explanationVi: string;
}

export interface WritingCriteria {
  taskResponse: number;
  coherence: number;
  vocabulary: number;
  grammar: number;
}

export interface WritingFeedback {
  overallScore: number;
  criteria: WritingCriteria;
  summaryVi: string;
  corrections: WritingCorrection[];
  paraphrasedVersion: string;
  vocabularyUpgrades: string[];
  providerUsed: string;
}

export interface WritingSubmissionRecord {
  id: string;
  profileId: string;
  lessonId: string;
  promptTitle: string;
  submittedText: string;
  feedback: WritingFeedback;
  createdAt: string;
}

export interface WordPronunciationScore {
  word: string;
  status: "exact" | "close" | "missing";
  tipVi: string | null;
}

export interface PronunciationFeedback {
  accuracyScore: number;
  fluencyScore: number;
  transcript: string;
  wordScores: WordPronunciationScore[];
  vietnameseTips: string[];
  encouragementVi: string;
  providerUsed: string;
}

export interface ReadingWordLookup {
  word: string;
  phonetic: string;
  partOfSpeech: string;
  meaningVi: string;
  explanationVi: string;
  exampleEn: string;
  exampleVi: string;
}

export interface TtsAudioResponse {
  audioBase64: string | null;
  mimeType: string | null;
  fallbackWebSpeech: boolean;
  rate: number;
  accent: string;
  providerUsed: string;
}

export interface BenchmarkQuestion {
  id: string;
  skill: string;
  promptEn: string;
  promptVi: string;
  audioScript: string | null;
  passage: string | null;
  options: string[];
  correctIndex: number;
  explanationVi: string;
}

export interface BenchmarkAssessment {
  id: string;
  schoolLevel: SchoolLevel;
  title: string;
  titleVi: string;
  cefrTarget: string;
  descriptionVi: string;
  durationMinutes: number;
  questions: BenchmarkQuestion[];
}

export interface SubmitAssessmentInput {
  profileId: string;
  assessmentId: string;
  title: string;
  schoolLevel: SchoolLevel;
  totalQuestions: number;
  correctCount: number;
  score: number;
  skillBreakdown: SkillStat[];
  weakSkills: string[];
  summaryVi: string;
  durationSeconds?: number;
}

export interface AssessmentAttemptRecord {
  id: string;
  profileId: string;
  assessmentId: string;
  title: string;
  schoolLevel: SchoolLevel;
  totalQuestions: number;
  correctCount: number;
  score: number;
  skillBreakdown: SkillStat[];
  weakSkills: string[];
  summaryVi: string;
  createdAt: string;
}

export interface DailyQuestItem {
  id: string;
  titleVi: string;
  descriptionVi: string;
  current: number;
  target: number;
  xpReward: number;
  completed: boolean;
  targetTab: string;
}

export interface AchievementBadge {
  id: string;
  icon: string;
  titleVi: string;
  descriptionVi: string;
  category: string;
  unlocked: boolean;
  progress: number;
  target: number;
}

export interface SkillDiagnosticItem {
  skill: string;
  labelVi: string;
  score: number;
  completedCount: number;
  status: "strong" | "steady" | "needs_focus" | string;
  weaknessNoteVi: string;
  recommendedLessonId: string | null;
  recommendedLessonTitle: string | null;
}

export interface MistakeNoteRecord {
  id: string;
  profileId: string;
  sourceSkill: string;
  itemText: string;
  correctionText: string;
  noteVi: string;
  resolved: boolean;
  createdAt: string;
}

export interface AddMistakeNoteInput {
  profileId: string;
  sourceSkill: string;
  itemText: string;
  correctionText: string;
  noteVi: string;
}

export interface CompetencySnapshot {
  id: string;
  profileId: string;
  overallScore: number;
  listeningScore: number;
  speakingScore: number;
  readingScore: number;
  writingScore: number;
  roleplayScore: number;
  vocabScore: number;
  createdAt: string;
}

export interface MascotProfileConfig {
  profileId: string;
  equippedAccessory: string;
  unlockedAccessories: string[];
  themeAccent: string;
}

export interface CompetencyReport {
  profile: StudentProfile;
  overallScore: number;
  estimatedCefr: string;
  weeklyMinutes: number;
  totalLessonsCompleted: number;
  radarAxes: SkillDiagnosticItem[];
  strengthsVi: string[];
  skillGapsVi: string[];
  recentAssessments: AssessmentAttemptRecord[];
  dailyQuests: DailyQuestItem[];
  achievements: AchievementBadge[];
  parentSummaryVi: string;
  snapshots?: CompetencySnapshot[];
  recentMistakes?: MistakeNoteRecord[];
  vietnameseErrorSummary?: string[];
  sevenDayPlanVi?: string[];
}

export type GuidedTutorPhase = "warmup" | "drill" | "dialogue" | "polish";

export interface GuidedTutorStep {
  stepIndex: number;
  phase: GuidedTutorPhase | string;
  titleVi: string;
  teacherPromptEn: string;
  teacherPromptVi: string;
  targetPhraseEn: string;
  targetIpa: string;
  nativeUpgradeEn: string;
  nativeWhyVi: string;
  modelHintEn: string;
}

export interface GuidedTutorTrack {
  id: string;
  schoolLevel: SchoolLevel;
  title: string;
  topicVi: string;
  focusSkillVi: string;
  cefr: string;
  estimatedMinutes: number;
  steps: GuidedTutorStep[];
  grade?: number | null;
  difficultyTier?: DifficultyTier | string;
  unitTag?: string;
  voicePreset?: string | null;
}

export interface StartGuidedTutorInput {
  profileId: string;
  schoolLevel: SchoolLevel;
  trackId?: string;
  customTopic?: string;
  autoPickWeakness?: boolean;
}

export interface GuidedTutorSessionRecord {
  id: string;
  profileId: string;
  trackId: string;
  topicTitle: string;
  schoolLevel: SchoolLevel;
  currentStep: number;
  avgAccuracy: number;
  phrasesMastered: string[];
  status: string;
  createdAt: string;
  completedAt?: string | null;
}

export interface GuidedTutorSessionStartResponse {
  session: GuidedTutorSessionRecord;
  track: GuidedTutorTrack;
  teacherPersonaName: string;
  teacherIntroEn: string;
  teacherIntroVi: string;
  recommendedSpeed: number;
}

export type GuidedTutorWordStatus = "exact" | "close" | "missing" | "stress_issue";

export interface GuidedTutorWordScore {
  word: string;
  status: GuidedTutorWordStatus | string;
  ipa?: string | null;
  tipVi?: string | null;
}

export interface GuidedTutorTurnInput {
  sessionId: string;
  profileId: string;
  schoolLevel: SchoolLevel;
  trackId: string;
  stepIndex: number;
  attemptInStep: number;
  isRespeakMode: boolean;
  expectedPhraseEn: string;
  userMessage: string;
  audioBase64?: string;
  audioMimeType?: string;
}

export interface GuidedTutorTurnResponse {
  transcript: string;
  accuracyScore: number;
  fluencyScore: number;
  wordScores: GuidedTutorWordScore[];
  pronunciationTipsVi: string[];
  correctedEn?: string | null;
  nativeUpgradeEn: string;
  nativeWhyVi: string;
  teacherReplyEn: string;
  teacherReplyVi: string;
  nextTargetPhraseEn?: string | null;
  nextTargetIpa?: string | null;
  shouldRetry: boolean;
  stepCompleted: boolean;
  nextStepIndex: number;
  sessionCompleted: boolean;
  providerUsed: string;
}

export interface CompleteGuidedTutorInput {
  sessionId: string;
  profileId: string;
  avgAccuracy: number;
  phrasesMastered: string[];
  durationSeconds: number;
}

export interface GuidedTutorSummary {
  sessionId: string;
  avgAccuracy: number;
  xpEarned: number;
  phrasesMastered: string[];
  coachSummaryVi: string;
  profile: StudentProfile;
}

export type GrammarExerciseKind = "mcq" | "fill_blank" | "error_spot" | "rewrite";

export interface GrammarExample {
  en: string;
  vi: string;
}

export interface GrammarExercise {
  id: string;
  kind: GrammarExerciseKind | string;
  prompt: string;
  options: string[];
  correctAnswer: string;
  acceptedAnswers: string[];
  wordBank: string[];
  explanationVi: string;
  grammarPoint: string;
}

export interface GrammarTopic {
  id: string;
  grade: number;
  schoolLevel: SchoolLevel;
  title: string;
  titleVi: string;
  isExam: boolean;
  durationMinutes: number;
  formulaSummary: string;
  usageRulesVi: string[];
  signalWords: string[];
  commonMistakesVi: string[];
  examples: GrammarExample[];
  exercises: GrammarExercise[];
}

export interface GrammarAttemptInput {
  profileId: string;
  topicId: string;
  grade: number;
  title: string;
  isExam: boolean;
  totalQuestions: number;
  correctCount: number;
  score: number;
  wrongPoints: string[];
  durationSeconds: number;
}

export interface GrammarAttemptRecord {
  id: string;
  profileId: string;
  topicId: string;
  grade: number;
  title: string;
  isExam: boolean;
  totalQuestions: number;
  correctCount: number;
  score: number;
  wrongPoints: string[];
  createdAt: string;
}

export interface GrammarProgressItem {
  topicId: string;
  grade: number;
  attempts: number;
  bestScore: number;
  lastScore: number;
  lastAttemptAt: string;
}

export interface GrammarMistakeExplainResponse {
  explanationVi: string;
  formulaTipVi: string;
  memoryTrickVi: string;
  providerUsed: string;
}

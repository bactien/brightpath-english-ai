import { invoke } from "@tauri-apps/api/core";
import type {
  AddVocabInput,
  AiSettingsPublic,
  ChatMessageRecord,
  CreateCustomRoleplayInput,
  CreateProfileInput,
  LessonRecord,
  PlacementQuestion,
  ProgressOverview,
  PronunciationFeedback,
  ReadingWordLookup,
  RoleplaySessionSummary,
  RoleplayTurnResponse,
  SchoolLevel,
  SkillKind,
  StudentProfile,
  TtsAudioResponse,
  UpdateAiSettingsInput,
  VieneuVoiceInfo,
  VocabCard,
  VoiceRole,
  WritingFeedback,
  WritingSubmissionRecord,
} from "../types";

export const api = {
  listProfiles: () => invoke<StudentProfile[]>("list_profiles"),

  createProfile: (input: CreateProfileInput) =>
    invoke<StudentProfile>("create_profile", { input }),

  deleteProfile: (profileId: string) =>
    invoke<void>("delete_profile", { profileId }),

  updateProfileLevel: (
    profileId: string,
    schoolLevel: SchoolLevel,
    cefrLevel: string
  ) =>
    invoke<StudentProfile>("update_profile_level", {
      profileId,
      schoolLevel,
      cefrLevel,
    }),

  getProgressOverview: (profileId: string) =>
    invoke<ProgressOverview>("get_progress_overview", { profileId }),

  recordActivity: (input: {
    profileId: string;
    skill: string;
    lessonId?: string;
    title: string;
    score: number;
    xpEarned: number;
    durationSeconds: number;
  }) => invoke<StudentProfile>("record_activity", { input }),

  getAiSettings: () => invoke<AiSettingsPublic>("get_ai_settings"),

  saveAiSettings: (input: UpdateAiSettingsInput) =>
    invoke<AiSettingsPublic>("save_ai_settings", { input }),

  verifyParentPin: (pin: string) =>
    invoke<boolean>("verify_parent_pin", { pin }),

  testAiConnection: () => invoke<string>("test_ai_connection"),

  testTtsConnection: () => invoke<string>("test_tts_connection"),

  listVieneuVoices: () => invoke<VieneuVoiceInfo[]>("list_vieneu_voices"),

  startVieneuServer: (repoPath?: string, baseUrl?: string) =>
    invoke<string>("start_vieneu_server", {
      repoPath: repoPath ?? null,
      baseUrl: baseUrl ?? null,
    }),

  listLessons: (schoolLevel?: SchoolLevel, skill?: SkillKind) =>
    invoke<LessonRecord[]>("list_lessons", {
      schoolLevel: schoolLevel ?? null,
      skill: skill ?? null,
    }),

  listPlacementQuestions: () =>
    invoke<PlacementQuestion[]>("list_placement_questions"),

  generateCustomReadingLesson: (schoolLevel: SchoolLevel, topic: string) =>
    invoke<LessonRecord>("generate_custom_reading_lesson", {
      schoolLevel,
      topic,
    }),

  generateTtsAudio: (
    text: string,
    accent?: string,
    speed?: number,
    voiceRole?: VoiceRole,
    lang?: "en" | "vi"
  ) =>
    invoke<TtsAudioResponse>("generate_tts_audio", {
      text,
      accent: accent ?? null,
      speed: speed ?? null,
      voiceRole: voiceRole ?? null,
      lang: lang ?? null,
    }),

  evaluatePronunciation: (input: {
    schoolLevel: SchoolLevel;
    expectedText: string;
    spokenTranscript?: string;
    audioBase64?: string;
  }) =>
    invoke<PronunciationFeedback>("evaluate_pronunciation", {
      schoolLevel: input.schoolLevel,
      expectedText: input.expectedText,
      spokenTranscript: input.spokenTranscript ?? null,
      audioBase64: input.audioBase64 ?? null,
    }),

  lookupReadingWord: (input: {
    word: string;
    contextSentence: string;
    schoolLevel: SchoolLevel;
    glossaryHint?: ReadingWordLookup;
  }) =>
    invoke<ReadingWordLookup>("lookup_reading_word", {
      word: input.word,
      contextSentence: input.contextSentence,
      schoolLevel: input.schoolLevel,
      glossaryHint: input.glossaryHint ?? null,
    }),

  explainReadingAnswer: (input: {
    schoolLevel: SchoolLevel;
    passage: string;
    question: string;
    chosenOption: string;
    correctOption: string;
    fallbackExplanation: string;
  }) => invoke<string>("explain_reading_answer", input),

  gradeWriting: (input: {
    profileId: string;
    lessonId: string;
    schoolLevel: SchoolLevel;
    promptTitle: string;
    submittedText: string;
  }) => invoke<WritingFeedback>("grade_writing", input),

  listWritingSubmissions: (profileId: string) =>
    invoke<WritingSubmissionRecord[]>("list_writing_submissions", { profileId }),

  listChatMessages: (profileId: string, scenarioId: string) =>
    invoke<ChatMessageRecord[]>("list_chat_messages", {
      profileId,
      scenarioId,
    }),

  sendRoleplayTurn: (input: {
    profileId: string;
    scenarioId: string;
    scenarioTitle: string;
    schoolLevel: SchoolLevel;
    persona?: string;
    goals?: string[];
    completedGoals?: number[];
    userMessage: string;
    audioBase64?: string;
  }) => invoke<RoleplayTurnResponse>("send_roleplay_turn", { input }),

  clearChatHistory: (profileId: string, scenarioId: string) =>
    invoke<void>("clear_chat_history", { profileId, scenarioId }),

  createCustomRoleplayScenario: (input: CreateCustomRoleplayInput) =>
    invoke<LessonRecord>("create_custom_roleplay_scenario", { input }),

  evaluateRoleplaySession: (input: {
    profileId: string;
    scenarioId: string;
    scenarioTitle: string;
    schoolLevel: SchoolLevel;
    goalsCount: number;
    completedGoalsCount: number;
  }) => invoke<RoleplaySessionSummary>("evaluate_roleplay_session", input),

  listVocabCards: (profileId: string, dueOnly: boolean) =>
    invoke<VocabCard[]>("list_vocab_cards", { profileId, dueOnly }),

  addVocabCard: (input: AddVocabInput) =>
    invoke<VocabCard>("add_vocab_card", { input }),

  reviewVocabCard: (cardId: string, ratingScore: number) =>
    invoke<VocabCard>("review_vocab_card", { cardId, ratingScore }),

  deleteVocabCard: (cardId: string) =>
    invoke<void>("delete_vocab_card", { cardId }),
};

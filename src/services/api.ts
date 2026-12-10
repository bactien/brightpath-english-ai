import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./platform";
import { webStorageAdapter } from "./webStorageAdapter";
import type {
  AddMistakeNoteInput,
  AddVocabInput,
  AiSettingsPublic,
  AssessmentAttemptRecord,
  BenchmarkAssessment,
  ChatMessageRecord,
  CompetencyReport,
  CompleteGuidedTutorInput,
  CreateCustomRoleplayInput,
  CreateProfileInput,
  GrammarAttemptInput,
  GrammarAttemptRecord,
  GrammarExercise,
  GrammarMistakeExplainResponse,
  GrammarProgressItem,
  GrammarTopic,
  GuidedTutorSessionRecord,
  GuidedTutorSessionStartResponse,
  GuidedTutorSummary,
  GuidedTutorTrack,
  GuidedTutorTurnInput,
  GuidedTutorTurnResponse,
  LessonProgressItem,
  LessonRecord,
  MascotProfileConfig,
  MistakeNoteRecord,
  NativeVoiceInfo,
  PlacementQuestion,
  ProfileExportBundle,
  ProgressOverview,
  PronunciationFeedback,
  ReadingWordLookup,
  RoleplaySessionSummary,
  RoleplayTurnResponse,
  SchoolLevel,
  SkillKind,
  StartGuidedTutorInput,
  StudentProfile,
  SubmitAssessmentInput,
  TtsAudioResponse,
  TtsEngineStatus,
  UpdateAiSettingsInput,
  VieneuVoiceInfo,
  VocabCard,
  VoiceRole,
  WritingFeedback,
  WritingSubmissionRecord,
} from "../types";

export const api = {
  listProfiles: () =>
    isTauriRuntime()
      ? invoke<StudentProfile[]>("list_profiles")
      : webStorageAdapter.listProfiles(),

  createProfile: (input: CreateProfileInput) =>
    isTauriRuntime()
      ? invoke<StudentProfile>("create_profile", { input })
      : webStorageAdapter.createProfile(input),

  deleteProfile: (profileId: string) =>
    isTauriRuntime()
      ? invoke<void>("delete_profile", { profileId })
      : webStorageAdapter.deleteProfile(profileId),

  updateProfileLevel: (
    profileId: string,
    schoolLevel: SchoolLevel,
    cefrLevel: string
  ) =>
    isTauriRuntime()
      ? invoke<StudentProfile>("update_profile_level", {
          profileId,
          schoolLevel,
          cefrLevel,
        })
      : webStorageAdapter.updateProfileLevel(profileId, schoolLevel, cefrLevel),

  getProgressOverview: (profileId: string) =>
    isTauriRuntime()
      ? invoke<ProgressOverview>("get_progress_overview", { profileId })
      : webStorageAdapter.getProgressOverview(profileId),

  recordActivity: (input: {
    profileId: string;
    skill: string;
    lessonId?: string;
    title: string;
    score: number;
    xpEarned: number;
    durationSeconds: number;
  }) =>
    isTauriRuntime()
      ? invoke<StudentProfile>("record_activity", { input })
      : webStorageAdapter.recordActivity(input),

  listLessonProgress: (profileId: string) =>
    isTauriRuntime()
      ? invoke<LessonProgressItem[]>("list_lesson_progress", { profileId })
      : webStorageAdapter.listLessonProgress(profileId),

  getAiSettings: () =>
    isTauriRuntime()
      ? invoke<AiSettingsPublic>("get_ai_settings")
      : webStorageAdapter.getAiSettings(),

  saveAiSettings: (input: UpdateAiSettingsInput) =>
    isTauriRuntime()
      ? invoke<AiSettingsPublic>("save_ai_settings", { input })
      : webStorageAdapter.saveAiSettings(input),

  verifyParentPin: (pin: string) =>
    isTauriRuntime()
      ? invoke<boolean>("verify_parent_pin", { pin })
      : webStorageAdapter.verifyParentPin(pin),

  testAiConnection: () =>
    isTauriRuntime()
      ? invoke<string>("test_ai_connection")
      : webStorageAdapter.testAiConnection(),

  testTtsConnection: () =>
    isTauriRuntime()
      ? invoke<string>("test_tts_connection")
      : webStorageAdapter.testTtsConnection(),

  listVieneuVoices: () =>
    isTauriRuntime()
      ? invoke<VieneuVoiceInfo[]>("list_vieneu_voices")
      : webStorageAdapter.listVieneuVoices(),

  listNativeEnglishVoices: () =>
    isTauriRuntime()
      ? invoke<NativeVoiceInfo[]>("list_native_english_voices")
      : webStorageAdapter.listNativeEnglishVoices(),

  getTtsEngineStatus: () =>
    isTauriRuntime()
      ? invoke<TtsEngineStatus>("get_tts_engine_status")
      : webStorageAdapter.getTtsEngineStatus(),

  clearTtsCache: () =>
    isTauriRuntime()
      ? invoke<number>("clear_tts_cache")
      : webStorageAdapter.clearTtsCache(),

  startVieneuServer: (repoPath?: string, baseUrl?: string) =>
    isTauriRuntime()
      ? invoke<string>("start_vieneu_server", {
          repoPath: repoPath ?? null,
          baseUrl: baseUrl ?? null,
        })
      : webStorageAdapter.startVieneuServer(),

  listLessons: (schoolLevel?: SchoolLevel, skill?: SkillKind) =>
    isTauriRuntime()
      ? invoke<LessonRecord[]>("list_lessons", {
          schoolLevel: schoolLevel ?? null,
          skill: skill ?? null,
        })
      : webStorageAdapter.listLessons(schoolLevel, skill),

  listPlacementQuestions: () =>
    isTauriRuntime()
      ? invoke<PlacementQuestion[]>("list_placement_questions")
      : webStorageAdapter.listPlacementQuestions(),

  generateCustomReadingLesson: (schoolLevel: SchoolLevel, topic: string) =>
    isTauriRuntime()
      ? invoke<LessonRecord>("generate_custom_reading_lesson", {
          schoolLevel,
          topic,
        })
      : webStorageAdapter.generateCustomReadingLesson(schoolLevel, topic),

  generateTtsAudio: (
    text: string,
    accent?: string,
    speed?: number,
    voiceRole?: VoiceRole,
    lang?: "en" | "vi"
  ) =>
    isTauriRuntime()
      ? invoke<TtsAudioResponse>("generate_tts_audio", {
          text,
          accent: accent ?? null,
          speed: speed ?? null,
          voiceRole: voiceRole ?? null,
          lang: lang ?? null,
        })
      : webStorageAdapter.generateTtsAudio(text, accent, speed, voiceRole, lang),

  evaluatePronunciation: (input: {
    schoolLevel: SchoolLevel;
    expectedText: string;
    spokenTranscript?: string;
    audioBase64?: string;
  }) =>
    isTauriRuntime()
      ? invoke<PronunciationFeedback>("evaluate_pronunciation", {
          schoolLevel: input.schoolLevel,
          expectedText: input.expectedText,
          spokenTranscript: input.spokenTranscript ?? null,
          audioBase64: input.audioBase64 ?? null,
        })
      : webStorageAdapter.evaluatePronunciation(input),

  lookupReadingWord: (input: {
    word: string;
    contextSentence: string;
    schoolLevel: SchoolLevel;
    glossaryHint?: ReadingWordLookup;
  }) =>
    isTauriRuntime()
      ? invoke<ReadingWordLookup>("lookup_reading_word", {
          word: input.word,
          contextSentence: input.contextSentence,
          schoolLevel: input.schoolLevel,
          glossaryHint: input.glossaryHint ?? null,
        })
      : webStorageAdapter.lookupReadingWord(input),

  explainReadingAnswer: (input: {
    schoolLevel: SchoolLevel;
    passage: string;
    question: string;
    chosenOption: string;
    correctOption: string;
    fallbackExplanation: string;
  }) =>
    isTauriRuntime()
      ? invoke<string>("explain_reading_answer", input)
      : webStorageAdapter.explainReadingAnswer(input),

  gradeWriting: (input: {
    profileId: string;
    lessonId: string;
    schoolLevel: SchoolLevel;
    promptTitle: string;
    submittedText: string;
  }) =>
    isTauriRuntime()
      ? invoke<WritingFeedback>("grade_writing", input)
      : webStorageAdapter.gradeWriting(input),

  listWritingSubmissions: (profileId: string) =>
    isTauriRuntime()
      ? invoke<WritingSubmissionRecord[]>("list_writing_submissions", { profileId })
      : webStorageAdapter.listWritingSubmissions(profileId),

  listChatMessages: (profileId: string, scenarioId: string) =>
    isTauriRuntime()
      ? invoke<ChatMessageRecord[]>("list_chat_messages", {
          profileId,
          scenarioId,
        })
      : webStorageAdapter.listChatMessages(profileId, scenarioId),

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
  }) =>
    isTauriRuntime()
      ? invoke<RoleplayTurnResponse>("send_roleplay_turn", { input })
      : webStorageAdapter.sendRoleplayTurn(input),

  clearChatHistory: (profileId: string, scenarioId: string) =>
    isTauriRuntime()
      ? invoke<void>("clear_chat_history", { profileId, scenarioId })
      : webStorageAdapter.clearChatHistory(profileId, scenarioId),

  createCustomRoleplayScenario: (input: CreateCustomRoleplayInput) =>
    isTauriRuntime()
      ? invoke<LessonRecord>("create_custom_roleplay_scenario", { input })
      : webStorageAdapter.createCustomRoleplayScenario(input),

  evaluateRoleplaySession: (input: {
    profileId: string;
    scenarioId: string;
    scenarioTitle: string;
    schoolLevel: SchoolLevel;
    goalsCount: number;
    completedGoalsCount: number;
  }) =>
    isTauriRuntime()
      ? invoke<RoleplaySessionSummary>("evaluate_roleplay_session", input)
      : webStorageAdapter.evaluateRoleplaySession(input),

  listVocabCards: (profileId: string, dueOnly: boolean) =>
    isTauriRuntime()
      ? invoke<VocabCard[]>("list_vocab_cards", { profileId, dueOnly })
      : webStorageAdapter.listVocabCards(profileId, dueOnly),

  addVocabCard: (input: AddVocabInput) =>
    isTauriRuntime()
      ? invoke<VocabCard>("add_vocab_card", { input })
      : webStorageAdapter.addVocabCard(input),

  reviewVocabCard: (cardId: string, ratingScore: number) =>
    isTauriRuntime()
      ? invoke<VocabCard>("review_vocab_card", { cardId, ratingScore })
      : webStorageAdapter.reviewVocabCard(cardId, ratingScore),

  deleteVocabCard: (cardId: string) =>
    isTauriRuntime()
      ? invoke<void>("delete_vocab_card", { cardId })
      : webStorageAdapter.deleteVocabCard(cardId),

  exportProfileBundle: (profileId: string) =>
    isTauriRuntime()
      ? invoke<ProfileExportBundle>("export_profile_bundle", { profileId })
      : webStorageAdapter.exportProfileBundle(profileId),

  importProfileBundle: (bundleJson: string) =>
    isTauriRuntime()
      ? invoke<StudentProfile>("import_profile_bundle", { bundleJson })
      : webStorageAdapter.importProfileBundle(bundleJson),

  listBenchmarkAssessments: () =>
    isTauriRuntime()
      ? invoke<BenchmarkAssessment[]>("list_benchmark_assessments")
      : webStorageAdapter.listBenchmarkAssessments(),

  submitAssessment: (input: SubmitAssessmentInput) =>
    isTauriRuntime()
      ? invoke<AssessmentAttemptRecord>("submit_assessment", { input })
      : webStorageAdapter.submitAssessment(input),

  listAssessmentAttempts: (profileId: string) =>
    isTauriRuntime()
      ? invoke<AssessmentAttemptRecord[]>("list_assessment_attempts", { profileId })
      : webStorageAdapter.listAssessmentAttempts(profileId),

  getCompetencyReport: (profileId: string) =>
    isTauriRuntime()
      ? invoke<CompetencyReport>("get_competency_report", { profileId })
      : webStorageAdapter.getCompetencyReport(profileId),

  addMistakeNote: (input: AddMistakeNoteInput) =>
    isTauriRuntime()
      ? invoke<MistakeNoteRecord>("add_mistake_note", { input })
      : webStorageAdapter.addMistakeNote(input),

  listMistakeNotes: (profileId: string, includeResolved = false) =>
    isTauriRuntime()
      ? invoke<MistakeNoteRecord[]>("list_mistake_notes", { profileId, includeResolved })
      : webStorageAdapter.listMistakeNotes(profileId, includeResolved),

  resolveMistakeNote: (noteId: string) =>
    isTauriRuntime()
      ? invoke<void>("resolve_mistake_note", { noteId })
      : webStorageAdapter.resolveMistakeNote(noteId),

  getMascotConfig: (profileId: string) =>
    isTauriRuntime()
      ? invoke<MascotProfileConfig>("get_mascot_config", { profileId })
      : webStorageAdapter.getMascotConfig(profileId),

  saveMascotConfig: (config: MascotProfileConfig) =>
    isTauriRuntime()
      ? invoke<MascotProfileConfig>("save_mascot_config", { config })
      : webStorageAdapter.saveMascotConfig(config),

  listGuidedTutorTracks: (schoolLevel: SchoolLevel) =>
    isTauriRuntime()
      ? invoke<GuidedTutorTrack[]>("list_guided_tutor_tracks", { schoolLevel })
      : webStorageAdapter.listGuidedTutorTracks(schoolLevel),

  startGuidedTutorSession: (input: StartGuidedTutorInput) =>
    isTauriRuntime()
      ? invoke<GuidedTutorSessionStartResponse>("start_guided_tutor_session", { input })
      : webStorageAdapter.startGuidedTutorSession(input),

  submitGuidedTutorTurn: (input: GuidedTutorTurnInput) =>
    isTauriRuntime()
      ? invoke<GuidedTutorTurnResponse>("submit_guided_tutor_turn", { input })
      : webStorageAdapter.submitGuidedTutorTurn(input),

  completeGuidedTutorSession: (input: CompleteGuidedTutorInput) =>
    isTauriRuntime()
      ? invoke<GuidedTutorSummary>("complete_guided_tutor_session", { input })
      : webStorageAdapter.completeGuidedTutorSession(input),

  listGuidedTutorSessions: (profileId: string) =>
    isTauriRuntime()
      ? invoke<GuidedTutorSessionRecord[]>("list_guided_tutor_sessions", { profileId })
      : webStorageAdapter.listGuidedTutorSessions(profileId),

  listGrammarTopics: (grade?: number) =>
    isTauriRuntime()
      ? invoke<GrammarTopic[]>("list_grammar_topics", { grade: grade ?? null })
      : webStorageAdapter.listGrammarTopics(grade),

  submitGrammarAttempt: (input: GrammarAttemptInput) =>
    isTauriRuntime()
      ? invoke<GrammarAttemptRecord>("submit_grammar_attempt", { input })
      : webStorageAdapter.submitGrammarAttempt(input),

  listGrammarProgress: (profileId: string) =>
    isTauriRuntime()
      ? invoke<GrammarProgressItem[]>("list_grammar_progress", { profileId })
      : webStorageAdapter.listGrammarProgress(profileId),

  explainGrammarMistake: (input: {
    schoolLevel: SchoolLevel;
    topicId: string;
    prompt: string;
    userAnswer: string;
    correctAnswer: string;
    baseExplanationVi: string;
  }) =>
    isTauriRuntime()
      ? invoke<GrammarMistakeExplainResponse>("explain_grammar_mistake", input)
      : webStorageAdapter.explainGrammarMistake(input),

  generateCustomGrammarDrill: (grade: number, focusTopic: string) =>
    isTauriRuntime()
      ? invoke<GrammarExercise[]>("generate_custom_grammar_drill", { grade, focusTopic })
      : webStorageAdapter.generateCustomGrammarDrill(grade, focusTopic),

  listGradeVocabPack: (grade: number) =>
    isTauriRuntime()
      ? invoke<AddVocabInput[]>("list_grade_vocab_pack", { grade })
      : webStorageAdapter.listGradeVocabPack(grade),

  seedGradeVocabToProfile: (profileId: string, grade: number) =>
    isTauriRuntime()
      ? invoke<VocabCard[]>("seed_grade_vocab_to_profile", { profileId, grade })
      : webStorageAdapter.seedGradeVocabToProfile(profileId, grade),
};

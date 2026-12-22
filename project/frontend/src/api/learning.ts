import type { PaginationParams, PaginationMeta } from './contracts'
import { get_auth_client } from '../services/_token_service'

export type ModulePreview = {
    deck_id: number
    deck_title: string
    meaning_count: number
    iterations: number
    avg_time_sec: number
    max_answer_seconds: number
    pass_threshold: number
    estimated_seconds: number
    lesson_sizes: number[]
    exam_size: number
}

export type StartedModule = ModulePreview & { module_id: number }

export type LearnerLessonSummary = {
    lesson_id: number
    position: number
    task_count: number
    completed: boolean
    is_available: boolean
}

export type ModuleProgress = {
    module_id: number
    title: string
    lesson_count: number
    completed_lessons: number
    next_position: number | null
}
export type LearnerModule = {
    lessons_meta: PaginationMeta
    next_lesson: LearnerLessonSummary | null
    completed_lessons: number
    module_id: number
    title: string
    lessons: LearnerLessonSummary[]
}

export type ExerciseType =
    | 'write_target_to_source'
    | 'write_source_to_target'
    | 'choice_target_to_source'
    | 'choice_source_to_target'
    | 'listen_source'
    | 'listen_target'

export type LearnerChoice = { id: number; text: string }

export type LearnerTask = {
    position: number
    block_id: number
    exercise_type: ExerciseType
    prompt: string
    audio_text: string | null
    choices: LearnerChoice[]
}

export type LearnerLesson = {
    module_id: number
    module_title: string
    source_code: string
    target_code: string
    lesson_id: number
    position: number
    lesson_count: number
    completed: boolean
    answered_positions: number[]
    tasks: LearnerTask[]
}

export type LessonPreview = {
    words_meta: PaginationMeta
    module_id: number
    module_title: string
    lesson_id: number
    position: number
    lesson_count: number
    source_code: string
    target_code: string
    words: { term: string; translation: string }[]
}

export type LearningHistory = {
    sessions_meta: PaginationMeta
    exam_attempts_meta: PaginationMeta
    module_id: number
    sessions: {
        session_id: number
        lesson_position: number
        started_at: string
        finished_at: string | null
        answers: {
            sequence_no: number
            term: string
            response_text: string | null
            correct_answer: string
            is_correct: boolean
            elapsed_sec: number
            quality: number
            weight_used: number
        }[]
    }[]
    exam_attempts: {
        started_at: string
        finished_at: string
        result: ExamFinished
    }[]
}

export type ExamTask = {
    position: number
    block_id: number
    prompt: string
    correct_answer: string
}

export type ExamFinished = {
    session_id: number
    score: number
    passed: boolean
    pass_threshold: number
    correct: number
    total: number
    due_date: string | null
    answers: {
        sequence_no: number
        term: string
        response_text: string
        correct_answer: string
        is_correct: boolean
        elapsed_sec: number
        quality: number
    }[]
}

export type ExamAttempt = {
    session_id: number
    tasks: ExamTask[]
    answered_positions: number[]
}

export type ExamState = {
    module_id: number
    module_title: string
    pass_threshold: number
    lesson_count: number
    completed_lesson_count: number
    can_start: boolean
    is_passed: boolean
    attempt: ExamAttempt | null
    latest_result: ExamFinished | null
}

export type ExamAnswerOutcome = {
    correct_answer: string
    is_correct: boolean
    elapsed_sec: number
    quality: number
    newly_finished: boolean
    result: ExamFinished | null
}

export type ReviewQueueItem = {
    block_id: number
    prompt: string
    source_code: string
    target_code: string
    state: 'FREE' | 'MATURE'
    interval_days: number
    due_date: string
}

export type ReviewAnswerOutcome = {
    block_id: number
    prompt: string
    response_text: string
    correct_answer: string
    is_correct: boolean
    quality: number
    old_interval_days: number
    new_interval_days: number
    due_date: string
    state: 'FREE' | 'MATURE'
}

export type LearnerTaskAnswer = {
    correct_answer: string
    is_correct: boolean
    elapsed_sec?: number
    quality?: number
    weight_used?: number
    progress_state: 'NEW' | 'LEARNING' | 'READY' | 'FREE' | 'MATURE'
}

export async function preview(deck_id: number, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.get<ModulePreview>('/learning/modules/preview', {
        params: { deck_id },
        signal,
    })
}

export async function start(deck_id: number) {
    const client = await get_auth_client()
    return client.post<StartedModule>('/learning/modules', { deck_id })
}

export async function module(module_id: number, page: number, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.get<LearnerModule>(`/learning/modules/${module_id}`, { params: { page }, signal })
}

export async function modules(params: PaginationParams, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.getPage<ModuleProgress>('/learning/modules', params, signal)
}

export async function lesson(lesson_id: number, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.get<LearnerLesson>(`/learning/lessons/${lesson_id}`, { signal })
}

export async function lessonPreview(lesson_id: number, page: number, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.get<LessonPreview>(`/learning/lessons/${lesson_id}/preview`, {
        params: { page },
        signal,
    })
}

export async function history(
    module_id: number,
    params: { sessions_page: number; exam_attempts_page: number },
    signal?: AbortSignal,
) {
    const client = await get_auth_client()
    return client.get<LearningHistory>(`/learning/modules/${module_id}/history`, { params, signal })
}

export async function examState(module_id: number, signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.get<ExamState>(`/learning/modules/${module_id}/exam`, { signal })
}

export async function startExam(module_id: number) {
    const client = await get_auth_client()
    return client.post<ExamAttempt>(`/learning/modules/${module_id}/exam/start`, {})
}

export async function answerExam(
    module_id: number,
    position: number,
    response_text: string,
    elapsed_sec: number,
) {
    const client = await get_auth_client()
    return client.post<ExamAnswerOutcome>(
        `/learning/modules/${module_id}/exam/tasks/${position}/answer`,
        { response_text, elapsed_sec },
    )
}

export async function reviewQueue(signal?: AbortSignal) {
    const client = await get_auth_client()
    return client.getPage<ReviewQueueItem>('/learning/review', { page: 1, per_page: 1 }, signal)
}

export async function answerReview(block_id: number, response_text: string, elapsed_sec: number) {
    const client = await get_auth_client()
    return client.post<ReviewAnswerOutcome>(`/learning/review/${block_id}/answer`, {
        response_text,
        elapsed_sec,
    })
}

export async function answer(
    lesson_id: number,
    position: number,
    response_text: string,
    elapsed_sec: number,
    isAdmin: boolean,
    choice_id?: number,
) {
    const path = isAdmin
        ? `/admin/learning/lessons/${lesson_id}/tasks/${position}/answer`
        : `/learning/lessons/${lesson_id}/tasks/${position}/answer`
    const client = await get_auth_client()
    return client.post<LearnerTaskAnswer>(path, { response_text, choice_id, elapsed_sec })
}

export type LessonResult = { correct: number; incorrect: number }

export async function completeLesson(lessonId: number) {
    const client = await get_auth_client()
    return client.post<LessonResult>(`/learning/lessons/${lessonId}/complete?include_result=true`)
}

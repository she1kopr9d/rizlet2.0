export type { Deck } from '../decks/types'

export {
    answer,
    answerExam,
    answerReview,
    completeLesson,
    examState,
    history,
    lesson,
    lessonPreview,
    module,
    modules,
    preview,
    reviewQueue,
    start,
    startExam,
    type ExamAnswerOutcome,
    type ExamAttempt,
    type ExamFinished,
    type LearnerLesson,
    type LearnerModule,
    type LearnerTask,
    type LearnerTaskAnswer,
    type LessonResult,
    type ModulePreview,
    type ReviewAnswerOutcome,
    type ReviewQueueItem,
} from '../../api/learning'
export { TimedTask } from './TimedTask'

import { listMine } from '../decks/deck-service'

export function listDecks(signal?: AbortSignal) {
    return listMine({ page: 1, per_page: 100 }, signal)
}

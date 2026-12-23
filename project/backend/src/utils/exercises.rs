use crate::models::learning::{ExerciseType, LearnerChoice, LearnerTask, VerificationStrategy};

#[derive(Clone, Copy)]
enum Side {
    Term,
    Translation,
}

trait ExerciseFamily {
    fn question(&self, side: Side) -> ExerciseType;
    fn verifier(&self) -> VerificationStrategy;
    fn create(&self, side: Side) -> ExerciseDefinition {
        ExerciseDefinition {
            exercise_type: self.question(side),
            verification: self.verifier(),
        }
    }
}

struct Written;
struct MultipleChoice;
struct Listening;

impl ExerciseFamily for Written {
    fn question(&self, side: Side) -> ExerciseType {
        match side {
            Side::Term => ExerciseType::WriteTerm,
            Side::Translation => ExerciseType::WriteTranslation,
        }
    }
    fn verifier(&self) -> VerificationStrategy {
        VerificationStrategy::NormalizedText
    }
}

impl ExerciseFamily for MultipleChoice {
    fn question(&self, side: Side) -> ExerciseType {
        match side {
            Side::Term => ExerciseType::ChooseTerm,
            Side::Translation => ExerciseType::ChooseTranslation,
        }
    }
    fn verifier(&self) -> VerificationStrategy {
        VerificationStrategy::ChoiceId
    }
}

impl ExerciseFamily for Listening {
    fn question(&self, side: Side) -> ExerciseType {
        match side {
            Side::Term => ExerciseType::ListenTerm,
            Side::Translation => ExerciseType::ListenTranslation,
        }
    }
    fn verifier(&self) -> VerificationStrategy {
        VerificationStrategy::NormalizedText
    }
}

pub struct ExerciseDefinition {
    pub exercise_type: ExerciseType,
    pub verification: VerificationStrategy,
}

pub struct ExerciseFactory;
impl ExerciseFactory {
    pub fn create(
        position: u32,
        term_code: &str,
        translation_code: &str,
        legacy: bool,
    ) -> ExerciseDefinition {
        let (first, second) = if !legacy || term_code.eq_ignore_ascii_case("en") {
            (Side::Term, Side::Translation)
        } else {
            (Side::Translation, Side::Term)
        };
        let (factory, side): (&dyn ExerciseFamily, Side) = match position.saturating_sub(1) % 5 {
            0 => (&Written, first),
            1 => (&Written, second),
            2 => (&MultipleChoice, first),
            3 => (&MultipleChoice, second),
            4 if !legacy => (&Listening, Side::Term),
            4 if translation_code.eq_ignore_ascii_case("ru") => (&Written, Side::Translation),
            _ => (&Listening, Side::Translation),
        };
        factory.create(side)
    }
}

impl ExerciseDefinition {
    pub fn with_available_choices(self, count: usize) -> Self {
        if count >= 4 {
            return self;
        }
        match self.exercise_type {
            ExerciseType::ChooseTerm => Written.create(Side::Term),
            ExerciseType::ChooseTranslation => Written.create(Side::Translation),
            _ => self,
        }
    }

    pub fn task(
        self,
        position: u32,
        block_id: u64,
        term: String,
        translation: String,
        mut choices: Vec<LearnerChoice>,
    ) -> LearnerTask {
        use ExerciseType::*;
        if self.verification != VerificationStrategy::ChoiceId {
            choices.clear();
        }
        let (prompt, audio_text) = match self.exercise_type {
            WriteTerm | ChooseTerm => (translation, None),
            WriteTranslation | ChooseTranslation => (term, None),
            ListenTranslation => (String::new(), Some(translation)),
            ListenTerm => (String::new(), Some(term)),
        };
        LearnerTask {
            position,
            block_id,
            exercise_type: self.exercise_type.as_str().into(),
            prompt,
            audio_text,
            choices,
        }
    }
}

impl ExerciseType {
    pub fn weight(self) -> f64 {
        match self {
            Self::ChooseTerm | Self::ChooseTranslation => 0.75,
            Self::ListenTerm | Self::ListenTranslation => 1.25,
            _ => 1.0,
        }
    }
}

pub struct CheckedAnswer {
    pub text: String,
    pub is_correct: bool,
}

impl VerificationStrategy {
    pub fn check(
        self,
        text: String,
        choice_id: Option<u64>,
        choices: &[LearnerChoice],
        correct_id: u64,
        correct: &str,
    ) -> Result<CheckedAnswer, &'static str> {
        match self {
            Self::ChoiceId => {
                let selected = choices
                    .iter()
                    .find(|choice| Some(choice.id) == choice_id)
                    .ok_or("Выберите один из предложенных вариантов")?;
                Ok(CheckedAnswer {
                    text: selected.text.clone(),
                    is_correct: selected.id == correct_id,
                })
            }
            Self::NormalizedText => {
                if choice_id.is_some() {
                    return Err("Для этого задания введите ответ текстом");
                }
                Ok(CheckedAnswer {
                    is_correct: answers_match(&text, correct, true),
                    text,
                })
            }
        }
    }
}

fn normalize_answer(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|character| character.is_alphanumeric())
        .collect()
}

pub(crate) fn answers_match(response: &str, correct: &str, allow_small_typo: bool) -> bool {
    if !allow_small_typo {
        return ExactText.matches(response, correct);
    }
    let response = normalize_answer(response);
    if response.is_empty() {
        return false;
    }

    // Разделяем только эталон до удаления пунктуации. Полный ответ тоже допустим.
    let matcher = TypoTolerance(ExactText);
    let matches = |value: &str| {
        let expected = normalize_answer(value);
        !expected.is_empty() && matcher.matches(&response, &expected)
    };
    matches(correct) || (correct.contains(';') && correct.split(';').any(matches))
}

trait TextMatcher {
    fn matches(&self, response: &str, correct: &str) -> bool;
}

struct ExactText;
impl TextMatcher for ExactText {
    fn matches(&self, response: &str, correct: &str) -> bool {
        response == correct
    }
}

struct TypoTolerance<M>(M);
impl<M: TextMatcher> TextMatcher for TypoTolerance<M> {
    fn matches(&self, response: &str, correct: &str) -> bool {
        if self.0.matches(response, correct) {
            return true;
        }
        let left: Vec<char> = response.chars().collect();
        let right: Vec<char> = correct.chars().collect();
        let longest = left.len().max(right.len());
        let limit = if longest >= 12 {
            2
        } else if longest >= 4 {
            1
        } else {
            0
        };
        if limit == 0 || left.len().abs_diff(right.len()) > limit {
            return false;
        }
        let mut previous: Vec<usize> = (0..=right.len()).collect();
        for (left_index, left_character) in left.iter().enumerate() {
            let mut current = vec![left_index + 1; right.len() + 1];
            for (right_index, right_character) in right.iter().enumerate() {
                current[right_index + 1] = (previous[right_index + 1] + 1)
                    .min(current[right_index] + 1)
                    .min(previous[right_index] + usize::from(left_character != right_character));
            }
            if current.iter().min().copied().unwrap_or(limit + 1) > limit {
                return false;
            }
            previous = current;
        }
        previous[right.len()] <= limit
    }
}

#[cfg(test)]
mod answer_tests {
    use super::answers_match;

    #[test]
    fn accepts_individual_translations_and_the_complete_answer() {
        let translations = "любить; нравится";
        for answer in ["любить", "Нравится!", translations, "любить;нравится"]
        {
            assert!(answers_match(answer, translations, true), "{answer}");
        }
        assert!(answers_match("нравится", "любить;нравится", true));
        assert!(answers_match(
            "быть по душе",
            "любить; быть по душе; нравиться",
            true
        ));
        assert!(!answers_match("ненавидеть", translations, true));
        assert!(!answers_match(
            "любить; ошибочный ответ",
            translations,
            true
        ));
        assert!(!answers_match("; ", "любить; ; нравится", true));
        assert!(!answers_match("любить", translations, false));
    }

    #[test]
    fn text_strategy_normalizes_case_and_punctuation_with_small_typo_support() {
        assert!(answers_match("Mela!", "mela", true));
        assert!(answers_match("mel", "mela", true));
        assert!(!answers_match("pera", "mela", true));
        assert!(!answers_match("mela", "pera", false));
    }
}

pub fn choices_for(pool: &[(u64, String)], correct_id: u64) -> Vec<LearnerChoice> {
    let Some((_, correct)) = pool.iter().find(|(id, _)| *id == correct_id) else {
        return Vec::new();
    };
    let mut choices = vec![LearnerChoice {
        id: correct_id,
        text: correct.clone(),
    }];
    if pool.is_empty() {
        return choices;
    }
    let start = correct_id as usize % pool.len();
    for offset in 0..pool.len() {
        let (candidate_id, candidate) = &pool[(start + offset) % pool.len()];
        if !candidate.eq_ignore_ascii_case(correct)
            && !choices
                .iter()
                .any(|choice| choice.text.eq_ignore_ascii_case(candidate))
        {
            choices.push(LearnerChoice {
                id: *candidate_id,
                text: candidate.clone(),
            });
            if choices.len() == 4 {
                break;
            }
        }
    }
    let correct_index = correct_id as usize % choices.len();
    choices.rotate_right(correct_index);
    choices
}

#[cfg(test)]
mod choice_tests {
    use super::choices_for;

    #[test]
    fn choices_keep_ids_and_remove_duplicate_text() {
        let pool = vec![
            (10, "mela".to_owned()),
            (11, "pera".to_owned()),
            (12, "MELA".to_owned()),
            (13, "uva".to_owned()),
            (14, "limone".to_owned()),
        ];
        let choices = choices_for(&pool, 10);
        assert_eq!(choices.len(), 4);
        assert!(choices.iter().any(|choice| choice.id == 10));
        assert_eq!(
            choices
                .iter()
                .filter(|choice| choice.text.eq_ignore_ascii_case("mela"))
                .count(),
            1
        );
        assert!(
            choices
                .iter()
                .all(|choice| pool.iter().any(|(id, _)| *id == choice.id))
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{ExerciseType, VerificationStrategy};
    use crate::utils::exercises::ExerciseFactory;

    #[test]
    fn exercise_factory_pairs_choice_views_with_id_verification() {
        let definition = ExerciseFactory::create(3, "it", "ru", false);
        assert_eq!(definition.exercise_type, ExerciseType::ChooseTerm);
        assert_eq!(definition.verification, VerificationStrategy::ChoiceId);
        let fallback = definition.with_available_choices(3);
        assert_eq!(fallback.exercise_type, ExerciseType::WriteTerm);
        assert_eq!(fallback.verification, VerificationStrategy::NormalizedText);
    }

    #[test]
    fn new_lessons_prompt_for_the_term_first_and_listen_to_it() {
        for (term_code, translation_code) in [("it", "ru"), ("ru", "it"), ("en", "ru")] {
            let modes = (1..=6)
                .map(|position| {
                    ExerciseFactory::create(position, term_code, translation_code, false)
                        .exercise_type
                })
                .collect::<Vec<_>>();
            assert_eq!(
                modes,
                [
                    ExerciseType::WriteTerm,
                    ExerciseType::WriteTranslation,
                    ExerciseType::ChooseTerm,
                    ExerciseType::ChooseTranslation,
                    ExerciseType::ListenTerm,
                    ExerciseType::WriteTerm,
                ]
            );
        }
        assert_eq!(
            ExerciseType::WriteTerm.correct_answer("mela", "яблоко"),
            "mela"
        );
        assert_eq!(
            ExerciseType::ListenTerm.correct_answer("mela", "яблоко"),
            "mela"
        );
    }

    #[test]
    fn old_sessions_keep_the_modes_used_to_record_their_answers() {
        assert_eq!(
            ExerciseFactory::create(1, "it", "ru", true).exercise_type,
            ExerciseType::WriteTranslation
        );
        assert_eq!(
            ExerciseFactory::create(5, "it", "ru", true).exercise_type,
            ExerciseType::WriteTranslation
        );
        assert_eq!(
            ExerciseFactory::create(5, "ru", "it", true).exercise_type,
            ExerciseType::ListenTranslation
        );
        assert_eq!(
            ExerciseFactory::create(1, "en", "ru", true).exercise_type,
            ExerciseType::WriteTerm
        );
    }
}

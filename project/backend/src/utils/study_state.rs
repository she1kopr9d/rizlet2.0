#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyState {
    New,
    Learning,
    Ready,
    Free,
    Mature,
}

impl StudyState {
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "NEW" => Some(Self::New),
            "LEARNING" => Some(Self::Learning),
            "READY" => Some(Self::Ready),
            "FREE" => Some(Self::Free),
            "MATURE" => Some(Self::Mature),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::New => "NEW",
            Self::Learning => "LEARNING",
            Self::Ready => "READY",
            Self::Free => "FREE",
            Self::Mature => "MATURE",
        }
    }

    pub fn after_lesson(self, last_meeting: bool) -> Self {
        match self {
            Self::New if last_meeting => Self::Ready,
            Self::New => Self::Learning,
            Self::Learning if last_meeting => Self::Ready,
            other => other,
        }
    }

    pub fn after_exam(self, passed: bool) -> Self {
        match (self, passed) {
            (Self::Ready, true) => Self::Free,
            (Self::Ready, false) => Self::Learning,
            (state, _) => state,
        }
    }
}

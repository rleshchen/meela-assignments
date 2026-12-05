use async_graphql::{Enum, InputObject, SimpleObject, Union};
use serde::Serialize;

#[derive(Serialize, Clone, Copy, Eq, PartialEq, Enum, sqlx::Type)]
#[sqlx(type_name = "\"OnboardingType\"")]
pub enum OnboardingType {
    Individual,
    Company,
}
#[derive(Serialize, Clone, Copy, Eq, PartialEq, Enum, sqlx::Type)]
#[sqlx(type_name = "\"OnboardingState\"")]
pub enum OnboardingState {
    Pending,
    Completed,
}

#[derive(Serialize, Clone, SimpleObject)]
pub struct QuestionText {
    pub id: i32,
    pub question_matter: String,
}

#[derive(Serialize, Clone, SimpleObject)]
pub struct QuestionSelect {
    pub id: i32,
    pub question_matter: String,
    pub options: Vec<QuestionSelectOption>,
}

#[derive(Serialize, Clone, SimpleObject)]
pub struct QuestionMultiselect {
    pub id: i32,
    pub question_matter: String,
    pub options: Vec<QuestionSelectOption>,
}
#[derive(Serialize, Clone, Copy, Eq, PartialEq, sqlx::Type)]
#[sqlx(type_name = "\"QuestionMetaType\"", rename_all = "lowercase")]
pub enum QuestionMetaType {
    Text,
    Select,
    Multiselect,
}

#[derive(Serialize, Clone, SimpleObject)]
pub struct QuestionSelectOption {
    pub id: i32,
    pub value: String,
}

#[derive(Serialize, Clone, Union)]
pub enum Question {
    Text(QuestionText),
    Select(QuestionSelect),
    Multiselect(QuestionMultiselect),
}
impl Question {
    pub fn id(&self) -> i32 {
        match self {
            Question::Text(t) => t.id,
            Question::Select(s) => s.id,
            Question::Multiselect(m) => m.id,
        }
    }
}
#[derive(Serialize, Clone, SimpleObject)]
pub struct Answer {
    pub id: i32,
    pub question_id: i32,
    pub content: String,
    pub question_option_ref: Vec<i32>,
}
#[derive(Serialize, Clone, SimpleObject, InputObject)]
pub struct AnswerInput {
    pub question_id: i32,
    pub content: String,
    pub question_option_ref: Vec<i32>,
}
#[derive(Serialize, Clone, SimpleObject)]
pub struct Onboarding {
    pub onboarding_type: OnboardingType,
    pub state: OnboardingState,
    pub questions: Vec<Question>,
    pub answers: Vec<Answer>,
}

use async_graphql::{Enum, InputObject, SimpleObject, Union};
use serde::Serialize;

#[derive(Serialize, Clone, Copy, Eq, PartialEq, Enum)]
pub enum OnboardingType {
    Individual,
    Company,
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
#[derive(Serialize, Clone, SimpleObject, InputObject)]
pub struct Answer {
    pub id: Option<i32>,
    pub question_id: i32,
    content: String,
    question_option_ref: Vec<i32>,
}
#[derive(Serialize, Clone, SimpleObject)]
pub struct Onboarding {
    pub onboarding_type: OnboardingType,
    pub(crate) questions: Vec<Question>,
    pub(crate) answers: Vec<Answer>,
}

use crate::types::{
    Answer, AnswerInput, Onboarding, OnboardingState, OnboardingType, Question, QuestionMetaType,
    QuestionMultiselect, QuestionSelect, QuestionSelectOption, QuestionText,
};
use anyhow::{Error, Ok, Result, anyhow};
use sqlx::PgPool;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub trait OnboardingService {
    fn new(pg: PgPool) -> Self;
    async fn create_onboarding(&self, onboarding_type: OnboardingType) -> Result<Uuid, Error>;
    async fn fetch_onboarding(&self, onboarding_id: Uuid) -> Result<Onboarding, Error>;
    async fn answer_the_question(
        &self,
        answers: Vec<AnswerInput>,
        onboarding_id: Uuid,
    ) -> Result<bool, Error>;
}

#[derive(Clone)]
pub struct OnboardingServiceImpl {
    pub pg: PgPool,
}

impl OnboardingService for OnboardingServiceImpl {
    fn new(pg: PgPool) -> Self {
        Self { pg }
    }
    async fn create_onboarding(&self, onboarding_type: OnboardingType) -> Result<Uuid, Error> {
        let public_id = Uuid::new_v4();
        let default_quest_id = sqlx::query_scalar::<_, i32>(
            "select id from questionnaire where name = 'Default onboarding form'",
        )
        .fetch_one(&self.pg)
        .await
        .inspect_err(|e| log::error!("{}", e.to_string()))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

        sqlx::query_scalar::<_, Uuid>(
            r#"
        insert into onboarding (public_id, type, state, questionnaire_id)
        values ($1, $2, $3, $4)
        returning public_id
        "#,
        )
        .bind(public_id)
        .bind(onboarding_type)
        .bind(OnboardingState::Pending)
        .bind(default_quest_id)
        .fetch_one(&self.pg)
        .await
        .inspect_err(|e| log::error!("{}", e.to_string()))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

        Ok(public_id)
    }

    async fn fetch_onboarding(&self, onboarding_id: Uuid) -> Result<Onboarding, Error> {
        let mut conn = self.pg.acquire().await?;
        let (onboarding_internal_id, onboarding_type, state, questionnaire_id): (
            i32,
            OnboardingType,
            OnboardingState,
            Option<i32>,
        ) = sqlx::query_as(
            r#"
                select id, "type", "state", "questionnaire_id"
                from onboarding
                where public_id = $1
                "#,
        )
        .bind(onboarding_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| anyhow!("NoOnboardingFound"))?;

        let question_rows: Vec<(i32, String, QuestionMetaType)> = sqlx::query_as(
            r#"
            select id, question_matter, question_meta_type
            from question
            where questionnaire_id = $1
            "#,
        )
        .bind(questionnaire_id)
        .fetch_all(&mut *conn)
        .await?;

        let question_ids: Vec<i32> = question_rows.iter().map(|(id, ..)| *id).collect();

        let option_rows: Vec<(i32, i32, String)> = sqlx::query_as(
            r#"
            select id, question_id, value
            from question_select_option
            where question_id = any($1)
            "#,
        )
        .bind(&question_ids)
        .fetch_all(&mut *conn)
        .await?;

        let options_by_question: HashMap<i32, Vec<QuestionSelectOption>> =
            option_rows.into_iter().fold(
                HashMap::new(),
                |mut acc, (option_id, question_id, value)| {
                    acc.entry(question_id)
                        .or_default()
                        .push(QuestionSelectOption {
                            id: option_id,
                            value,
                        });
                    acc
                },
            );

        let questions = question_rows
            .into_iter()
            .map(|(id, question_matter, meta_type)| {
                let options = options_by_question
                    .get(&id)
                    .map(|v| v.clone())
                    .unwrap_or_default();
                match meta_type {
                    QuestionMetaType::Text => Question::Text(QuestionText {
                        id,
                        question_matter,
                    }),
                    QuestionMetaType::Select => Question::Select(QuestionSelect {
                        id,
                        question_matter,
                        options,
                    }),
                    QuestionMetaType::Multiselect => Question::Multiselect(QuestionMultiselect {
                        id,
                        question_matter,
                        options,
                    }),
                }
            })
            .collect();

        let answer_rows: Vec<(i32, i32, String, Option<i32>)> = sqlx::query_as(
            r#"
            select id, question_id, content, option_reference
            from answer
            where questionare_id = $1 and onboarding_id = $2
            "#,
        )
        .bind(questionnaire_id)
        .bind(onboarding_internal_id)
        .fetch_all(&mut *conn)
        .await?;

        let answers = answer_rows
            .into_iter()
            .map(|(id, question_id, content, option_reference)| Answer {
                id,
                question_id,
                content,
                question_option_ref: option_reference.into_iter().collect(),
            })
            .collect();

        Ok(Onboarding {
            onboarding_type,
            state,
            questions,
            answers,
        })
    }

    async fn answer_the_question(
        &self,
        answers: Vec<AnswerInput>,
        onboarding_id: Uuid,
    ) -> Result<bool, Error> {
        let existing_onboarding = &self.fetch_onboarding(onboarding_id).await.ok();

        if let Some(onboarding) = existing_onboarding {
            if onboarding.state == OnboardingState::Completed {
                return Err(anyhow!("AlreadyCompleted"));
            }
        }

        let all_question_ids: HashSet<i32> = existing_onboarding
            .as_ref()
            .map(|o| o.questions.iter().map(Question::id).collect())
            .unwrap_or_default();

        let incoming_question_ids: HashSet<i32> = answers.iter().map(|a| a.question_id).collect();
        let all_questions_answered = all_question_ids.is_subset(&incoming_question_ids);

        if all_question_ids.is_subset(&incoming_question_ids) {
            return Err(anyhow!("AlreadyCompleted"));
        }

        let already_answered_question_ids: HashSet<i32> = existing_onboarding
            .as_ref()
            .map(|o| o.answers.iter().map(|a| a.question_id).collect())
            .unwrap_or_default();

        if all_questions_answered {
            return Err(anyhow!("AlreadyCompleted"));
        }

        let answers_to_insert: Vec<&AnswerInput> = answers
            .iter()
            .filter(|a| !already_answered_question_ids.contains(&a.question_id))
            .collect();

        if answers_to_insert.is_empty() {
            return Ok(false);
        }

        let mut conn = self.pg.acquire().await?;

        let questionnaire_id: i32 = sqlx::query_scalar(
            r#"
        select questionnaire_id
        from onboarding
        where public_id = $1
        "#,
        )
        .bind(onboarding_id)
        .fetch_one(&mut *conn)
        .await?;
        let onboarding_internal_id = sqlx::query_scalar::<_, i32>(
            r#"
                select id
                from onboarding
                where public_id = $1
                "#,
        )
        .bind(onboarding_id)
        .fetch_one(&self.pg)
        .await
        .inspect_err(|e| log::error!("{}", e.to_string()))
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        for answer in &answers_to_insert {
            let option_reference = answer.question_option_ref.first().copied();

            sqlx::query(
                r#"
            insert into answer (content, option_reference, question_id, questionare_id, onboarding_id)
            values ($1, $2, $3, $4, $5)
            "#,
            )
            .bind(&answer.content)
            .bind(option_reference)
            .bind(answer.question_id)
            .bind(questionnaire_id)
            .bind(onboarding_internal_id)
            .execute(&mut *conn)
            .await?;
        }
        let now_answered_question_ids: HashSet<i32> = already_answered_question_ids
            .iter()
            .copied()
            .chain(answers_to_insert.iter().map(|a| a.question_id))
            .collect();

        if all_question_ids.is_subset(&now_answered_question_ids) {
            sqlx::query(
                r#"
            update onboarding
            set state = $1
            where public_id = $2
            "#,
            )
            .bind(OnboardingState::Completed)
            .bind(onboarding_id)
            .execute(&mut *conn)
            .await?;
        }

        Ok(true)
    }
}

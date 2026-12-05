use backend::service::{OnboardingService, OnboardingServiceImpl};
use backend::types::{AnswerInput, OnboardingState, OnboardingType, Question};
use sqlx::PgPool;
use std::sync::Arc;

#[sqlx::test(fixtures("fixtures/20261205122634_default_questionnare.sql"))]
async fn create_fetch_onboarding(pool: PgPool) {
    let service = OnboardingServiceImpl::new(Arc::from(pool.clone()));

    let onboarding_id = service
        .create_onboarding(OnboardingType::Individual)
        .await
        .expect("create_onboarding should succeed");
    service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should find the onboarding we just created");

    let questionnaire_id: Option<i32> = sqlx::query_scalar(
        r#"select questionnaire_id from onboarding where public_id = $1"#,
    )
        .bind(onboarding_id)
        .fetch_one(&pool)
        .await
        .expect("onboarding row should exist");

    assert!(
        questionnaire_id.is_some(),
        "expected onboarding to be linked to a questionnaire, but questionnaire_id was null"
    );
}


#[sqlx::test(fixtures("fixtures/20261205122634_default_questionnare.sql"))]
async fn answer_two_questions_with_first_option(pool: PgPool) {
    fn answer_with_first_option(q: &Question) -> Option<AnswerInput> {
        let (question_id, options) = match q {
            Question::Text(_) => return None,
            Question::Select(s) => (s.id, &s.options),
            Question::Multiselect(m) => (m.id, &m.options),
        };
        let first = options.first()?;
        Some(AnswerInput {
            question_id,
            content: first.value.clone(),
            question_option_ref: vec![first.id],
        })
    }
    let service = OnboardingServiceImpl::new(Arc::from(pool.clone()));

    let onboarding_id = service
        .create_onboarding(OnboardingType::Individual)
        .await
        .expect("create_onboarding should succeed");

    let onboarding = service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should find the onboarding we just created");

    assert!(
        onboarding.answers.is_empty(),
        "a fresh onboarding should have no answers yet"
    );

    // Pick the first two questions that actually have options (select / multiselect).
    let inputs: Vec<AnswerInput> = onboarding
        .questions
        .iter()
        .filter_map(answer_with_first_option)
        .take(2)
        .collect();

    assert_eq!(
        inputs.len(),
        2,
        "fixture should contain at least two select/multiselect questions with options"
    );

    let ok = service
        .answer_the_question(inputs.clone(), onboarding_id)
        .await
        .expect("answer_the_question should succeed");
    assert!(ok, "answer_the_question should return true");

    let onboarding = service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should succeed after answering");

    assert_eq!(
        onboarding.answers.len(),
        inputs.len(),
        "expected exactly the {} answers we submitted to be saved",
        inputs.len()
    );

    for input in &inputs {
        let saved = onboarding
            .answers
            .iter()
            .find(|a| a.question_id == input.question_id)
            .unwrap_or_else(|| {
                panic!("no saved answer found for question {}", input.question_id)
            });

        assert_eq!(saved.content, input.content, "content mismatch");
        assert_eq!(
            saved.question_option_ref, input.question_option_ref,
            "selected option mismatch"
        );
    }
}

#[sqlx::test(fixtures("fixtures/20261205122634_default_questionnare.sql"))]
async fn onboarding_completes_after_last_answer(pool: PgPool) {
    let service = OnboardingServiceImpl::new(Arc::from(pool.clone()));

    let onboarding_id = service
        .create_onboarding(OnboardingType::Individual)
        .await
        .expect("create_onboarding should succeed");

    let onboarding = service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should succeed");

    assert_eq!(onboarding.questions.len(), 5, "fixture defines 5 questions");
    assert!(onboarding.answers.is_empty());
    assert!(onboarding.state == OnboardingState::Pending);

    // Q1: Which Problem Areas (multiselect)
    let q1 = onboarding
        .questions
        .iter()
        .find_map(|q| match q {
            Question::Multiselect(m) if m.question_matter == "What do you need help with?" => {
                Some(m)
            }
            _ => None,
        })
        .expect("problem areas question should exist");
    let q1_option = q1
        .options
        .iter()
        .find(|o| o.value == "Anxiety")
        .expect("'Anxiety' option should exist");

    // Q2: Which Skills (multiselect)
    let q2 = onboarding
        .questions
        .iter()
        .find_map(|q| match q {
            Question::Multiselect(m)
            if m.question_matter == "What do you want to work on or learn in therapy?" =>
                {
                    Some(m)
                }
            _ => None,
        })
        .expect("skills question should exist");
    let q2_option = q2
        .options
        .iter()
        .find(|o| o.value == "Anxiety Management")
        .expect("'Anxiety Management' option should exist");

    // Q3: Patient Age (select)
    let q3 = onboarding
        .questions
        .iter()
        .find_map(|q| match q {
            Question::Select(s) if s.question_matter == "How old are you?" => Some(s),
            _ => None,
        })
        .expect("age question should exist");
    let q3_option = q3
        .options
        .iter()
        .find(|o| o.value == "26-35")
        .expect("'26-35' option should exist");

    // Q4: Over 16 Check (text, no options)
    let q4 = onboarding
        .questions
        .iter()
        .find_map(|q| match q {
            Question::Text(t) if t.question_matter == "Are you at least 16 years old?" => Some(t),
            _ => None,
        })
        .expect("over 16 question should exist");

    let q5 = onboarding
        .questions
        .iter()
        .find_map(|q| match q {
            Question::Select(s) if s.question_matter == "What gender do you identify as?" => {
                Some(s)
            }
            _ => None,
        })
        .expect("gender question should exist");
    let q5_option = q5
        .options
        .iter()
        .find(|o| o.value == "Woman")
        .expect("'Woman' option should exist");

    let first_four = vec![
        AnswerInput {
            question_id: q1.id,
            content: q1_option.value.clone(),
            question_option_ref: vec![q1_option.id],
        },
        AnswerInput {
            question_id: q2.id,
            content: q2_option.value.clone(),
            question_option_ref: vec![q2_option.id],
        },
        AnswerInput {
            question_id: q3.id,
            content: q3_option.value.clone(),
            question_option_ref: vec![q3_option.id],
        },
        AnswerInput {
            question_id: q4.id,
            content: "Yes".to_string(),
            question_option_ref: vec![],
        },
    ];
    let last = AnswerInput {
        question_id: q5.id,
        content: q5_option.value.clone(),
        question_option_ref: vec![q5_option.id],
    };

    let ok = service
        .answer_the_question(first_four.clone(), onboarding_id)
        .await
        .expect("answering the first four questions should succeed");
    assert!(ok);

    let onboarding = service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should succeed after first four answers");

    assert_eq!(onboarding.answers.len(), 4, "four answers should be saved");

    assert!(
        onboarding.state == OnboardingState::Pending,
        "onboarding must stay Pending while the last question is unanswered"
    );

    // Answer the last question.
    let ok = service
        .answer_the_question(vec![last.clone()], onboarding_id)
        .await
        .expect("answering the last question should succeed");
    assert!(ok);

    let onboarding = service
        .fetch_onboarding(onboarding_id)
        .await
        .expect("fetch_onboarding should succeed after last answer");

    assert_eq!(onboarding.answers.len(), 5, "all five answers should be saved");
    let saved_last = onboarding
        .answers
        .iter()
        .find(|a| a.question_id == last.question_id)
        .expect("last answer should be saved");
    assert_eq!(saved_last.content, last.content);
    assert_eq!(saved_last.question_option_ref, last.question_option_ref);
    assert!(
        onboarding.state == OnboardingState::Completed,
        "onboarding should be Completed once every question is answered"
    );
}
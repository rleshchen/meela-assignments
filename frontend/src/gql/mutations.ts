import {gql} from "@apollo/client";

export const SUBMIT_ANSWERS = gql(`
  mutation SubmitAnswers($onboardingId: UUID!, $answers: [AnswerInput!]!) {
    answers(onboardingId: $onboardingId, answers: $answers)
  }
`)
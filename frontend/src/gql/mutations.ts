import {gql} from "@apollo/client";

export const SUBMIT_ANSWERS = gql(`
  mutation SubmitAnswers($onboardingId: UUID!, $answers: [AnswerInput!]!) {
    answers(onboardingId: $onboardingId, answers: $answers)
  }
`)

export const CREATE_ONBOARDING = gql(`
  mutation CreateOnboarding($onboardingType: OnboardingType!) {
    onboarding(onboardingType: $onboardingType)
  }
`)
import {gql} from "@apollo/client";

export const GET_ONBOARDING = gql(`
  query Onboarding($id: UUID!) {
    onboarding(id: $id) {
      onboardingType
      state
      questions {
        __typename
        ... on QuestionText {
          id
          questionMatter
        }
        ... on QuestionSelect {
          id
          questionMatter
          options {
            id
            value
          }
        }
        ... on QuestionMultiselect {
          id
          questionMatter
          options {
            id
            value
          }
        }
      }
      answers {
        id
        questionId
        content
        questionOptionRef
      }
    }
  }
`)
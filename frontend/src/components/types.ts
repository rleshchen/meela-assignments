import type { OnboardingQuery } from '@/gql/generated/graphql'

export type Question = OnboardingQuery['onboarding']['questions'][number]
export type TextQ = Extract<Question, { __typename: 'QuestionText' }>
export type SelectQ = Extract<Question, { __typename: 'QuestionSelect' }>
export type MultiselectQ = Extract<Question, { __typename: 'QuestionMultiselect' }>

/** What the user has entered so far for the current question. */
export type Draft = { content: string; refs: number[] }
import {useState} from 'react'
import {useParams} from 'react-router'
import {useQuery, skipToken, useMutation} from '@apollo/client/react'
import {Skeleton} from '@/components/ui/skeleton'
import {Alert, AlertDescription, AlertTitle} from '@/components/ui/alert'
import {GET_ONBOARDING} from '@/gql/queries'
import {SUBMIT_ANSWERS} from '@/gql/mutations'
import type {
    AnswerInput,
    OnboardingQuery,
    OnboardingQueryVariables,
    SubmitAnswersMutation,
    SubmitAnswersMutationVariables,
} from '@/gql/generated/graphql'
import {QuestionCard} from '@/components/QuestionCard'
import {Progress} from '@/components/ui/progress'

export const OnboardingPage = () => {
    const {id} = useParams<{ id: string }>()
    const {data, loading, error} = useQuery<
        OnboardingQuery,
        OnboardingQueryVariables
    >(
        GET_ONBOARDING,
        id ? {variables: {id}} : skipToken,
    )
    const [submit, {loading: submitting, error: submitError}] = useMutation<
        SubmitAnswersMutation,
        SubmitAnswersMutationVariables
    >(SUBMIT_ANSWERS, {
        onError: (e) => console.error('Failed to save answer', e),
    })
    const [savedIds, setSavedIds] = useState<number[]>([])

    if (loading) return <Skeleton className="h-64 w-full bg-primary/10"/>

    if (error || !data || !id) {
        return (
            <Alert variant="destructive">
                <AlertTitle>Signal lost</AlertTitle>
                <AlertDescription>{error?.message ?? 'Onboarding not found'}</AlertDescription>
            </Alert>
        )
    }

    const {questions, answers} = data.onboarding
    const answered = new Set([...answers.map((a) => a.questionId), ...savedIds])
    const current = questions.find((q) => !answered.has(q.id))
    const progress = (answered.size / questions.length) * 100

    const handleNext = async (answer: AnswerInput) => {
        const res = await submit({variables: {onboardingId: id, answers: [answer]}})
        if (res?.data?.answers) {
            setSavedIds((prev) => [...prev, answer.questionId])
        }
    }

    if (!current) {
        return (
            <h1 className="text-center text-3xl font-black uppercase tracking-widest text-primary">
                All done
            </h1>
        )
    }

    return (
        <div className="space-y-4">
            <div className="space-y-2">
                <Progress value={progress} className="h-2"/>
                <p className="text-right font-mono text-xs text-muted-foreground">
                    {answered.size} / {questions.length}
                </p>
            </div>
            <QuestionCard
                key={current.id}
                question={current}
                submitting={submitting}
                onNext={handleNext}
            />
            {submitError && (
                <Alert variant="destructive">
                    <AlertDescription>{submitError.message}</AlertDescription>
                </Alert>
            )}
        </div>
    )
}
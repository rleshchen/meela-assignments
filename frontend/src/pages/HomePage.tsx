import { useState } from 'react'
import { useNavigate } from 'react-router'
import { useMutation } from '@apollo/client/react'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import { SelectQuestion } from '@/components/SelectQuestion'
import type { Draft, SelectQ } from '@/components/types'
import { CREATE_ONBOARDING } from '@/gql/mutations'
import type {
    CreateOnboardingMutation,
    CreateOnboardingMutationVariables,
    OnboardingType,
} from '@/gql/generated/graphql'

const TYPES: OnboardingType[] = ['INDIVIDUAL', 'COMPANY']

const question: SelectQ = {
    __typename: 'QuestionSelect',
    id: 0,
    questionMatter: 'Who are you onboarding as?',
    options: [
        { id: 0, value: 'Individual' },
        { id: 1, value: 'Company' },
    ],
}

export const HomePage = () => {
    const navigate = useNavigate()
    const [draft, setDraft] = useState<Draft>({ content: '', refs: [] })

    const [createOnboarding, { loading, error }] = useMutation<
        CreateOnboardingMutation,
        CreateOnboardingMutationVariables
    >(CREATE_ONBOARDING, {
        onError: (e) => console.error('Failed to create onboarding', e),
    })

    const handleNext = async () => {
        if (draft.refs.length === 0) return
        const onboardingType = TYPES[draft.refs[0]]
        const res = await createOnboarding({ variables: { onboardingType } })
        if (res?.data?.onboarding) {
            navigate(`/onboarding/${res.data.onboarding}`)
        }
    }

    return (
        <div className="space-y-4">
            <Card className="glow border-primary/40 bg-card/80 backdrop-blur">
                <CardHeader className="border-b border-primary/20">
                    <CardTitle className="text-2xl font-black uppercase tracking-widest text-primary">
                        {question.questionMatter}
                    </CardTitle>
                </CardHeader>

                <CardContent className="pt-6">
                    <SelectQuestion question={question} value={draft} onChange={setDraft} />
                </CardContent>

                <CardFooter className="justify-end">
                    <Button disabled={draft.refs.length === 0 || loading} onClick={handleNext}>
                        {loading ? 'Creating…' : 'Next'}
                    </Button>
                </CardFooter>
            </Card>

            {error && (
                <Alert variant="destructive">
                    <AlertDescription>{error.message}</AlertDescription>
                </Alert>
            )}
        </div>
    )
}
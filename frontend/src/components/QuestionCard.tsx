import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import type { AnswerInput } from '@/gql/generated/graphql'
import { MultiselectQuestion } from './MultiselectQuestion'
import { SelectQuestion } from './SelectQuestion'
import { FreeText } from './FreeText'
import type { Draft, Question } from './types'

type Props = {
    question: Question
    submitting: boolean
    onNext: (answer: AnswerInput) => void
}

export function QuestionCard({ question, submitting, onNext }: Props) {
    const [draft, setDraft] = useState<Draft>({ content: '', refs: [] })

    const valid =
        question.__typename === 'QuestionText' ? draft.content.trim() !== '' : draft.refs.length > 0

    return (
        <Card className="glow border-primary/40 bg-card/80 backdrop-blur">
            <CardHeader className="border-b border-primary/20">
                <CardTitle className="text-2xl font-black uppercase tracking-widest text-primary">
                    {question.questionMatter}
                </CardTitle>
            </CardHeader>

            <CardContent className="pt-6">
                {question.__typename === 'QuestionText' && (
                    <FreeText value={draft} onChange={setDraft} />
                )}
                {question.__typename === 'QuestionSelect' && (
                    <SelectQuestion question={question} value={draft} onChange={setDraft} />
                )}
                {question.__typename === 'QuestionMultiselect' && (
                    <MultiselectQuestion question={question} value={draft} onChange={setDraft} />
                )}
            </CardContent>

            <CardFooter className="justify-end">
                <Button
                    disabled={!valid || submitting}
                    onClick={() =>
                        onNext({
                            questionId: question.id,
                            content: draft.content.trim(),
                            questionOptionRef: draft.refs,
                        })
                    }
                >
                    {submitting ? 'Saving…' : 'Next'}
                </Button>
            </CardFooter>
        </Card>
    )
}
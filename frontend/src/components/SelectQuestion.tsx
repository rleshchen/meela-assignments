import { Button } from '@/components/ui/button'
import type { Draft, SelectQ } from './types'

type Props = { question: SelectQ; value: Draft; onChange: (d: Draft) => void }

export function SelectQuestion({ question, value, onChange }: Props) {
    return (
        <div className="grid gap-3 sm:grid-cols-2">
            {question.options.map((o) => {
                const selected = value.refs.includes(o.id)
                return (
                    <Button
                        key={o.id}
                        type="button"
                        aria-pressed={selected}
                        variant={selected ? 'default' : 'outline'}
                        onClick={() => onChange({ content: o.value, refs: [o.id] })}
                        className="h-24 whitespace-normal text-xl font-bold uppercase tracking-wide hover:bg-primary/20 hover:text-primary data-[selected=true]:hover:text-primary-foreground"
                        data-selected={selected}
                    >
                        {o.value}
                    </Button>
                )
            })}
        </div>
    )
}
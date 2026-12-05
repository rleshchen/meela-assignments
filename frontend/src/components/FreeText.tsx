import { Input } from '@/components/ui/input'
import type { Draft } from './types'

type Props = { value: Draft; onChange: (d: Draft) => void }

export function FreeText({ value, onChange }: Props) {
    return (
        <Input
            autoFocus
            value={value.content}
            onChange={(e) => onChange({ content: e.target.value, refs: [] })}
            placeholder="Type your answer…"
        />
    )
}
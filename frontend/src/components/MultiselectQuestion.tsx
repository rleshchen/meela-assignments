import { useMemo, useState } from 'react'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import type { Draft, MultiselectQ } from './types'

type Props = { question: MultiselectQ; value: Draft; onChange: (d: Draft) => void }

export function MultiselectQuestion({ question, value, onChange }: Props) {
    const [search, setSearch] = useState('')

    const visible = useMemo(() => {
        const q = search.trim().toLowerCase()
        return q ? question.options.filter((o) => o.value.toLowerCase().includes(q)) : question.options
    }, [question.options, search])

    const toggle = (id: number, checked: boolean) => {
        const refs = checked ? [...value.refs, id] : value.refs.filter((r) => r !== id)
        const content = question.options
            .filter((o) => refs.includes(o.id))
            .map((o) => o.value)
            .join(', ')
        onChange({ content, refs })
    }

    return (
        <div className="space-y-3">
            <Input
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search…"
            />
            <p className="font-mono text-xs text-muted-foreground">{value.refs.length} selected</p>
            <div className="max-h-72 space-y-1 overflow-y-auto border border-primary/20 p-2">
                {visible.map((o) => (
                    <Label
                        key={o.id}
                        className="flex cursor-pointer items-center gap-3 p-2 hover:bg-primary/10"
                    >
                        <Checkbox
                            checked={value.refs.includes(o.id)}
                            onCheckedChange={(c) => toggle(o.id, c === true)}
                        />
                        {o.value}
                    </Label>
                ))}
                {visible.length === 0 && (
                    <p className="p-2 text-sm text-muted-foreground">No matches</p>
                )}
            </div>
        </div>
    )
}
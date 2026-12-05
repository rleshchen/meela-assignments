import { useParams } from 'react-router'
import { useQuery, skipToken } from '@apollo/client/react'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Skeleton } from '@/components/ui/skeleton'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { GET_ONBOARDING } from '@/gql/queries'
import type { OnboardingQuery, OnboardingQueryVariables } from '@/gql/generated/graphql'

export const OnboardingPage = () => {
    const { id } = useParams<{ id: string }>()

    const { data, loading, error } = useQuery<OnboardingQuery, OnboardingQueryVariables>(
        GET_ONBOARDING,
        id ? { variables: { id } } : skipToken,
    )

    return (
        <Card className="glow border-primary/40 bg-card/80 backdrop-blur">
            <CardHeader className="gap-3 border-b border-primary/20">
                <div className="flex items-center justify-between gap-4">
                    <CardTitle className="font-mono text-2xl font-black uppercase tracking-[0.3em] text-primary">
                        Onboarding
                    </CardTitle>
                    {data && (
                        <div className="flex gap-2">
                            <Badge variant="outline" className="border-accent text-accent uppercase">
                                {data.onboarding.onboardingType}
                            </Badge>
                            <Badge className="uppercase">{data.onboarding.state}</Badge>
                        </div>
                    )}
                </div>
                <p className="break-all font-mono text-xs text-muted-foreground">
                    {'>'} {id}
                </p>
            </CardHeader>

            <CardContent className="pt-6">
                {loading && (
                    <div className="space-y-3">
                        <Skeleton className="h-6 w-1/3 bg-primary/20" />
                        <Skeleton className="h-64 w-full bg-primary/10" />
                    </div>
                )}

                {error && (
                    <Alert variant="destructive" className="border-destructive/60">
                        <AlertTitle className="font-mono uppercase tracking-widest">
                            Signal lost
                        </AlertTitle>
                        <AlertDescription>{error.message}</AlertDescription>
                    </Alert>
                )}

                {data && (
                    <pre className="max-h-[60vh] overflow-auto border border-primary/30 bg-background/80 p-4 font-mono text-sm text-primary">
                        {JSON.stringify(data.onboarding, null, 2)}
                    </pre>
                )}
            </CardContent>
        </Card>
    )
}
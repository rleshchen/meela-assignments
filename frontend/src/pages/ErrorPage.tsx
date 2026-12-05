import {isRouteErrorResponse, useRouteError} from "react-router";
import {Alert, AlertDescription, AlertTitle} from "../components/ui/alert";

export const ErrorPage = () => {
    const error = useRouteError();
    return (
        <Alert variant="destructive" className="m-6 max-w-xl">
            <AlertTitle>Smth wnt wrng</AlertTitle>
            <AlertDescription>
                {isRouteErrorResponse(error) ?
                    `${error.status} ${error.statusText}` :
                    `Smth wnt wrng`
                }</AlertDescription>
        </Alert>
    )
}
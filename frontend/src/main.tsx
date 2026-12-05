import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import {ApolloClient, HttpLink, InMemoryCache} from "@apollo/client";
import { ApolloProvider } from '@apollo/client/react'
import { App } from "./App";

const client = new ApolloClient({
    cache: new InMemoryCache(),
    link: new HttpLink({ uri: import.meta.env.VITE_GRAPHQL_URL }),
})

createRoot(document.getElementById('root')!).render(
    <StrictMode>
        <ApolloProvider client={client}>
            <App />
        </ApolloProvider>
    </StrictMode>,
)

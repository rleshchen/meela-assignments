import 'dotenv/config';
import type { CodegenConfig } from '@graphql-codegen/cli';

const schemaUrl = process.env.SCHEMA_URL;

if (!schemaUrl) {
    throw new Error('SCHEMA_URL is missing from .env');
}

const config: CodegenConfig = {
    schema: schemaUrl,
    documents: ['src/**/*.{ts,tsx}'],
    generates: {
        './src/gql/': {
            preset: 'client',
        },
    },
};

export default config;
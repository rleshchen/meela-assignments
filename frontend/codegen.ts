import 'dotenv/config';
import type {CodegenConfig} from '@graphql-codegen/cli';

const schemaUrl = process.env.SCHEMA_URL;

if (!schemaUrl) {
    throw new Error('SCHEMA_URL is missing from .env');
}

const config: CodegenConfig = {
    schema: schemaUrl,
    documents: ['src/gql/*.ts'],
    generates: {
        './src/gql/generated/': {
            preset: 'client',
            config: { scalars: { UUID: 'string' } },
        },
    },
};

export default config;
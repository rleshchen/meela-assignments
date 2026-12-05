use crate::service::{OnboardingService, OnboardingServiceImpl};
use crate::types::{AnswerInput, Onboarding, OnboardingType};
use async_graphql::Result;
use async_graphql::{Context, EmptySubscription, Object, Schema};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use uuid::{Uuid};
use tower_http::cors::{Any, CorsLayer};


struct Query;

struct Mutation;

#[Object]
impl Query {
    async fn onboarding(&self, ctx: &Context<'_>, id: Uuid) -> Result<Onboarding> {
        ctx.data::<OnboardingServiceImpl>()?
            .fetch_onboarding(id)
            .await
            .map_err(gql_err)
    }
}

#[Object]
impl Mutation {
    async fn onboarding(&self, ctx: &Context<'_>, onboarding_type: OnboardingType) -> Result<Uuid> {
        ctx.data::<OnboardingServiceImpl>()?
            .create_onboarding(onboarding_type)
            .await
            .map_err(gql_err)
    }
    async fn answers(
        &self,
        ctx: &Context<'_>,
        answers: Vec<AnswerInput>,
        onboarding_id: Uuid,
    ) -> Result<bool> {
        ctx.data::<OnboardingServiceImpl>()?
            .answer_the_question(answers, onboarding_id)
            .await
            .map_err(gql_err)
    }
}

fn gql_err(e: anyhow::Error) -> async_graphql::Error {
    log::error!("{e:?}");
    async_graphql::Error::new("Internal server error")
}
async fn graphiql() -> impl IntoResponse {
    match tokio::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/www/index.html")).await {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            log::error!("Failed to read index.html: {err}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn graphql_handler(
    State(schema): State<Schema<Query, Mutation, EmptySubscription>>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

pub async fn start_server(addr: SocketAddr, service: OnboardingServiceImpl) -> anyhow::Result<()> {
    log::info!("Starting gql server on {addr}");

    let schema = Schema::build(Query, Mutation, EmptySubscription)
        .data(service)
        .finish();

    let app = Router::new()
        .route("/", get(graphiql).post(graphql_handler))
        .with_state(schema)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );;

    axum::serve(TcpListener::bind(addr).await?, app).await?;
    Ok(())
}

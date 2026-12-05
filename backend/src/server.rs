use anyhow::Result;
use async_graphql::{Context, EmptySubscription, Object, Schema};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use sqlx::PgPool;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

struct Query {
    db: Arc<PgPool>,
}

struct Mutation {
    db: Arc<PgPool>,
}

#[Object]
impl Query {
    async fn onboarding(&self, ctx: &Context<'_>) -> Result<bool> {
        Ok(true)
    }
}

#[Object]
impl Mutation {
    async fn answers(&self, ctx: &Context<'_>, answers: Vec<String>) -> Result<bool> {
        Ok(true)
    }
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
    State(schema): State<Arc<Schema<Query, Mutation, EmptySubscription>>>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner()).await.into()
}

pub async fn start_server(addr: SocketAddr, pg: &PgPool) -> Result<()> {
    log::info!("{}", format!("Starting gql server on {}", addr.to_string()));

    axum::serve(
        TcpListener::bind(addr).await.unwrap(),
        Router::new()
            .route("/", get(graphiql).post(graphql_handler))
            .with_state(Arc::new(
                Schema::build(
                    Query {
                        db: Arc::new(pg.clone()),
                    },
                    Mutation {
                        db: Arc::new(pg.clone()),
                    },
                    EmptySubscription,
                )
                .finish(),
            )),
    )
    .await?;
    Ok(())
}

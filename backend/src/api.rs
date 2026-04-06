use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use sqlx::{Pool, Sqlite};

use tracing::error;

use crate::models::IbcPacket;

/// We pass our Database connection pool around using `Arc` via Axum's State extractor.
/// `Arc` (Atomic Reference Counted) is a thread-safe smart pointer that allows multiple
/// Tokio async tasks to share ownership of the Database Pool safely and lock-free!
#[derive(Clone)]
pub struct AppState {
    pub db: Pool<Sqlite>,
}

/// Creates the Axum Router with all API endpoints configured.
pub fn create_router(db_pool: Pool<Sqlite>) -> Router {
    let state = AppState { db: db_pool };

    Router::new()
        // Our main endpoint that the React frontend will poll.
        .route("/api/packets", get(get_packets))
        .with_state(state) // Injects the `AppState` into all routes that request it
}

/// Handler for `GET /api/packets`.
/// We use the `State` extractor from Axum to pull our database connection pool.
/// This handler returns a JSON array of `IbcPacket` objects, automatically serialized by `serde`.
async fn get_packets(State(state): State<AppState>) -> Result<Json<Vec<IbcPacket>>, AppError> {
    // We execute an async select query against the database.
    // Notice how `sqlx::query_as!` or `query_as` maps straight into our Struct.
    let packets = sqlx::query_as::<_, IbcPacket>(
        r#"
        SELECT id, chain_id, sequence, source_port, source_channel, destination_port, destination_channel, data, timestamp
        FROM ibc_packets
        ORDER BY timestamp DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.db)
    .await?; // The `?` operator cleanly propagates the Error into our `AppError`.

    Ok(Json(packets))
}

/// A custom error type that allows us to convert native `sqlx::Error` into
/// HTTP 500 Responses automatically within Axum handlers.
pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        error!("Database or internal error: {}", self.0);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Something went wrong: {}", self.0),
        )
            .into_response()
    }
}

// This implements a standard conversion from internal errors to our AppError.
impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

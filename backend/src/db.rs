use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::time::Duration;

/// Initializes the SQLite database and returns a connection pool.
/// We use an in-memory or a file-based SQLite database for our IBC monitor.
/// In a real-world production app, you might use Postgres instead.
pub async fn init_db(database_url: &str) -> Result<Pool<Sqlite>, sqlx::Error> {
    // We create a database connection pool. The pool handles opening and closing 
    // database connection handles automatically when they are needed.
    let pool = SqlitePoolOptions::new()
        // Here we configure the maximum number of connections.
        // It provides thread-safe access to the database.
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await?;

    // We run the initial migration right here.
    // In larger projects, it's better to use `sqlx migrate!` macros, 
    // but for educational simplicity, we run the raw schema creation query here.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ibc_packets (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            chain_id TEXT NOT NULL,
            sequence INTEGER NOT NULL,
            source_port TEXT NOT NULL,
            source_channel TEXT NOT NULL,
            destination_port TEXT NOT NULL,
            destination_channel TEXT NOT NULL,
            data TEXT NOT NULL,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

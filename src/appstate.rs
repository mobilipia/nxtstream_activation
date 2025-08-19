use sqlx::{postgres::PgPoolOptions,Pool,Postgres};
use sqlx::sqlite::SqlitePool;

pub struct AppState{
    pub db: Pool<Postgres>,
    pub dbsqlite:Option<SqlitePool>
}

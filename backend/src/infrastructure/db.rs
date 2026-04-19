// infrastructure/db.rs
use anyhow::Result;
use sqlx::postgres::PgPoolOptions;

#[derive(Clone)]
pub struct PgPool(sqlx::PgPool);

impl PgPool {
    pub async fn connect(url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .connect(url)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await.ok(); // optional runtime migrations
        Ok(Self(pool))
    }

    pub fn pool(&self) -> &sqlx::PgPool { &self.0 }
}

// infrastructure/redis.rs
use anyhow::Result;
use redis::aio::ConnectionManager;
use redis::AsyncCommands;

#[derive(Clone)]
pub struct RedisClient(ConnectionManager);

impl RedisClient {
    pub async fn connect(url: &str) -> Result<Self> {
        let client = redis::Client::open(url)?;
        let mgr    = ConnectionManager::new(client).await?;
        Ok(Self(mgr))
    }

    pub async fn set_ex(&self, key: &str, val: &str, ttl_secs: u64) -> Result<()> {
        let mut con = self.0.clone();
        con.set_ex::<_, _, ()>(key, val, ttl_secs).await?;
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        let mut con = self.0.clone();
        Ok(con.get(key).await?)
    }

    pub async fn del(&self, key: &str) -> Result<()> {
        let mut con = self.0.clone();
        con.del::<_, ()>(key).await?;
        Ok(())
    }
}

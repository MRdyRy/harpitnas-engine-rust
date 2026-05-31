use anyhow::Error;
use async_trait::async_trait;
use deadpool_redis::redis;
use mockall::automock;

#[derive(Debug, Clone)]
pub enum RedisMode {
    Local,
    Cloud,
}

#[derive(Debug, Clone)]
pub struct RedisConfig {
    pub mode: RedisMode,
    pub host: String,
    pub port: u16,
    pub password: Option<String>,
    pub database: Option<u16>,
    pub token: Option<String>,
    pub username: Option<String>,
}

#[derive(Clone)]
pub struct RedisClient {
    pool: deadpool_redis::Pool,
}

#[automock]
#[async_trait]
pub trait CacheProvider {
    async fn get(&self, key: &str) -> Result<Option<String>, Error>;
    async fn set(&self, key: &str, value: &str, ttl: Option<u64>) -> Result<(), Error>;
    async fn delete(&self, key: &str) -> Result<(), Error>;
    async fn set_collection(&self, key: &str, value: Vec<String>) -> Result<(), Error>;
}

impl RedisClient {
    pub fn new(config: RedisConfig) -> Result<Self, Error> {
        match config.mode {
            RedisMode::Local => {
                let redis_url = format!("redis://{}:{}/", config.host, config.port);
                let redis_url = if let Some(password) = &config.password {
                    format!(
                        "{}:{}@{}",
                        config.username.as_deref().unwrap_or(""),
                        password,
                        redis_url
                    )
                } else {
                    redis_url
                };
                let cfg = deadpool_redis::Config::from_url(redis_url);
                let pool = cfg.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
                Ok(Self { pool })
            }
            RedisMode::Cloud => {
                let redis_url = format!(
                    "redis://default:{}@{}:{}/",
                    config.token.as_deref().unwrap_or(""),
                    config.host,
                    config.port
                );
                let redis_url = if let Some(password) = &config.password {
                    format!(
                        "{}:{}@{}",
                        config.username.as_deref().unwrap_or(""),
                        password,
                        redis_url
                    )
                } else {
                    redis_url
                };
                let cfg = deadpool_redis::Config::from_url(redis_url);
                let pool = cfg.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
                Ok(Self { pool })
            }
        }
    }

    pub fn pool(&self) -> &deadpool_redis::Pool {
        &self.pool
    }
}

#[async_trait]
impl CacheProvider for RedisClient {
    async fn get(&self, key: &str) -> Result<Option<String>, Error> {
        let mut conn = self.pool.get().await.ok().unwrap();
        let value = redis::cmd("GET")
            .arg(key)
            .query_async(&mut *conn)
            .await
            .ok();
        Ok(value)
    }

    async fn set(&self, key: &str, value: &str, ttl: Option<u64>) -> Result<(), Error> {
        let mut conn = self.pool.get().await.ok().unwrap();
        let data = serde_json::to_string(value).unwrap();
        match ttl {
            Some(ttl) => {
                let _: Option<()> = redis::cmd("SET")
                    .arg(key)
                    .arg(data)
                    .arg("EX")
                    .arg(ttl)
                    .query_async(&mut *conn)
                    .await
                    .ok();
            }
            None => {
                let _: Option<()> = redis::cmd("SET")
                    .arg(key)
                    .arg(data)
                    .query_async(&mut *conn)
                    .await
                    .ok();
            }
        }
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<(), Error> {
        let mut conn = self.pool.get().await.ok().unwrap();
        let _: Option<()> = redis::cmd("DEL")
            .arg(key)
            .query_async(&mut *conn)
            .await
            .ok();
        Ok(())
    }

    async fn set_collection(&self, key: &str, value: Vec<String>) -> Result<(), Error> {
        let mut conn = self.pool.get().await.ok().unwrap();
        let data = serde_json::to_string(&value).unwrap();
        let _: Option<()> = redis::cmd("SET")
            .arg(key)
            .arg(data)
            .query_async(&mut *conn)
            .await
            .ok();
        Ok(())
    }
}

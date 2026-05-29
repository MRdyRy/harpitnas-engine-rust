use std::vec;

use anyhow::Error;

use crate::domain::common::SearchOption;
use crate::domain::holiday::HolidayEvent;
use crate::domain::recommendation::{RecommendationRequest, RecommendationResponse};
use crate::repository::cache::redis::{CacheProvider, RedisClient};
use crate::repository::http::api::ApiClient;

#[derive(Clone)]
pub struct Usecase {
    api: ApiClient,
    cache: RedisClient,
}

const PREFIX_KEY: &str = "HOLIDAYS";

pub trait Harpitnas {
    async fn get_holiday(&self, search_option: SearchOption) -> Result<Vec<HolidayEvent>, Error>;
    async fn get_suggestion(
        &self,
        recommendation: RecommendationRequest,
    ) -> Result<Vec<RecommendationResponse>, Error>;
    async fn upsert_holiday(&self, holiday: HolidayEvent) -> Result<(), Error>;
    async fn delete_holiday(&self, holiday: HolidayEvent) -> Result<(), Error>;
}

impl Usecase {
    pub fn new(api: ApiClient, cache: RedisClient) -> Self {
        Self { api, cache }
    }
}

impl Harpitnas for Usecase {
    async fn get_holiday(&self, search_option: SearchOption) -> Result<Vec<HolidayEvent>, Error> {
        let mut suffix_key = search_option.year;
        suffix_key.push_str(&search_option.month.unwrap_or_default());
        suffix_key.push_str(&search_option.day.unwrap_or_default().to_string());
        suffix_key.push_str(&search_option.country.unwrap_or_default());

        let key = format!("{PREFIX_KEY}:{}", suffix_key);

        tracing::debug!("[get_holiday] using key {}", key);

        let mut resp: Vec<HolidayEvent> = vec![];
        match self.cache.get(&key).await.unwrap() {
            Some(holidays) => {
                resp = serde_json::from_str(&holidays).unwrap();
                Ok(resp)
            }
            None => Ok(resp),
        }
    }

    async fn get_suggestion(
        &self,
        recommendation: RecommendationRequest,
    ) -> Result<Vec<RecommendationResponse>, Error> {
        tracing::debug!("[get_suggestion] using recommendation {:?}", recommendation);

        //TODO: implement
        Ok(vec![])
    }

    async fn upsert_holiday(&self, holiday: HolidayEvent) -> Result<(), Error> {
        tracing::debug!("[upsert_holiday] using holiday {:?}", holiday);
        //TODO: implement
        Ok(())
    }

    async fn delete_holiday(&self, holiday: HolidayEvent) -> Result<(), Error> {
        tracing::debug!("[delete_holiday] using holiday {:?}", holiday);

        //TODO: implement
        Ok(())
    }
}

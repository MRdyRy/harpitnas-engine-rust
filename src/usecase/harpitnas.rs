use anyhow::{anyhow, Error};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use std::collections::HashSet;
use std::vec;

use crate::domain::common::{ClientResponse, SearchOption};
use crate::domain::holiday::{HolidayByYear, HolidayEvent};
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
    async fn load_holidays_all(&self, year: String) -> Result<(), Error>;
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

        let current_year = Local::now().year();

        // set current year for default value
        // construct start and end date
        let start = recommendation
            .start_date
            .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(current_year, 1, 1).unwrap());
        let end = recommendation
            .end_date
            .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok())
            .unwrap_or_else(|| NaiveDate::from_ymd_opt(current_year, 12, 31).unwrap());

        let year = start.year();
        // construct key
        let key = format!("master_holidays:{}", year.to_string());
        // get holiday cache
        let holiday_cache = self.cache.get(&key).await.unwrap_or_default();
        let holiday: Option<HolidayByYear> =
            serde_json::from_str(&holiday_cache.unwrap_or_default()).ok();
        let holiday = holiday.unwrap_or_default();

        let windows_size = recommendation.total_days;
        let mut suggestion: Vec<RecommendationResponse> = Vec::new();

        // helper function to check if a date is a red day
        let is_red = |date: NaiveDate| -> bool {
            let weekday = date.weekday();
            // saturday or sunday must be holiday
            if weekday == Weekday::Sat || weekday == Weekday::Sun {
                return true;
            }

            if holiday
                .holidays
                .contains(&date.format("%Y-%m-%d").to_string())
            {
                return true;
            }
            false
        };

        // check sliding window
        let mut current_start = start;
        while current_start + Duration::days((windows_size - 1) as i64) <= end {
            let current_end = current_start + Duration::days((windows_size - 1) as i64);

            // calculate day of work for get holiday
            let mut leave_days = 0;
            let mut d = current_start;
            while d <= current_end {
                if !is_red(d) {
                    leave_days += 1;
                }
                d += Duration::days(1);
            }

            if leave_days == windows_size {
                current_start += Duration::days(1);
                continue;
            }

            let mut total_leave_days_in_order = windows_size;
            let mut check_backward = current_start - Duration::days(1);
            while is_red(check_backward) {
                total_leave_days_in_order += 1;
                check_backward -= Duration::days(1);
            }

            let mut check_forward = current_end + Duration::days(1);
            while is_red(check_forward) {
                total_leave_days_in_order += 1;
                check_forward += Duration::days(1);
            }

            if total_leave_days_in_order > windows_size {
                suggestion.push(RecommendationResponse {
                    start_date: Some(current_start.to_string()),
                    end_date: Some(current_end.to_string()),
                    total_days: total_leave_days_in_order as i32,
                });
            }
        }

        return Ok(suggestion);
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

    async fn load_holidays_all(&self, year: String) -> Result<(), Error> {
        tracing::debug!("[load_holidays_all] using year {}", year);
        let response = self
            .api
            .get(format!("api?year={year}").as_str())
            .await
            .map_err(|e| e.to_string())
            .unwrap();

        if !response.status().is_success() {
            return Err(anyhow!(
                "Error response from target, status: {}",
                response.status()
            ));
        }

        match response.json::<ClientResponse>().await {
            Ok(result) => {
                let holiday_datas: HashSet<String> =
                    result.data.iter().map(|item| item.date.clone()).collect();
                if !holiday_datas.is_empty() {
                    let dates_vec: Vec<String> = holiday_datas.iter().cloned().collect();
                    let key = format!("master_holidays:{}", year);
                    let _ = self.cache.set_collection(&key, dates_vec).await;
                }
            }

            Err(e) => return Err(anyhow!("Failed to parse response: {}", e)),
        }
        Ok(())
    }
}

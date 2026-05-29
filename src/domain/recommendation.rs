use serde::{Deserialize, Serialize};

use crate::domain::common::Event;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationRequest {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub total_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationResponse {
    pub recommendations: Vec<Event>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecommendationRate {
    pub uuid: String,
    pub rating: i32,
}

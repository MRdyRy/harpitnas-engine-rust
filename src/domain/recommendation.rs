use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationRequest {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub total_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationResponse {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub total_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecommendationRate {
    pub uuid: String,
    pub rating: i32,
}

use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaseResponse<T> {
    pub status: String,
    pub message: String,
    pub data: Option<T>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub date: String,
    pub description: String,
    pub is_past: bool,
    pub is_future: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchOption {
    pub year: String,
    pub month: Option<String>,
    pub day: Option<u32>,
    pub country: Option<String>,
}

impl Default for SearchOption {
    fn default() -> Self {
        Self {
            year: Local::now().year().to_string(),
            month: Some(Local::now().month().to_string()),
            day: None,
            country: Some("IDN".to_string()),
        }
    }
}

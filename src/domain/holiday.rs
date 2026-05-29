use serde::{Deserialize, Serialize};

use crate::domain::common::Event;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolidayEvent {
    pub data: Option<Vec<Event>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolidayRequest {
    pub year: i32,
    pub month: Option<i32>,
    pub date: Option<i32>,
}

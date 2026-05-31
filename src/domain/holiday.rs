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

// for storing holidays by year with string value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HolidayByYear {
    pub year: i32,
    pub holidays: Vec<String>,
}

impl Default for HolidayByYear {
    fn default() -> Self {
        Self {
            year: 0,
            holidays: Vec::new(),
        }
    }
}

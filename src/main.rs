mod domain {
    pub mod common;
    pub mod holiday;
    pub mod recommendation;
}

mod repository {
    pub mod cache;
    pub mod http;
}

mod usecase {
    pub mod harpitnas;
}

pub struct AppConfig {
    // REDIS ENV CONFIG
    pub redis_url: String,
    pub redis_password: Option<String>,
    pub redis_mode: Option<String>,
    pub redis_db: Option<u64>,
    pub redis_port: Option<u16>,
    pub redis_token: Option<String>,
    pub redis_username: Option<String>,
    // DB ENV CONFIG
    pub db_host: Option<String>,
    pub db_port: Option<u16>,
    pub db_username: Option<String>,
    pub db_password: Option<String>,
    pub db_name: Option<String>,
    // API ENV CONFIG
    pub client_base_url: String,
    pub client_api_key: Option<String>,
}

#[tokio::main]
async fn main() {
    println!("Hello, world!");
}

use std::env;

pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub api_prefix: String,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(8080),
            api_prefix: env::var("API_PREFIX").unwrap_or("/dev/api".to_string()),
        })
    }
}

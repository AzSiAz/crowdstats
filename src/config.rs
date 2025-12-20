use std::env;
use std::net::IpAddr;
use std::net::SocketAddr;

use ipnet::IpNet;

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub lapi_url: String,
    pub lapi_token: String,
    pub ignore_ip_ranges: Vec<IpNet>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing required env var LAPI_TOKEN")]
    MissingToken,
    #[error("invalid bind address: {0}")]
    InvalidBindAddr(String),
    #[error("invalid ignore ip range: {0}")]
    InvalidIgnoreRange(String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let lapi_token = env::var("LAPI_TOKEN").map_err(|_| ConfigError::MissingToken)?;
        let lapi_url =
            env::var("LAPI_URL").unwrap_or_else(|_| "http://127.0.0.1:8080/v1".to_string());
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
        let bind_addr = bind_addr
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::InvalidBindAddr(bind_addr))?;
        let ignore_ip_ranges = parse_ignore_ranges()?;

        Ok(Self {
            bind_addr,
            lapi_url,
            lapi_token,
            ignore_ip_ranges,
        })
    }
}

fn parse_ignore_ranges() -> Result<Vec<IpNet>, ConfigError> {
    let raw = match env::var("IGNORE_IP_RANGES") {
        Ok(value) => value,
        Err(_) => return Ok(Vec::new()),
    };
    let ranges = raw
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(parse_ip_range)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ranges)
}

fn parse_ip_range(value: &str) -> Result<IpNet, ConfigError> {
    if value.contains('/') {
        value
            .parse::<IpNet>()
            .map_err(|_| ConfigError::InvalidIgnoreRange(value.to_string()))
    } else {
        let ip = value
            .parse::<IpAddr>()
            .map_err(|_| ConfigError::InvalidIgnoreRange(value.to_string()))?;
        Ok(IpNet::from(ip))
    }
}

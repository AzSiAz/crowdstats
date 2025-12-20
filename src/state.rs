use crate::lapi::LapiClient;
use ipnet::IpNet;

#[derive(Clone)]
pub struct AppState {
    pub lapi: LapiClient,
    pub ignore_ip_ranges: Vec<IpNet>,
}

use std::collections::HashMap;
use uuid::Uuid;

use crate::models::config::internal_config_models::GatewayConfig;

pub struct Gateway {
    pub mapping_table: HashMap<Uuid, HashMap<String, String>>, // Mapping of turn id to pair of placeholder: original
    pub gateway_config: GatewayConfig,
}

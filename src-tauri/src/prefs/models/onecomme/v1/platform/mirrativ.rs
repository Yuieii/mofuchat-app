use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct MirrativConfig {
    pub lowest_price_coin: usize,
}

impl Default for MirrativConfig {
    fn default() -> Self {
        Self {
            lowest_price_coin: 5,
        }
    }
}

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct BilibiliConfig {
    pub lowest_price_gift: usize,
}

impl Default for BilibiliConfig {
    fn default() -> Self {
        Self {
            lowest_price_gift: 500,
        }
    }
}

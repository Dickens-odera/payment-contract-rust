use soroban_sdk::{contractevent, Address};

#[contractevent(topics = ["deposit"], data_format = "map")]
pub struct LogDeposit {
    #[topic]
    pub user_address: Address,
    #[topic]
    pub asset_address: Address,
    pub amount: i128,
    pub timestamp: u64,
}

#[contractevent(topics = ["withdraw"], data_format = "map")]
pub struct LogWithdraw {
    #[topic]
    pub caller: Address,
    pub recipient: Address,
    #[topic]
    pub asset_address: Address,
    pub amount: i128,
    pub timestamp: u64,
}

#[contractevent(topics = ["pay"], data_format = "map")]
pub struct LogPay {
    #[topic]
    pub payer: Address,
    #[topic]
    pub asset_address: Address,
    pub recipient: Address,
    pub amount: i128,
    pub timestamp: u64,
}

#[contractevent(topics = ["asset_added"], data_format = "map")] //single-value
pub struct LogAssetAdded {
    #[topic]
    pub caller: Address,
    #[topic]
    pub asset_address: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["asset_discontinued"], data_format = "map")]
pub struct LogAssetDiscontinued {
    #[topic]
    pub caller: Address,
    #[topic]
    pub asset: Address,
    pub timestamp: u64,
}

#[contractevent(topics = ["manager_added"], data_format="map")]
pub struct LogManagerAdded {
    #[topic]
    pub caller: Address,
    pub new_manager: Address,
}

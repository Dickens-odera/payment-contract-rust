use soroban_sdk::{contracttype, Address, BytesN};

#[contracttype]
pub enum PaymentData {
    Balance(Address, Address), // (user_address, asset_address) -> i128
    PaymentAsset(Address),     // (asset_address) -> bool
    TotalDeposit(Address),     //(asset_address) -> i128
    Payment(BytesN<16>),
}

#[contracttype]
pub struct PaymentRecord {
    pub reference: BytesN<16>,
    pub asset: Address,
    pub payer: Address,
    pub recipient: Address,
    pub amount: i128,
    pub timestamp: u64,
}

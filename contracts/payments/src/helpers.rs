use soroban_sdk::{Address, Env};

use crate::errors::PaymentError;
use crate::models::PaymentData;

pub fn ensure_asset_is_supported(env: &Env, asset: &Address) -> Result<(), PaymentError> {
    let is_supported_asset: bool = env
        .storage()
        .instance()
        .get(&PaymentData::PaymentAsset(asset.clone()))
        .unwrap_or(false);

    if is_supported_asset {
        Ok(())
    } else {
        Err(PaymentError::UnsupportedAsset)
    }
}

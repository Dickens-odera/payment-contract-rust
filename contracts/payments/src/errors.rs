use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PaymentError {
    InvalidAmount = 1,
    UnsupportedAsset = 2,
    AmountExceedsBalance = 3,
    ArithmeticOverflow = 4,
    ArithmeticUnderflow = 5,
    AssetAlreadySupported = 6,
    AssetNotActive = 7,
    DuplicatePaymentRef = 8,
}

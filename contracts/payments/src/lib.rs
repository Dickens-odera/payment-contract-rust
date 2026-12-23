#![no_std]

use soroban_sdk::token::TokenClient;
use soroban_sdk::{
    Address, Env, String, Symbol, Vec, contract, contracterror, contractevent, contractimpl, contracttype, 
    panic_with_error, symbol_short, token, vec, BytesN
};

use stellar_access::ownable::{self as ownable, Ownable};
use stellar_access::access_control::{self as access_control, AccessControl};
use stellar_contract_utils::pausable::{self as pausable, Pausable};

use stellar_macros::{only_owner, only_role, only_admin, when_not_paused, when_paused};

#[contracttype]
pub enum PaymentData {
    Balance(Address, Address), // (user_address, asset_address) -> i128
    PaymentAsset(Address), // (asset_address) -> bool    
    TotalDeposit(Address), //(asset_address) -> i128
    Payment(BytesN<16>)
}

#[contracttype]
pub struct PaymentRecord{
    pub reference: BytesN<16>,
    pub asset: Address,
    pub payer: Address,
    pub recipient: Address,
    pub amount: i128,
    pub timestamp: u64,
}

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
pub struct LogWithdraw{
    #[topic]
    pub caller: Address,
    pub recipient: Address,
    #[topic]
    pub asset_address: Address,
    pub amount: i128,
    pub timestamp: u64
}

#[contractevent(topics = ["pay"], data_format = "map")]
pub struct LogPay {
    #[topic]
    pub payer: Address,
    #[topic]
    pub asset_address: Address,
    pub recipient: Address,
    pub amount: i128,
    pub timestamp: u64
}

#[contractevent(topics = ["asset_added"], data_format = "map")] //single-value
pub struct LogAssetAdded{
    #[topic]
    pub caller: Address,
    #[topic]
    pub asset_address: Address,
    pub timestamp: u64
}

#[contractevent(topics = ["asset_discontinued"], data_format = "map")]
pub struct LogAssetDiscontinued{
    #[topic]
    pub caller: Address,
    #[topic]
    pub asset: Address,
    pub timestamp: u64
}

#[contractevent(topics = ["manager_added"], data_format="map")]
pub struct LogManagerAdded{
    #[topic]
    pub caller: Address,
    pub new_manager: Address
}

const LAST_DEPOSIT_TIMESTAMP: Symbol = symbol_short!("TIMESTAMP");

const MANAGER_ROLE: Symbol = symbol_short!("manager");

const MAX_EXTENSION_TTL: u32 = 518_400; //30 days
const MIN_EXTENSION_TTL : u32 = 120_960;

#[contract]
pub struct Payment;

#[contractimpl]
impl Payment {
    pub fn __constructor(
        env: &Env, 
        initial_owner: Address, 
        manager: Address,
        usdc: Address,
        xlm: Address
    ){
        ownable::set_owner(env, &initial_owner);
        access_control::set_admin(env, &initial_owner);

        access_control::grant_role_no_auth(env, &manager, &MANAGER_ROLE, &initial_owner);

        env.storage().instance().set(&PaymentData::PaymentAsset(xlm), &true);
        env.storage().instance().set(&PaymentData::PaymentAsset(usdc), &true);
    }

    #[when_not_paused]
    pub fn deposit(env: Env, amount: i128, user_address: Address, asset: Address) -> Result<(i128,u64), PaymentError> {
        user_address.require_auth(); //ensure that the user owns this address
        Self::ensure_asset_is_supported(&env, &asset)?;

        if amount <= 0 {
            return Err(PaymentError::InvalidAmount);
        }

        let timestamp: u64 = env.ledger().timestamp();

        let token_client: TokenClient = token::Client::new(&env, &asset);

        token_client.transfer(&user_address, &env.current_contract_address(), &amount);

        let user_balance_key:PaymentData = PaymentData::Balance(user_address.clone(), asset.clone());
        let asset_balance_key:PaymentData = PaymentData::TotalDeposit(asset.clone());

        let current_user_balance: i128 = env
            .storage()
            .persistent()
            .get(&user_balance_key)
            .unwrap_or(0); //use persistent for user specific state

        let new_user_balance: i128 = current_user_balance
            .checked_add(amount)
            .ok_or(PaymentError::ArithmeticOverflow)?;

        let total_deposit : i128 = env
            .storage()
            .instance()
            .get(&asset_balance_key)
            .unwrap_or(0);

        let new_deposit_total: i128 = total_deposit
            .checked_add(amount)
            .ok_or(PaymentError::ArithmeticOverflow)?;

        env.storage().persistent().set(&asset_balance_key, &new_deposit_total);
        env.storage().persistent().set(&user_balance_key, &new_user_balance); 

        env.storage().instance().set(&LAST_DEPOSIT_TIMESTAMP, &timestamp);

        // Extend TTL (Time-To-Live) so the user's balance isn't archived
        // Extends to 30 days (~518,400 ledgers) if remaining TTL drops below ~7 
        env.storage().persistent().extend_ttl(&user_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);
        env.storage().persistent().extend_ttl(&asset_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        LogDeposit {
            user_address,
            asset_address: asset,
            amount,
            timestamp
        }.publish(&env);                                                                                                                                                                           

        Ok((new_deposit_total, timestamp))
    }

    pub fn get_total_deposit_by_asset(env: Env, asset: &Address) -> Result<i128, PaymentError>{
        Self::ensure_asset_is_supported(&env, asset)?;
        let key: PaymentData = PaymentData::TotalDeposit(asset.clone());

        let asset_balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        Ok(asset_balance)
    }

    pub fn get_user_asset_balance(env: Env, address: Address, asset: Address) -> Result<i128, PaymentError> {
        Self::ensure_asset_is_supported(&env, &asset)?;
        let key: PaymentData = PaymentData::Balance(address, asset);

        let user_deposit: i128 = env.storage().persistent().get(&key).unwrap_or(0);

        Ok(user_deposit)
    }

    pub fn get_last_deposit_timestamp(env: Env) -> u64{
        let last_deposit_timestamp: u64 = env.storage().instance().get(&LAST_DEPOSIT_TIMESTAMP).unwrap_or(0);
        last_deposit_timestamp
    }

    pub fn withdraw(
        env: Env, 
        amount: i128, 
        user_address: Address, 
        /*recipient: Address*/ 
        asset: Address
    ) -> Result<bool, PaymentError>{
        user_address.require_auth();
        Self::ensure_asset_is_supported(&env, &asset)?;

        if amount <= 0 {
            return Err(PaymentError::InvalidAmount);
        }

        let timestamp: u64 = env.ledger().timestamp();

        let user_balance_key: PaymentData = PaymentData::Balance(user_address.clone(), asset.clone());
        let asset_balance_key: PaymentData = PaymentData::TotalDeposit(asset.clone());

        let current_user_balance: i128 = env.storage().persistent().get(&user_balance_key).unwrap_or(0);
        let total_deposit_balance: i128 = env.storage().persistent().get(&asset_balance_key).unwrap_or(0);

        if amount > current_user_balance {
            return Err(PaymentError::AmountExceedsBalance);
        }

        let new_user_balance: i128 = current_user_balance.checked_sub(amount).ok_or(PaymentError::ArithmeticUnderflow)?;
        let new_asset_balance: i128 = total_deposit_balance.checked_sub(amount).ok_or(PaymentError::ArithmeticUnderflow)?;
        
        env.storage().persistent().set(&asset_balance_key, &new_asset_balance);
        env.storage().persistent().set(&user_balance_key, &new_user_balance);

        env.storage().persistent().extend_ttl(&user_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);
        env.storage().persistent().extend_ttl(&asset_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        let token_client: TokenClient = token::Client::new(&env, &asset);

        token_client.transfer(&env.current_contract_address(), &user_address, &amount);

        LogWithdraw{
            caller: user_address.clone(),
            recipient: user_address,
            asset_address: asset,
            amount,
            timestamp
        }.publish(&env);

        Ok(true)
    }

    pub fn withdraw_all(env: Env, user_address: Address, asset: &Address) -> Result<bool, PaymentError>{
        //TODO check if there are any scheduled payments and there amounts
        user_address.require_auth();
        Self::ensure_asset_is_supported(&env, asset)?;

        let user_balance_key: PaymentData = PaymentData::Balance(user_address.clone(), asset.clone());
        let asset_balance_key: PaymentData = PaymentData::TotalDeposit(asset.clone());

        let user_balance: i128 = env.storage().persistent().get(&user_balance_key).unwrap_or(0);
        if user_balance == 0 {
            return Err(PaymentError::AmountExceedsBalance);
        }

        let timestamp: u64 = env.ledger().timestamp();

        let total_deposit: i128 = env
            .storage()
            .persistent()
            .get(&asset_balance_key)
            .unwrap_or(0);

        let new_asset_balance: i128 = total_deposit
            .checked_sub(user_balance)
            .ok_or(PaymentError::ArithmeticUnderflow)?;

        env.storage().persistent().set(&asset_balance_key, &new_asset_balance);

        env.storage().persistent().set(&user_balance_key, &0_i128);

        env.storage().persistent().extend_ttl(&user_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);
        env.storage().persistent().extend_ttl(&asset_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        let token_client: TokenClient = token::Client::new(&env, asset);

        token_client.transfer(&env.current_contract_address(), user_address.clone(), &user_balance);

        LogWithdraw {
            caller: user_address.clone(),
            recipient: user_address,
            asset_address: asset.clone(),
            amount: user_balance,
            timestamp
        }.publish(&env);

        Ok(true)
    }

    pub fn pay(
        env: Env, 
        payer: Address, 
        asset_address: &Address, 
        recipient: Address, 
        amount: i128,
        reference: BytesN<16>
    ) ->Result<bool, PaymentError>{
        payer.require_auth();
        Self::ensure_asset_is_supported(&env, asset_address)?;

        if amount <= 0 {
            return Err(PaymentError::InvalidAmount);
        }

        let payment_key: PaymentData = PaymentData::Payment(reference.clone());

        if env.storage().persistent().has(&payment_key) {
            return Err(PaymentError::DuplicatePaymentRef);
        }

        let timestamp: u64 = env.ledger().timestamp();
        let user_balance_key: PaymentData = PaymentData::Balance(payer.clone(), asset_address.clone());
        let asset_balance_key: PaymentData = PaymentData::TotalDeposit(asset_address.clone());

        let user_balance: i128 = env.storage().persistent().get(&user_balance_key).unwrap_or(0);
        let asset_balance: i128 = env.storage().persistent().get(&asset_balance_key).unwrap_or(0);

        if user_balance == 0 {
            return Err(PaymentError::AmountExceedsBalance);
        }

        let new_user_balance: i128 = user_balance.checked_sub(amount).ok_or(PaymentError::ArithmeticUnderflow)?;
        let new_asset_balance: i128 = asset_balance.checked_sub(amount).ok_or(PaymentError::ArithmeticUnderflow)?;

        env.storage().persistent().set(&user_balance_key, &new_user_balance);
        env.storage().persistent().set(&asset_balance_key, &new_asset_balance);

        env.storage().persistent().extend_ttl(&user_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);
        env.storage().persistent().extend_ttl(&asset_balance_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        let new_payment_record: PaymentRecord = PaymentRecord {
            reference: reference.clone(),
            asset: asset_address.clone(),
            payer: payer.clone(),
            recipient: recipient.clone(),
            amount,
            timestamp
        };

        env.storage().persistent().set(&payment_key, &new_payment_record);
        env.storage().persistent().extend_ttl(&payment_key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        let token_client: TokenClient = token::Client::new(&env, asset_address);

        token_client.transfer(&env.current_contract_address(), recipient.clone(), &amount);

        LogPay{
            payer,
            asset_address: asset_address.clone(),
            recipient: recipient.clone(),
            amount: amount,
            timestamp
        }.publish(&env);

        Ok(true)

    }

    #[only_owner]
    pub fn add_supported_asset(env: &Env, user_address: Address, asset: Address) -> Result<bool, PaymentError> {
        let is_supported: bool = env.storage().persistent().get(&PaymentData::PaymentAsset(asset.clone())).unwrap_or(false);

        if is_supported {
            return Err(PaymentError::AssetAlreadySupported);
        }

        env.storage().persistent().set(&PaymentData::PaymentAsset(asset.clone()), &true);
        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        LogAssetAdded{
            caller: user_address.clone(),
            asset_address: asset,
            timestamp: env.ledger().timestamp()
        }.publish(env);
        
        Ok(true)
    }

    #[only_owner]
    pub fn discontinue_asset(env: &Env, user_address: Address, asset: Address) -> Result<bool, PaymentError>{
        let is_supported: bool = env.storage().instance().get(&PaymentData::PaymentAsset(asset.clone())).unwrap_or(false);
        if !is_supported{
            return Err(PaymentError::AssetNotActive);
        }

        env.storage().instance().set(&PaymentData::PaymentAsset(asset.clone()), &false);
        env.storage().instance().extend_ttl(MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        LogAssetDiscontinued{
            caller: user_address.clone(),
            asset: asset,
            timestamp: env.ledger().timestamp()
        }.publish(env);

        Ok(true)
    }   

    pub fn get_payment_by_ref(env: Env, reference: BytesN<16>) -> Option<PaymentRecord> {
        env.storage().persistent().get(&PaymentData::Payment(reference))
    }

    pub fn get_all_payments(/*env: &Env*/) {

    }

    pub fn get_all_payments_by_user(/*env: &Env, user_address: Address*/){

    }

    pub fn schedule_payment(/*env: &Env, asset:Address, amount: i128, due_date: u64*/){

    }

    pub fn cancel_scheduled_payment(/*env: &Env, reference: BytesN<32>*/){

    }

    //Internal helper functions

    fn ensure_asset_is_supported(env: &Env, asset: &Address) -> Result<(), PaymentError>{
        let is_supported_asset: bool = env
            .storage()
            .instance()
            .get(&PaymentData::PaymentAsset(asset.clone()))
            .unwrap_or(false);

        if is_supported_asset {
            Ok(())
        }else{
            Err(PaymentError::UnsupportedAsset)
        }
    }
}

#[contractimpl]
impl Pausable for Payment {
    fn paused(env: &Env) -> bool {
        pausable::paused(env)
    }

    #[only_owner]
    fn pause(env: &Env, _caller: Address) {
        pausable::pause(env);
    }

    #[only_owner]
    fn unpause(env: &Env, _caller: Address){
        pausable::unpause(env);
    }
}

#[contractimpl(contracttrait)]
impl Ownable for Payment {}

#[contractimpl(contracttrait)]
impl AccessControl for Payment {}

mod test;

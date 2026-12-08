#![no_std]

use soroban_sdk::{
    Address, 
    Env, 
    String, 
    Symbol, 
    Vec, 
    contract, 
    contracterror, 
    contractimpl, 
    contracttype, 
    contractevent,
    symbol_short, 
    vec
};

use stellar_access::ownable::{self as ownable, Ownable};
use stellar_access::access_control::{self as access_control, AccessControl};
use stellar_contract_utils::pausable::{self as pausable, Pausable};

use stellar_macros::{only_owner, only_role, only_admin, when_not_paused, when_paused};

#[contracttype]
pub enum PaymentData {
    Balance(Address),
    Admin(Address)
}

#[contracterror]
pub enum PaymentError {
    InvalidAmount = 1,
    InvalidAssetAddress = 2,
    InvalidUserAddress = 3,
}

#[contracterror]
pub enum PermissionError{
    IsAlreadyActive = 1,
    IsAlreadyPaused = 2
}

#[contracterror]
pub enum WithdrawalError {
    NoDeposit = 1,
    InvalidAmount = 2,
    AmountExceedsBalance  = 3
}

#[contractevent]
pub struct LogDeposit {
    #[topic]
    pub user_address: Address,
    /*token_address: Address, */
    pub amount: i128,
    pub new_user_balance: i128,
    pub total_deposits: i128,
    #[topic]
    pub timestamp: u64,
}

#[contractevent]
pub struct LogWithdraw{
    #[topic]
    caller: Address,
    recipient: Address,
    amount: i128,
    #[topic]
    timestamp: u64
}

const TOTAL_DEPOSIT: Symbol = symbol_short!("DEPOSIT");
const LAST_DEPOSIT_TIMESTAMP: Symbol = symbol_short!("TIMESTAMP");

const IS_ACTIVE: Symbol = symbol_short!("IS_ACTIVE");

const MANAGER_ROLE: Symbol = symbol_short!("manager");

const MAX_EXTENSION_TTL: u32 = 518_400;
const MIN_EXTENSION_TTL : u32 = 120_960;

#[contract]
pub struct Payment;

#[contractimpl]
impl Payment {
    pub fn __constructor(env: &Env, initial_owner: Address, manager: Address){
        ownable::set_owner(env, &initial_owner);
        access_control::set_admin(env, &initial_owner);

        access_control::grant_role_no_auth(env, &manager, &MANAGER_ROLE, &initial_owner);
    }

    #[when_not_paused]
    pub fn deposit(env: Env, amount: i128, user_address: Address, /*asset: Address*/) -> Result<(i128,u64), PaymentError> {
        user_address.require_auth(); //ensure that the user owns this address

        if amount <= 0 {
            return Err(PaymentError::InvalidAmount);
        }
        //amount here must be greator than zero
        //asset here should not be a personal address but a contract address of an asset or native asset(XLM)
        //use struct to record the users's deposits and total deposits
        //use custom errors to enforce conditions
        //record a deposit event that takes in parameters and values
        //can we make this an authenticated request?
        //which asset are we depositing: USDC or XLM?
        //can we strictly enforce the assets expected to be deposited?
        //can I give these custom errors some string value within the enum to make it human readable?
        //record the user's new balance in a map
        let last_deposit_timestamp: u64 = env.ledger().timestamp();
        let key:PaymentData = PaymentData::Balance(user_address.clone());

        let current_user_balance: i128 = env.storage().persistent().get(&key).unwrap_or(0); //use persistent for user specific state
        let new_user_balance: i128 = current_user_balance + amount;

        let mut total_deposit : i128 = env.storage().instance().get(&TOTAL_DEPOSIT).unwrap_or(0);
        total_deposit += amount;

        env.storage().instance().set(&TOTAL_DEPOSIT, &total_deposit);
        env.storage().persistent().set(&key, &new_user_balance); 

        env.storage().instance().set(&LAST_DEPOSIT_TIMESTAMP, &last_deposit_timestamp);

        // Extend TTL (Time-To-Live) so the user's balance isn't archived
        // Extends to 30 days (~518,400 ledgers) if remaining TTL drops below ~7 
        env.storage().persistent().extend_ttl(&key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        LogDeposit {
            user_address,
            amount,
            new_user_balance,
            total_deposits: total_deposit,
            timestamp: last_deposit_timestamp
        }.publish(&env);                                                                                                                                                                           

        Ok((total_deposit, last_deposit_timestamp))
    }

    #[when_not_paused]
    pub fn get_total_deposit(env: Env) -> u64 {
        let deposit: u64 = env.storage().instance().get(&TOTAL_DEPOSIT).unwrap_or(0);
        deposit
    }

    #[when_not_paused]
    pub fn get_user_deposit(env: Env, address: Address) -> i128 {
        address.require_auth();

        let key: PaymentData = PaymentData::Balance(address);

        let user_deposit: i128 = env.storage().persistent().get(&key).unwrap_or(0);

        user_deposit
    }

    #[when_not_paused]
    pub fn get_last_deposit_timestamp(env: Env) -> u64{
        let last_deposit_timestamp: u64 = env.storage().instance().get(&LAST_DEPOSIT_TIMESTAMP).unwrap_or(0);
        last_deposit_timestamp
    }

    #[when_not_paused]
    pub fn withdraw(env: Env, amount: i128, user_address: Address, /*recipient: Address*/) -> Result<bool, WithdrawalError>{
        user_address.require_auth();

        if amount <= 0 {
            return Err(WithdrawalError::InvalidAmount);
        }

        let key: PaymentData = PaymentData::Balance(user_address.clone());

        let mut current_user_balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let mut total_deposit_balance: i128 = env.storage().instance().get(&TOTAL_DEPOSIT).unwrap_or(0);
        
        let timestamp: u64 = env.ledger().timestamp();

        if amount > current_user_balance {
            return Err(WithdrawalError::AmountExceedsBalance);
        }

        current_user_balance -= amount;
        
        total_deposit_balance -= amount;

        env.storage().instance().set(&TOTAL_DEPOSIT, &total_deposit_balance);
        env.storage().persistent().set(&key, &current_user_balance);

        env.storage().persistent().extend_ttl(&key, MIN_EXTENSION_TTL, MAX_EXTENSION_TTL);

        LogWithdraw{
            caller: user_address.clone(),
            recipient: user_address,
            amount,
            timestamp
        }.publish(&env);

        Ok(true)

        //transfer the specified amount to the user
        //check if indeed this user address has deposited
        //check if the user has any withdrawable balance
        //use custom errors with human readable messages
        //check what to return
        //use mappings to check the user's deposits
    }

    #[when_not_paused]
    pub fn withdraw_all(env: Env, user_address: Address) -> Result<bool, WithdrawalError>{
        user_address.require_auth();

        let key: PaymentData = PaymentData::Balance(user_address.clone());
        let timestamp: u64 = env.ledger().timestamp();

        let mut user_balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if user_balance == 0 {
            return Err(WithdrawalError::AmountExceedsBalance);
        }

        user_balance  = 0;

        env.storage().persistent().set(&key, &user_balance);

        LogWithdraw {
            caller: user_address.clone(),
            recipient: user_address,
            amount: user_balance,
            timestamp
        }.publish(&env);

        Ok(true)
    }

    #[only_admin] //TODO use open zeppelling contracts pausable macros here
    pub fn emergency_pause(env: Env, /*address: Address*/) -> Result<bool, PermissionError>{
        //enforce admin permissions | roles
        //check if paused & throw 
        let mut is_active: bool = env.storage().instance().get(&IS_ACTIVE).unwrap_or(false);
        if !is_active {
            return Err(PermissionError::IsAlreadyPaused);
        }

        is_active = false;

        env.storage().instance().set(&IS_ACTIVE, &is_active);

        Ok(true)
    }

    pub fn un_pause(/*env: Env*/){

    }

    pub fn get_payment_id(/*env: Env, payment_id: u64*/){
        
    }

    pub fn cancel(/*env: Env, payment_id: u64*/){

    }

    pub fn hello(env: Env, to: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hello"), to]
    }
}

#[contractimpl(contracttrait)]
impl Ownable for Payment {}

#[contractimpl(contracttrait)]
impl AccessControl for Payment {}

mod test;

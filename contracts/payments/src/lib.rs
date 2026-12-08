#![no_std]

use soroban_sdk::{
    contract, 
    contractimpl, 
    contracterror,
    Address, 
    Env, 
    String, 
    Symbol, 
    Vec,
    symbol_short, 
    vec
};

#[contracterror]
pub enum PaymentError {
    InvalidAmount = 1,
    InvalidAssetAddress = 2
}

#[contracterror]
pub enum WithdrawalError {
    NoDeposit = 1,
    InvalidAmount = 2,
    WithdrawalLimitReached = 3
}

const TOTAL_DEPOSIT: Symbol = symbol_short!("DEPOSIT");
const LAST_DEPOSIT_TIMESTAMP: Symbol = symbol_short!("TIMESTAMP");

#[contract]
pub struct Payment;

#[contractimpl]
impl Payment {
    pub fn deposit(env: Env, amount: u64, user_address: Address, /*asset: Address*/) -> Result<(u64,u64), PaymentError> {
        user_address.require_auth();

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
        //can I give these custom errors some strign value within the enum to make it human readable?
        //record the user's new balance
        let last_deposit_timestamp: u64 = env.ledger().timestamp();
        let mut deposit : u64 = env.storage().instance().get(&TOTAL_DEPOSIT).unwrap_or(0);

        deposit += amount;

        env.storage().instance().set(&TOTAL_DEPOSIT, &deposit);
        env.storage().instance().set(&LAST_DEPOSIT_TIMESTAMP, &last_deposit_timestamp);

        Ok((deposit, last_deposit_timestamp))
    }

    pub fn get_total_deposit(env: Env) -> u64 {
        let deposit: u64 = env.storage().instance().get(&TOTAL_DEPOSIT).unwrap_or(0);
        deposit
    }

    pub fn get_user_deposit(env: Env, address: Address) -> Result<i128, PaymentError> {
        if !address.exists() {
            return Err(PaymentError::InvalidAssetAddress);
        }



        let deposit: i128 = env.storage().persistent().get(&TOTAL_DEPOSIT).unwrap_or(0);

        Ok(10)
    }

    pub fn get_last_deposit_timestamp(env: Env) -> u64{
        let last_deposit_timestamp: u64 = env.storage().instance().get(&LAST_DEPOSIT_TIMESTAMP).unwrap_or(0);
        last_deposit_timestamp
    }

    pub fn withdraw(env: Env, amount: u64, /*recipient: Address*/) -> Result<u64, WithdrawalError>{
        if amount <= 0 {
            return Err(WithdrawalError::InvalidAmount);
        }

        let timestamp: u64 = env.ledger().timestamp();

        Ok(timestamp)

        //transfer the specified amount to the user
        //check if indeed this user address has deposited
        //check if the user has any withdrawable balance
        //use custom errors with human readable messages
        //check what to return
        //use mappings to check the user's deposits
    }

    pub fn withdraw_all(/*env: Env, payment_id: u64*/){

    }

    pub fn get_payment_id(/*env: Env, payment_id: u64*/){
        
    }

    pub fn cancel(/*env: Env, payment_id: u64*/){

    }

    pub fn hello(env: Env, to: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hello"), to]
    }
}

mod test;

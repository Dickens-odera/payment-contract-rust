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

const AMOUNT: Symbol = symbol_short!("AMOUNT");
const LAST_DEPOSIT_TIMESTAMP: Symbol = symbol_short!("TIMESTAMP");

#[contract]
pub struct Payment;

#[contractimpl]
impl Payment {
    pub fn deposit(env: Env, amount: u64, /* asset: Address */) -> Result<(u64,u64), PaymentError> {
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
        let mut new_amount : u64 = env.storage().instance().get(&AMOUNT).unwrap_or(0);

        new_amount += amount;

        env.storage().instance().set(&AMOUNT, &new_amount);
        env.storage().instance().set(&LAST_DEPOSIT_TIMESTAMP, &last_deposit_timestamp);

        Ok((new_amount, last_deposit_timestamp))
    }

    pub fn get_amount(env: Env) -> u64 {
        let amount: u64 = env.storage().instance().get(&AMOUNT).unwrap_or(0);
        amount
    }

    pub fn get_last_deposit_timestamp(env: Env) -> u64{
        let last_deposit_timestamp: u64 = env.storage().instance().get(&LAST_DEPOSIT_TIMESTAMP).unwrap_or(0);
        last_deposit_timestamp
    }

    pub fn withdraw(env: Env, amount: u64, recipient: Address) -> Result<u64, WithdrawalError>{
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

    pub fn withdraw_all(env: Env, payment_id: u64){

    }

    pub fn get_payment_id(env: Env, payment_id: u64){
        
    }

    pub fn cancel(env: Env, payment_id: u64){

    }

    pub fn hello(env: Env, to: String) -> Vec<String> {
        vec![&env, String::from_str(&env, "Hello"), to]
    }
}

mod test;

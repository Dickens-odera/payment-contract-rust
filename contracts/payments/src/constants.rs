use soroban_sdk::{symbol_short, Symbol};

pub const LAST_DEPOSIT_TIMESTAMP: Symbol = symbol_short!("TIMESTAMP");

pub const MANAGER_ROLE: Symbol = symbol_short!("manager");

pub const MAX_EXTENSION_TTL: u32 = 518_400; //30 days

pub const MIN_EXTENSION_TTL: u32 = 120_960;

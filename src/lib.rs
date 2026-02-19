//! Helper library functions

use cosmwasm_std::Uint128;

pub fn calculate_reward(stake: u64, rate: u64, time: u64) -> Uint128 {
    Uint128::from(stake)
        .checked_mul(Uint128::from(rate))
        .and_then(|v| v.checked_mul(Uint128::from(time)))
        .unwrap_or_else(|| Uint128::zero())
}

pub fn validate_amount(amount: u64) -> bool {
    amount > 0 && amount < 1_000_000_000_000_000_000
}

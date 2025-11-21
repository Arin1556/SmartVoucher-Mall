#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Voucher {
    pub id: u64,
    pub owner: Address,
    pub amount: u128,
    pub is_redeemed: bool,
}

#[contracttype]
pub enum VoucherKey {
    Count,
    Record(u64),
}

#[contract]
pub struct SmartVoucherMall;

#[contractimpl]
impl SmartVoucherMall {
    pub fn issue_voucher(env: Env, to: Address, amount: u128) -> u64 {
        let mut count: u64 = env.storage().instance().get(&VoucherKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&VoucherKey::Count, &count);

        let v = Voucher {
            id: count,
            owner: to.clone(),
            amount,
            is_redeemed: false,
        };

        env.storage().instance().set(&VoucherKey::Record(count), &v);

        count
    }

    pub fn redeem_voucher(env: Env, voucher_id: u64, caller: Address) -> u128 {
        let mut v: Voucher = env
            .storage()
            .instance()
            .get(&VoucherKey::Record(voucher_id))
            .expect("voucher not found");

        assert!(v.owner == caller, "not owner");
        assert!(!v.is_redeemed, "already redeemed");

        v.is_redeemed = true;
        env.storage().instance().set(&VoucherKey::Record(voucher_id), &v);

        v.amount
    }

    pub fn view_voucher(env: Env, voucher_id: u64) -> Voucher {
        env.storage()
            .instance()
            .get(&VoucherKey::Record(voucher_id))
            .expect("voucher not found")
    }
}

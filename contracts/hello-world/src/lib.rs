
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, Vec,
};

#[contracterror]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SavingGoalError {
    GoalAlreadyOpen = 1,
    GoalNotFound = 2,
    InvalidAmount = 3,
    GoalNotReached = 4,
    GoalAlreadyWithdrawn = 5,
    EmptyName = 6,
}

#[contracttype]
#[derive(Clone)]
pub struct GoalData {
    pub owner: Address,
    pub name: soroban_sdk::String,
    pub target_amount: i128,
    pub saved_amount: i128,
    pub deposits: Vec<i128>,
    pub withdrawn: bool,
}

#[contracttype]
pub enum DataKey {
    Goal(Address),
}

#[contract]
pub struct SavingGoal;

#[contractimpl]
impl SavingGoal {
    // Tạo mục tiêu tiết kiệm mới cho người dùng.
    pub fn create_goal(
        env: Env,
        user: Address,
        name: soroban_sdk::String,
        target_amount: i128,
    ) -> Result<(), SavingGoalError> {
        user.require_auth();

        if name.is_empty() {
            return Err(SavingGoalError::EmptyName);
        }

        if target_amount <= 0 {
            return Err(SavingGoalError::InvalidAmount);
        }

        let key = DataKey::Goal(user.clone());

        if let Some(existing) = env.storage().persistent().get::<DataKey, GoalData>(&key) {
            if !existing.withdrawn {
                return Err(SavingGoalError::GoalAlreadyOpen);
            }
        }

        let deposits: Vec<i128> = Vec::new(&env);

        let goal = GoalData {
            owner: user.clone(),
            name,
            target_amount,
            saved_amount: 0,
            deposits,
            withdrawn: false,
        };

        env.storage().persistent().set(&key, &goal);

        Ok(())
    }

    // Thay đổi tên hoặc số tiền mục tiêu của chính người tạo.
    pub fn update_goal(
        env: Env,
        user: Address,
        name: soroban_sdk::String,
        target_amount: i128,
    ) -> Result<(), SavingGoalError> {
        user.require_auth();

        if name.is_empty() {
            return Err(SavingGoalError::EmptyName);
        }

        if target_amount <= 0 {
            return Err(SavingGoalError::InvalidAmount);
        }

        let key = DataKey::Goal(user.clone());

        let mut goal: GoalData = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(SavingGoalError::GoalNotFound)?;

        if goal.withdrawn {
            return Err(SavingGoalError::GoalAlreadyWithdrawn);
        }

        goal.name = name;
        goal.target_amount = target_amount;

        env.storage().persistent().set(&key, &goal);

        Ok(())
    }

    // Nạp tiền vào mục tiêu và ghi nhận từng khoản nạp.
    pub fn deposit(
        env: Env,
        user: Address,
        amount: i128,
    ) -> Result<(), SavingGoalError> {
        user.require_auth();

        if amount <= 0 {
            return Err(SavingGoalError::InvalidAmount);
        }

        let key = DataKey::Goal(user.clone());

        let mut goal: GoalData = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(SavingGoalError::GoalNotFound)?;

        if goal.withdrawn {
            return Err(SavingGoalError::GoalAlreadyWithdrawn);
        }

        goal.saved_amount += amount;
        goal.deposits.push_back(amount);

        env.storage().persistent().set(&key, &goal);

        Ok(())
    }

    // Rút toàn bộ số tiền đã tiết kiệm khi đạt mục tiêu.
    pub fn withdraw(
        env: Env,
        user: Address,
    ) -> Result<i128, SavingGoalError> {
        user.require_auth();

        let key = DataKey::Goal(user.clone());

        let mut goal: GoalData = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(SavingGoalError::GoalNotFound)?;

        if goal.withdrawn {
            return Err(SavingGoalError::GoalAlreadyWithdrawn);
        }

        if goal.saved_amount < goal.target_amount {
            return Err(SavingGoalError::GoalNotReached);
        }

        let amount = goal.saved_amount;
        goal.withdrawn = true;

        env.storage().persistent().set(&key, &goal);

        Ok(amount)
    }

    // Xem mục tiêu và toàn bộ thông tin tiết kiệm của người dùng.
    pub fn get_goal(
        env: Env,
        user: Address,
    ) -> Option<GoalData> {
        let key = DataKey::Goal(user);

        env.storage().persistent().get(&key)
    }
}

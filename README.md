# Project Title

**SavingGoal – Blockchain-Based Personal Savings Goal Tracker**

## Project Description

SavingGoal is a blockchain-based savings goal application built on Stellar using Soroban smart contracts. It helps users stay motivated to save money for personal goals, such as purchasing a laptop, by recording their savings progress and enforcing predefined saving conditions through a smart contract.

The project allows users to create a savings goal, record deposits, monitor their accumulated savings, and withdraw their recorded savings once the target amount has been reached.

## Project Vision

SavingGoal aims to encourage better saving habits by providing a transparent and reliable way to track personal savings goals. By recording savings activities on the blockchain and enforcing withdrawal conditions through smart contracts, the project helps users stay committed to their financial goals and reduces the temptation to withdraw money before reaching the target.

## Key Features

- **Create Savings Goal:** Create a personal savings goal with a name and target amount.
- **Update Savings Goal:** Change the goal name and target amount.
- **Deposit Tracking:** Record deposits and automatically update the total saved amount.
- **Withdrawal Restriction:** Prevent withdrawals before the target amount is reached.
- **One-Time Withdrawal:** Allow the user to withdraw the recorded amount only once after reaching the target.
- **Transparent Progress Tracking:** Anyone can view a user's savings goal, total saved amount, deposit history, and withdrawal status.
- **User Authorization:** Require the goal owner's authorization for operations that modify their savings data.

## Usage Instructions

1. **Create a Goal:** The user creates a savings goal by providing a goal name and target amount.
2. **Update the Goal:** The owner can update the goal name or target amount while the goal remains active.
3. **Deposit Savings:** The owner records deposits to increase the saved amount. Each deposit is added to the deposit history.
4. **Check Progress:** Anyone can query the goal to view its name, target amount, saved amount, deposit history, and withdrawal status.
5. **Withdraw Savings:** The owner can withdraw the recorded amount only when the saved amount is equal to or greater than the target amount.
6. **Complete the Goal:** After withdrawal, the goal is marked as withdrawn, preventing further deposits or withdrawals to the completed goal.

## Future Scope

- Integrate token transfers to support actual deposits and withdrawals instead of recording amounts only.
- Develop a user-friendly web interface for creating goals, depositing, and monitoring savings progress.
- Support multiple savings goals per user.
- Add deadline-based savings goals.
- Introduce notifications and reminders to encourage users to save consistently.
- Implement additional financial tracking and savings analytics.

## Technology Stack

- **Rust:** Programming language used to develop the smart contract.
- **Soroban SDK (v29):** Smart contract development framework for Stellar.
- **Stellar Blockchain (Testnet):** Network used to deploy and interact with the contract.
- **Stellar CLI:** Command-line tool for deploying and invoking smart contract functions.

## Contract Detail

- **Contract ID:** [Your Contract ID]
- **Deployer:** [Your Deployer Address]

![Contract on Stellar Expert](image.png)

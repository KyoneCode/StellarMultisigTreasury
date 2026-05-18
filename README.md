# Stellar Multisig Treasury (Uang Kas Kelompok)
ID Smart Contract: CDXINJS56ZNHGHKCR5SDFM6KJOFTQ3VHGANX45TNVJP757POFEJH4WG4

**Stellar Multisig Treasury** - Blockchain-Based Decentralized Group Fund Management

## Project Description

Stellar Multisig Treasury (Uang Kas Kelompok) is a decentralized smart contract solution built on the Stellar blockchain using the Soroban SDK. It provides a secure, transparent, and trustless platform for managing community funds, project budgets, or neighborhood (RT) treasuries. 

By utilizing a **2-of-3 multi-signature (multisig) consensus**, the contract ensures that no single treasurer has absolute control over the funds. Withdrawals can only be executed when a minimum of two out of three authorized committee members approve the proposal, eliminating single points of failure and preventing fund mismanagement.

## Project Vision

Our vision is to revolutionize community fund management by:

- **Decentralizing Trust**: Moving group funds from personal bank accounts to a transparent, shared blockchain environment.
- **Ensuring Accountability**: Empowering communities by requiring multiple approvals for any fund disbursement.
- **Guaranteeing Transparency**: Providing a permanent, tamper-proof ledger of all deposits, proposals, and withdrawals that any community member can audit.
- **Automating Execution**: Leveraging smart contracts to automatically release funds only when strict conditions are met, eliminating manual administrative bottlenecks.

We envision a future where community treasuries are fully transparent, secure, and collectively governed.

## Key Features

### 1. **Secure Fund Deposits**
- Anyone (members, donors, or residents) can securely deposit supported tokens (e.g., XLM, USDC) into the contract.
- Funds are locked safely within the contract's address, not tied to a single individual's wallet.

### 2. **Transparent Withdrawal Proposals**
- Authorized members can create withdrawal proposals for group needs (e.g., "Buying community event supplies").
- Specify the recipient address, exact amount, and description for complete transparency.
- Automated ID generation for tracking each proposal.

### 3. **2-of-3 Multi-Signature Approval**
- Cryptographically enforces that at least 2 out of 3 authorized members must approve a proposal before any funds are moved.
- Prevents unilateral decisions and protects against compromised individual wallets.

### 4. **Automated Fund Disbursement**
- Once the required approval threshold (2/3) is reached, the smart contract automatically transfers the funds to the designated recipient.
- No manual transfer is required by an "admin", ensuring immediate execution upon consensus.

### 5. **Stellar Network Integration**
- Leverages the high speed and near-zero transaction fees of the Stellar network.
- Built using the modern, Rust-based Soroban Smart Contract SDK.
- Seamlessly integrates with Stellar's native assets and stablecoins.

## Contract Details

- **Contract Address:** `CBLU4IUASQ4WUMOXBFLZRSBBLILGOH33GS4LUPKFBCCCMJCDQNMF7G2M`  
  *(Note: Update this with your actual deployed treasury contract address)*

## Future Scope

### Short-Term Enhancements
1. **Dynamic Thresholds**: Support for customizable `M-of-N` multisig configurations (e.g., 3-of-5, or 4-of-7) as the community grows.
2. **Multi-Token Support**: Ability to hold and manage multiple different assets (XLM, USDC, EURC) within the same treasury.
3. **Member Management**: Admin functions to propose and vote on adding or replacing committee members.

### Medium-Term Development
4. **Frontend Dashboard**: A comprehensive web UI for community members to track treasury balances and vote on proposals.
5. **Recurring Payments**: Smart contract support for automated, approved recurring payments (e.g., monthly hosting fees or community subscriptions).
6. **Proposal Expiration**: Auto-canceling proposals that do not reach consensus within a specified timeframe.

### Long-Term Vision
7. **DAO Governance**: Transitioning from a simple multisig to a fully-fledged Decentralized Autonomous Organization (DAO) where token holders can vote.
8. **Yield Generation**: Safely routing idle treasury funds into low-risk DeFi protocols to earn interest for the community.
9. **Off-Chain Notifications**: Discord/Telegram bot integrations to alert members when a new proposal is created or a signature is required.

---

## Technical Requirements

- Soroban SDK
- Rust programming language
- Stellar blockchain network

## Getting Started

Deploy the smart contract to Stellar's Soroban network and interact with it using the core treasury functions:

* `init()` - Initialize the contract by setting the 3 authorized member addresses and the token address.
* `deposit()` - Transfer tokens into the community treasury.
* `propose_withdrawal()` - Create a new request to withdraw funds for a specific purpose.
* `approve()` - Sign and approve an existing proposal. Funds auto-disburse upon reaching the required signatures.
* `get_proposal()` - View the real-time status and approval count of a specific proposal.

---

**Stellar Multisig Treasury** - Securing Community Funds Through Transparent Consensus.

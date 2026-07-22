#![no_std]

// PayLock Escrow — Soroban smart contract
//
// MVP flow this contract implements:
//   1. Client funds an escrow for a specific freelancer (locks USDC/token in contract)
//   2. Freelancer marks the work as delivered
//   3. Client releases payment (token transfers from contract -> freelancer)
//
// This directly maps to the CORE FEATURE described in the PayLock Escrow idea.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env,
    Symbol,
};

/// Storage key used to store the single active Escrow struct for this contract instance.
/// A production version would key escrows by an id to support many concurrent jobs;
/// for the MVP demo we keep one escrow per deployed contract instance for simplicity.
const ESCROW_KEY: Symbol = symbol_short!("ESCROW");

/// Possible lifecycle states of an escrow.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub enum EscrowStatus {
    Funded,
    Delivered,
    Released,
}

/// The data stored on-chain describing a single escrow agreement.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Escrow {
    pub client: Address,
    pub freelancer: Address,
    pub token: Address,
    pub amount: i128,
    pub status: EscrowStatus,
}

/// Errors that can be returned by contract calls.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// No escrow has been created yet on this contract instance.
    NotFound = 1,
    /// Attempted to fund an escrow that already exists.
    AlreadyExists = 2,
    /// Caller tried to perform an action while the escrow was in the wrong state.
    InvalidState = 3,
    /// Amount supplied was zero or negative.
    InvalidAmount = 4,
}

#[contract]
pub struct PaylockEscrowContract;

#[contractimpl]
impl PaylockEscrowContract {
    /// Client funds a new escrow for a given freelancer.
    ///
    /// User action:  Client clicks "Hire & Fund" in the frontend.
    /// On-chain action: Contract requires the client's authorization, transfers
    ///                   `amount` of `token` from the client to the contract's own
    ///                   address, and stores a new Escrow record with status Funded.
    /// Result: Funds are now held by the contract, not by either party.
    pub fn fund_escrow(
        env: Env,
        client: Address,
        freelancer: Address,
        token: Address,
        amount: i128,
    ) -> Result<(), Error> {
        // Only the client can authorize locking their own funds.
        client.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        // Prevent overwriting an existing, unresolved escrow.
        if env.storage().instance().has(&ESCROW_KEY) {
            return Err(Error::AlreadyExists);
        }

        // Move tokens from the client into the contract's custody.
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&client, &env.current_contract_address(), &amount);

        let escrow = Escrow {
            client,
            freelancer,
            token,
            amount,
            status: EscrowStatus::Funded,
        };

        env.storage().instance().set(&ESCROW_KEY, &escrow);
        // Keep the instance entry alive for a reasonable window (ledgers).
        env.storage().instance().extend_ttl(50, 100);

        Ok(())
    }

    /// Freelancer marks the work as delivered.
    ///
    /// User action:  Freelancer clicks "Mark Delivered" in the frontend.
    /// On-chain action: Contract requires the freelancer's authorization and checks
    ///                   the escrow is currently Funded, then updates status to Delivered.
    /// Result: Client is now able to release payment.
    pub fn mark_delivered(env: Env, freelancer: Address) -> Result<(), Error> {
        freelancer.require_auth();

        let mut escrow: Escrow = env
            .storage()
            .instance()
            .get(&ESCROW_KEY)
            .ok_or(Error::NotFound)?;

        if escrow.freelancer != freelancer {
            return Err(Error::InvalidState);
        }
        if escrow.status != EscrowStatus::Funded {
            return Err(Error::InvalidState);
        }

        escrow.status = EscrowStatus::Delivered;
        env.storage().instance().set(&ESCROW_KEY, &escrow);
        env.storage().instance().extend_ttl(50, 100);

        Ok(())
    }

    /// Client releases payment to the freelancer.
    ///
    /// User action:  Client clicks "Release Payment" in the frontend.
    /// On-chain action: Contract requires the client's authorization, checks the
    ///                   escrow is Delivered, transfers `amount` of `token` from the
    ///                   contract to the freelancer, and marks the escrow Released.
    /// Result: Freelancer receives funds instantly and on-chain, with no
    ///         intermediary holding period.
    pub fn release_payment(env: Env, client: Address) -> Result<(), Error> {
        client.require_auth();

        let mut escrow: Escrow = env
            .storage()
            .instance()
            .get(&ESCROW_KEY)
            .ok_or(Error::NotFound)?;

        if escrow.client != client {
            return Err(Error::InvalidState);
        }
        if escrow.status != EscrowStatus::Delivered {
            return Err(Error::InvalidState);
        }

        let token_client = token::Client::new(&env, &escrow.token);
        token_client.transfer(
            &env.current_contract_address(),
            &escrow.freelancer,
            &escrow.amount,
        );

        escrow.status = EscrowStatus::Released;
        env.storage().instance().set(&ESCROW_KEY, &escrow);
        env.storage().instance().extend_ttl(50, 100);

        Ok(())
    }

    /// Read-only: fetch the current escrow record, if one exists.
    ///
    /// User action:  Frontend loads and calls this on page load / after each action.
    /// On-chain action: None (simulation-only read).
    /// Result: UI can render the current status (Funded / Delivered / Released).
    pub fn get_escrow(env: Env) -> Result<Escrow, Error> {
        env.storage()
            .instance()
            .get(&ESCROW_KEY)
            .ok_or(Error::NotFound)
    }
}

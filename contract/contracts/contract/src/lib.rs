#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, Address, Env, Map, Symbol, Vec,
};

// ─── Storage Keys ────────────────────────────────────────────────────────────

const ADMIN: Symbol        = symbol_short!("ADMIN");
const TOUR_SEQ: Symbol     = symbol_short!("TOUR_SEQ");

// ─── Data Structures ─────────────────────────────────────────────────────────

/// Status of a tour session
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum TourStatus {
    Active,
    Completed,
    Cancelled,
}

/// A single tour session created by a guide
#[contracttype]
#[derive(Clone)]
pub struct Tour {
    pub id: u64,
    pub guide: Address,
    pub token: Address,       // XLM or any SEP-41 token
    pub name: soroban_sdk::String,
    pub status: TourStatus,
    pub total_tips: i128,
    pub passenger_count: u32,
}

/// A tip record — one per (tour, passenger) pair
#[contracttype]
#[derive(Clone)]
pub struct TipRecord {
    pub passenger: Address,
    pub amount: i128,
    pub ledger: u32,          // ledger timestamp for provenance
}

// ─── Storage Helpers ─────────────────────────────────────────────────────────

fn tour_key(id: u64) -> (Symbol, u64) {
    (symbol_short!("TOUR"), id)
}

fn tips_key(tour_id: u64) -> (Symbol, u64) {
    (symbol_short!("TIPS"), tour_id)
}

// ─── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct TourTipContract;

#[contractimpl]
impl TourTipContract {

    // ── Admin / Initialisation ──────────────────────────────────────────────

    /// Deploy and set the contract admin once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&TOUR_SEQ, &0u64);
    }

    // ── Guide Actions ───────────────────────────────────────────────────────

    /// Guide registers a new tour before departure.
    /// Returns the new tour id.
    pub fn create_tour(
        env: Env,
        guide: Address,
        token: Address,
        name: soroban_sdk::String,
    ) -> u64 {
        guide.require_auth();

        let id: u64 = env.storage().instance().get(&TOUR_SEQ).unwrap_or(0) + 1;
        env.storage().instance().set(&TOUR_SEQ, &id);

        let tour = Tour {
            id,
            guide: guide.clone(),
            token,
            name,
            status: TourStatus::Active,
            total_tips: 0,
            passenger_count: 0,
        };

        env.storage().persistent().set(&tour_key(id), &tour);

        // initialise empty tip list
        let tips: Vec<TipRecord> = Vec::new(&env);
        env.storage().persistent().set(&tips_key(id), &tips);

        env.events().publish(
            (symbol_short!("tour_new"), guide),
            id,
        );

        id
    }

    /// Guide marks tour complete — no more tips accepted after this.
    pub fn complete_tour(env: Env, guide: Address, tour_id: u64) {
        guide.require_auth();

        let mut tour: Tour = env
            .storage()
            .persistent()
            .get(&tour_key(tour_id))
            .expect("tour not found");

        assert!(tour.guide == guide, "only the guide can complete this tour");
        assert!(tour.status == TourStatus::Active, "tour is not active");

        tour.status = TourStatus::Completed;
        env.storage().persistent().set(&tour_key(tour_id), &tour);

        env.events().publish(
            (symbol_short!("tour_done"), guide),
            tour_id,
        );
    }

    /// Guide cancels a tour (no tips collected yet, or refunds handled off-chain).
    pub fn cancel_tour(env: Env, guide: Address, tour_id: u64) {
        guide.require_auth();

        let mut tour: Tour = env
            .storage()
            .persistent()
            .get(&tour_key(tour_id))
            .expect("tour not found");

        assert!(tour.guide == guide, "only the guide can cancel this tour");
        assert!(tour.status == TourStatus::Active, "tour is not active");

        tour.status = TourStatus::Cancelled;
        env.storage().persistent().set(&tour_key(tour_id), &tour);
    }

    // ── Passenger Actions ───────────────────────────────────────────────────

    /// Passenger tips a guide right after tour completion.
    /// Transfers `amount` of the tour token from passenger → guide.
    pub fn tip(
        env: Env,
        passenger: Address,
        tour_id: u64,
        amount: i128,
    ) {
        passenger.require_auth();
        assert!(amount > 0, "tip amount must be positive");

        let mut tour: Tour = env
            .storage()
            .persistent()
            .get(&tour_key(tour_id))
            .expect("tour not found");

        assert!(
            tour.status == TourStatus::Completed,
            "tour must be completed before tipping"
        );

        // Transfer token from passenger to guide via SEP-41 token interface
        let token_client = token::Client::new(&env, &tour.token);
        token_client.transfer(&passenger, &tour.guide, &amount);

        // Record the tip
        let record = TipRecord {
            passenger: passenger.clone(),
            amount,
            ledger: env.ledger().sequence(),
        };

        let mut tips: Vec<TipRecord> = env
            .storage()
            .persistent()
            .get(&tips_key(tour_id))
            .unwrap_or_else(|| Vec::new(&env));

        tips.push_back(record);
        env.storage().persistent().set(&tips_key(tour_id), &tips);

        // Update tour aggregate stats
        tour.total_tips += amount;
        tour.passenger_count += 1;
        env.storage().persistent().set(&tour_key(tour_id), &tour);

        env.events().publish(
            (symbol_short!("tip_sent"), passenger),
            (tour_id, amount),
        );
    }

    // ── Read-Only Views ─────────────────────────────────────────────────────

    /// Fetch tour metadata + aggregated tip stats.
    pub fn get_tour(env: Env, tour_id: u64) -> Tour {
        env.storage()
            .persistent()
            .get(&tour_key(tour_id))
            .expect("tour not found")
    }

    /// Fetch the full tip list for a tour.
    pub fn get_tips(env: Env, tour_id: u64) -> Vec<TipRecord> {
        env.storage()
            .persistent()
            .get(&tips_key(tour_id))
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Fetch the current admin address.
    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&ADMIN)
            .expect("not initialized")
    }
}

// ─── Unit Tests ───────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation},
        Address, Env, IntoVal,
    };

    #[test]
    fn test_full_tip_flow() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, TourTipContract);
        let client = TourTipContractClient::new(&env, &contract_id);

        let admin    = Address::generate(&env);
        let guide    = Address::generate(&env);
        let passenger = Address::generate(&env);

        // Deploy a test token (native-like)
        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());
        let token_client = soroban_sdk::token::StellarAssetClient::new(&env, &token_id);

        // Mint tokens to passenger
        token_client.mint(&passenger, &1000);

        // Init contract
        client.initialize(&admin);

        // Guide creates a tour
        let tour_id = client.create_tour(
            &guide,
            &token_id,
            &soroban_sdk::String::from_str(&env, "Jaipur Old City Walk"),
        );
        assert_eq!(tour_id, 1);

        // Guide completes the tour
        client.complete_tour(&guide, &tour_id);

        // Verify status
        let tour = client.get_tour(&tour_id);
        assert!(tour.status == TourStatus::Completed);

        // Passenger tips
        client.tip(&passenger, &tour_id, &250);

        // Verify aggregation
        let updated = client.get_tour(&tour_id);
        assert_eq!(updated.total_tips, 250);
        assert_eq!(updated.passenger_count, 1);

        // Verify tip records
        let tips = client.get_tips(&tour_id);
        assert_eq!(tips.len(), 1);
    }

    #[test]
    #[should_panic(expected = "tour must be completed before tipping")]
    fn test_cannot_tip_active_tour() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, TourTipContract);
        let client = TourTipContractClient::new(&env, &contract_id);

        let admin    = Address::generate(&env);
        let guide    = Address::generate(&env);
        let passenger = Address::generate(&env);
        let token_admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract(token_admin.clone());

        client.initialize(&admin);

        let tour_id = client.create_tour(
            &guide,
            &token_id,
            &soroban_sdk::String::from_str(&env, "Amer Fort Sunrise"),
        );

        // Should panic — tour still Active
        client.tip(&passenger, &tour_id, &100);
    }
}
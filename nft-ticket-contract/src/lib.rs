#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Bytes, BytesN, Env,
    String, Vec, symbol_short,
};/// Contract errors
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidRoyaltyPercent = 1,
    NotOwner = 2,
    WrongStage = 3,
    InvalidTier = 4,
    NoTicketsLeft = 5,
    NotTicketOwner = 6,
    TicketUsed = 7,
    TicketNotForSale = 8,
    InvalidPerk = 9,
    PerkExpired = 10,
    InsufficientTier = 11,
    PerkNotAvailable = 12,
    AlreadyRedeemed = 13,
    TierNotSoldOut = 14,
    NoBalance = 15,
    EventNotClosed = 16,
    NoRewards = 17,
    TicketNotFound = 18,
    InvalidDiscount = 19,
    TicketNotTransferable = 20,
    TicketNotValid = 21,
    Overflow = 22,
    NotOnWaitlist = 23,
}

/// Event stages representing the lifecycle of an event
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Stage {
    Prep = 0,
    Active = 1,
    CheckinOpen = 2,
    Cancelled = 3,
    Closed = 4,
}

/// Status of individual tickets
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum TicketStatus {
    Valid = 0,
    Used = 1,
    AvailableForSale = 2,
    Transferred = 3,
}

/// Ticket tier with different pricing and perks
#[contracttype]
#[derive(Clone, Debug)]
pub struct TicketTier {
    pub name: String,
    pub price: i128,
    pub max_supply: u32,
    pub remaining: u32,
    pub perks: Vec<String>,
    pub transferable: bool,
}

/// Represents a single ticket NFT
#[contracttype]
#[derive(Clone, Debug)]
pub struct Ticket {
    pub ticket_id: u64,
    pub tier_id: u32,
    pub resale_price: i128,
    pub status: TicketStatus,
    pub owner: Address,
    pub original_price: i128,
    pub mint_timestamp: u64,
    pub use_timestamp: u64,
    pub metadata_uri: String,
}

/// Event metadata and information
#[contracttype]
#[derive(Clone, Debug)]
pub struct EventMetadata {
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub venue: String,
    pub event_date: u64,
    pub event_end_date: u64,
    pub image_uri: String,
    pub organizer_info: String,
}

/// Perks that can be redeemed by ticket holders
#[contracttype]
#[derive(Clone, Debug)]
pub struct Perk {
    pub perk_id: u32,
    pub name: String,
    pub description: String,
    pub available_quantity: u32,
    pub redeemed_count: u32,
    pub tier_requirement: u32,
    pub expiry_date: u64,
}

/// Waitlist entry for sold-out events
#[contracttype]
#[derive(Clone, Debug)]
pub struct WaitlistEntry {
    pub user: Address,
    pub tier_id: u32,
    pub timestamp: u64,
    pub max_price: i128,
}

/// Storage keys
#[contracttype]
pub enum DataKey {
    Owner,
    Metadata,
    Stage,
    IsCancelled,
    TotalTickets,
    NextTicketId,
    RoyaltyPercent,
    Token,
    Ticket(u64),
    UserTicketIds(Address),
    Balance(Address),
    UserRefunded(Address),
    ApprovedBuyer(u64, Address),
    Tier(u32),
    TierCount,
    Perk(u32),
    PerkCount,
    UserPerks(Address, u32),
    Waitlist(u32),
    AttendanceProof(u64),
    EarlyBirdDiscount,
    EarlyBirdExpiry,
    ReferralRewards(Address),
    EventRevenue,
}

#[contract]
pub struct EventTicketContract;

#[contractimpl]
impl EventTicketContract {
    /// Initialize the event contract with metadata and configuration
    /// 
    /// # Arguments
    /// * `owner` - The event organizer address
    /// * `metadata` - Event details (name, venue, dates, etc.)
    /// * `royalty_percent` - Percentage royalty on secondary sales (0-100)
    /// * `token` - Token contract address for payments
    pub fn initialize(
        env: Env,
        owner: Address,
        metadata: EventMetadata,
        royalty_percent: u32,
        token: Address,
    ) -> Result<(), Error> {
        if royalty_percent > 100 {
            return Err(Error::InvalidRoyaltyPercent);
        }

        env.storage().persistent().set(&DataKey::Owner, &owner);
        env.storage().persistent().set(&DataKey::Metadata, &metadata);
        env.storage().persistent().set(&DataKey::Stage, &Stage::Prep);
        env.storage().persistent().set(&DataKey::IsCancelled, &false);
        env.storage().persistent().set(&DataKey::NextTicketId, &0u64);
        env.storage().persistent().set(&DataKey::RoyaltyPercent, &royalty_percent);
        env.storage().persistent().set(&DataKey::Token, &token);
        env.storage().persistent().set(&DataKey::TierCount, &0u32);
        env.storage().persistent().set(&DataKey::PerkCount, &0u32);
        env.storage().persistent().set(&DataKey::TotalTickets, &0u32);
        env.storage().persistent().set(&DataKey::EventRevenue, &0i128);

        env.events().publish(
            (symbol_short!("init"), symbol_short!("event")),
            metadata.name.clone()
        );

        Ok(())
    }

    /// Add a ticket tier with specific pricing and perks
    /// 
    /// # Arguments
    /// * `name` - Tier name (e.g., "VIP", "General Admission")
    /// * `price` - Price in tokens
    /// * `max_supply` - Maximum number of tickets in this tier
    /// * `perks` - List of perk descriptions
    /// * `transferable` - Whether tickets can be resold
    pub fn add_tier(
        env: Env,
        caller: Address,
        name: String,
        price: i128,
        max_supply: u32,
        perks: Vec<String>,
        transferable: bool,
    ) -> Result<u32, Error> {
        caller.require_auth();
        Self::require_owner(&env, &caller)?;
        Self::require_stage(&env, Stage::Prep)?;

        let tier_count: u32 = env.storage().persistent().get(&DataKey::TierCount).unwrap_or(0);
        let tier_id = tier_count;

        let tier = TicketTier {
            name: name.clone(),
            price,
            max_supply,
            remaining: max_supply,
            perks,
            transferable,
        };

        env.storage().persistent().set(&DataKey::Tier(tier_id), &tier);
        env.storage().persistent().set(&DataKey::TierCount, &tier_count.checked_add(1).ok_or(Error::Overflow)?);

        let total: u32 = env.storage().persistent().get(&DataKey::TotalTickets).unwrap_or(0);
        env.storage().persistent().set(&DataKey::TotalTickets, &total.checked_add(max_supply).ok_or(Error::Overflow)?);

        env.events().publish(
            (symbol_short!("tier"), symbol_short!("add")),
            (tier_id, name)
        );

        Ok(tier_id)
    }

    /// Add a redeemable perk for ticket holders
    /// 
    /// # Arguments
    /// * `name` - Perk name
    /// * `description` - Detailed description
    /// * `quantity` - Available quantity
    /// * `tier_requirement` - Minimum tier ID required to redeem
    /// * `expiry_date` - Unix timestamp when perk expires
    pub fn add_perk(
        env: Env,
        caller: Address,
        name: String,
        description: String,
        quantity: u32,
        tier_requirement: u32,
        expiry_date: u64,
    ) -> Result<u32, Error> {
        caller.require_auth();
        Self::require_owner(&env, &caller)?;

        let perk_count: u32 = env.storage().persistent().get(&DataKey::PerkCount).unwrap_or(0);
        let perk_id = perk_count;

        let perk = Perk {
            perk_id,
            name: name.clone(),
            description,
            available_quantity: quantity,
            redeemed_count: 0,
            tier_requirement,
            expiry_date,
        };

        env.storage().persistent().set(&DataKey::Perk(perk_id), &perk);
        env.storage().persistent().set(&DataKey::PerkCount, &perk_count.checked_add(1).ok_or(Error::Overflow)?);

        env.events().publish(
            (symbol_short!("perk"), symbol_short!("add")),
            (perk_id, name)
        );

        Ok(perk_id)
    }

    /// Set early bird discount for limited time
    /// 
    /// # Arguments
    /// * `discount_percent` - Discount percentage (0-100)
    /// * `expiry_timestamp` - When discount expires
    pub fn set_early_bird(
        env: Env,
        caller: Address,
        discount_percent: u32,
        expiry_timestamp: u64,
    ) -> Result<(), Error> {
        caller.require_auth();
        Self::require_owner(&env, &caller)?;

        if discount_percent > 100 {
            return Err(Error::InvalidDiscount);
        }

        env.storage().persistent().set(&DataKey::EarlyBirdDiscount, &discount_percent);
        env.storage().persistent().set(&DataKey::EarlyBirdExpiry, &expiry_timestamp);

        env.events().publish(
            (symbol_short!("early"), symbol_short!("bird")),
            discount_percent
        );

        Ok(())
    }

    /// Purchase a ticket from a specific tier
    /// 
    /// # Arguments
    /// * `buyer` - Address purchasing the ticket
    /// * `tier_id` - Tier to purchase from
    /// * `referrer` - Optional referrer for 5% commission
    /// 
    /// # Returns
    /// The newly minted ticket ID
    pub fn buy_ticket(
        env: Env,
        buyer: Address,
        tier_id: u32,
        referrer: Option<Address>,
    ) -> Result<u64, Error> {
        buyer.require_auth();
        Self::require_stage(&env, Stage::Active)?;

        let mut tier: TicketTier = env
            .storage()
            .persistent()
            .get(&DataKey::Tier(tier_id))
            .ok_or(Error::InvalidTier)?;

        if tier.remaining == 0 {
            return Err(Error::NoTicketsLeft);
        }

        // Calculate price with early bird discount
        let mut final_price = tier.price;
        let current_time = env.ledger().timestamp();

        if let Some(expiry) = env.storage().persistent().get::<_, u64>(&DataKey::EarlyBirdExpiry) {
            if current_time < expiry {
                if let Some(discount) = env.storage().persistent().get::<_, u32>(&DataKey::EarlyBirdDiscount) {
                    let discount_amount = tier.price
                        .checked_mul(discount as i128)
                        .ok_or(Error::Overflow)?
                        .checked_div(100)
                        .ok_or(Error::Overflow)?;
                    final_price = tier.price.checked_sub(discount_amount).ok_or(Error::Overflow)?;
                }
            }
        }

        // Process payment
        let token_client = token::Client::new(&env, &Self::get_token(&env));
        token_client.transfer(&buyer, &env.current_contract_address(), &final_price);

        // Handle referral rewards (5% to referrer)
        if let Some(ref_addr) = referrer {
            let reward = final_price
                .checked_mul(5)
                .ok_or(Error::Overflow)?
                .checked_div(100)
                .ok_or(Error::Overflow)?;
            let current_reward: i128 = env
                .storage()
                .persistent()
                .get(&DataKey::ReferralRewards(ref_addr.clone()))
                .unwrap_or(0);
            env.storage()
                .persistent()
                .set(&DataKey::ReferralRewards(ref_addr), &current_reward.checked_add(reward).ok_or(Error::Overflow)?);
        }

        // Create ticket
        let ticket_id: u64 = env.storage().persistent().get(&DataKey::NextTicketId).unwrap_or(0);

        let metadata_uri = String::from_str(&env, "ipfs://tickets/metadata");

        let ticket = Ticket {
            ticket_id,
            tier_id,
            resale_price: tier.price,
            status: TicketStatus::Valid,
            owner: buyer.clone(),
            original_price: final_price,
            mint_timestamp: current_time,
            use_timestamp: 0,
            metadata_uri,
        };

        env.storage().persistent().set(&DataKey::Ticket(ticket_id), &ticket);
        env.storage().persistent().set(&DataKey::NextTicketId, &ticket_id.checked_add(1).ok_or(Error::Overflow)?);

        // Update tier remaining with checked arithmetic
        tier.remaining = tier.remaining.checked_sub(1).ok_or(Error::NoTicketsLeft)?;
        env.storage().persistent().set(&DataKey::Tier(tier_id), &tier);

        // Track user's tickets
        Self::add_user_ticket(&env, &buyer, ticket_id)?;

        // Update owner balance
        let owner = Self::get_owner(&env);
        Self::add_balance(&env, &owner, final_price)?;

        // Update revenue tracking
        let revenue: i128 = env.storage().persistent().get(&DataKey::EventRevenue).unwrap_or(0);
        env.storage().persistent().set(&DataKey::EventRevenue, &revenue.checked_add(final_price).ok_or(Error::Overflow)?);

        env.events().publish(
            (symbol_short!("ticket"), symbol_short!("bought")),
            (buyer.clone(), ticket_id, tier_id)
        );

        Ok(ticket_id)
    }

    /// List ticket for sale on secondary market
    /// 
    /// # Arguments
    /// * `seller` - Current ticket owner
    /// * `ticket_id` - Ticket to list
    /// * `resale_price` - Asking price
    pub fn set_ticket_for_sale(
        env: Env,
        seller: Address,
        ticket_id: u64,
        resale_price: i128,
    ) -> Result<(), Error> {
        seller.require_auth();
        Self::require_stage(&env, Stage::Active)?;

        let mut ticket = Self::get_ticket(env.clone(), ticket_id)?;

        if ticket.owner != seller {
            return Err(Error::NotTicketOwner);
        }

        if ticket.status == TicketStatus::Used {
            return Err(Error::TicketUsed);
        }

        let tier: TicketTier = env
            .storage()
            .persistent()
            .get(&DataKey::Tier(ticket.tier_id))
            .unwrap();

        if !tier.transferable {
            return Err(Error::TicketNotTransferable);
        }

        ticket.status = TicketStatus::AvailableForSale;
        ticket.resale_price = resale_price;

        env.storage().persistent().set(&DataKey::Ticket(ticket_id), &ticket);

        env.events().publish(
            (symbol_short!("ticket"), symbol_short!("sale")),
            (ticket_id, resale_price)
        );

        Ok(())
    }

    /// Purchase ticket from secondary market
    /// 
    /// # Arguments
    /// * `buyer` - New ticket owner
    /// * `ticket_id` - Ticket being purchased
    pub fn buy_ticket_from_user(
        env: Env,
        buyer: Address,
        ticket_id: u64,
    ) -> Result<(), Error> {
        buyer.require_auth();
        Self::require_stage(&env, Stage::Active)?;

        let mut ticket = Self::get_ticket(env.clone(), ticket_id)?;

        if ticket.status != TicketStatus::AvailableForSale {
            return Err(Error::TicketNotForSale);
        }

        let seller = ticket.owner.clone();

        // Calculate royalty with checked arithmetic
        let royalty_percent: u32 = env.storage().persistent().get(&DataKey::RoyaltyPercent).unwrap();
        let royalty = ticket.resale_price
            .checked_mul(royalty_percent as i128)
            .ok_or(Error::Overflow)?
            .checked_div(100)
            .ok_or(Error::Overflow)?;
        let seller_amount = ticket.resale_price.checked_sub(royalty).ok_or(Error::Overflow)?;

        // Transfer payment
        let token_client = token::Client::new(&env, &Self::get_token(&env));
        token_client.transfer(&buyer, &env.current_contract_address(), &ticket.resale_price);

        // Update balances
        Self::add_balance(&env, &seller, seller_amount)?;
        let owner = Self::get_owner(&env);
        Self::add_balance(&env, &owner, royalty)?;

        // Remove ticket from seller's list
        Self::remove_user_ticket(&env, &seller, ticket_id)?;

        // Transfer ticket
        ticket.owner = buyer.clone();
        ticket.status = TicketStatus::Transferred;

        env.storage().persistent().set(&DataKey::Ticket(ticket_id), &ticket);

        // Add to new owner's list
        Self::add_user_ticket(&env, &buyer, ticket_id)?;

        env.events().publish(
            (symbol_short!("ticket"), symbol_short!("resold")),
            (seller, buyer.clone(), ticket_id)
        );

        Ok(())
    }

    /// Check in to event and receive POAP
    /// 
    /// # Arguments
    /// * `user` - Ticket holder checking in
    /// * `ticket_id` - Ticket being used
    /// 
    /// # Returns
    /// Unique POAP hash for proof of attendance
    pub fn check_in(env: Env, user: Address, ticket_id: u64) -> Result<BytesN<32>, Error> {
        user.require_auth();
        Self::require_stage(&env, Stage::CheckinOpen)?;

        let mut ticket = Self::get_ticket(env.clone(), ticket_id)?;

        if ticket.owner != user {
            return Err(Error::NotTicketOwner);
        }

        if ticket.status != TicketStatus::Valid && ticket.status != TicketStatus::Transferred {
            return Err(Error::TicketNotValid);
        }

        ticket.status = TicketStatus::Used;
        ticket.use_timestamp = env.ledger().timestamp();

        env.storage().persistent().set(&DataKey::Ticket(ticket_id), &ticket);

        // Generate POAP with improved uniqueness
        let mut poap_bytes = Bytes::new(&env);
        poap_bytes.append(&Bytes::from_array(&env, &ticket_id.to_be_bytes()));
        poap_bytes.append(&Bytes::from_array(&env, &env.ledger().timestamp().to_be_bytes()));
        
        let poap_hash = env.crypto().sha256(&poap_bytes);
        env.storage().persistent().set(&DataKey::AttendanceProof(ticket_id), &poap_hash);

        env.events().publish(
            (symbol_short!("checkin"), symbol_short!("poap")),
            (user, ticket_id)
        );

        Ok(poap_hash.into())
    }

    /// Redeem a perk using ticket
    /// 
    /// # Arguments
    /// * `user` - Ticket holder
    /// * `ticket_id` - Ticket granting perk access
    /// * `perk_id` - Perk to redeem
    pub fn redeem_perk(
        env: Env,
        user: Address,
        ticket_id: u64,
        perk_id: u32,
    ) -> Result<(), Error> {
        user.require_auth();

        let ticket = Self::get_ticket(env.clone(), ticket_id)?;

        if ticket.owner != user {
            return Err(Error::NotTicketOwner);
        }

        let mut perk: Perk = env
            .storage()
            .persistent()
            .get(&DataKey::Perk(perk_id))
            .ok_or(Error::InvalidPerk)?;

        if env.ledger().timestamp() > perk.expiry_date {
            return Err(Error::PerkExpired);
        }

        if ticket.tier_id < perk.tier_requirement {
            return Err(Error::InsufficientTier);
        }

        if perk.redeemed_count >= perk.available_quantity {
            return Err(Error::PerkNotAvailable);
        }

        let key = DataKey::UserPerks(user.clone(), perk_id);
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyRedeemed);
        }

        perk.redeemed_count = perk.redeemed_count.checked_add(1).ok_or(Error::Overflow)?;
        env.storage().persistent().set(&DataKey::Perk(perk_id), &perk);
        env.storage().persistent().set(&key, &true);

        env.events().publish(
            (symbol_short!("perk"), symbol_short!("redeem")),
            (user, perk_id)
        );

        Ok(())
    }

    /// Join waitlist for sold-out tier
    /// 
    /// # Arguments
    /// * `user` - User joining waitlist
    /// * `tier_id` - Sold out tier
    /// * `max_price` - Maximum willing to pay
    pub fn join_waitlist(
        env: Env,
        user: Address,
        tier_id: u32,
        max_price: i128,
    ) -> Result<(), Error> {
        user.require_auth();

        let tier: TicketTier = env
            .storage()
            .persistent()
            .get(&DataKey::Tier(tier_id))
            .ok_or(Error::InvalidTier)?;

        if tier.remaining > 0 {
            return Err(Error::TierNotSoldOut);
        }

        let entry = WaitlistEntry {
            user: user.clone(),
            tier_id,
            timestamp: env.ledger().timestamp(),
            max_price,
        };

        let mut waitlist: Vec<WaitlistEntry> = env
            .storage()
            .persistent()
            .get(&DataKey::Waitlist(tier_id))
            .unwrap_or(Vec::new(&env));

        waitlist.push_back(entry);
        env.storage().persistent().set(&DataKey::Waitlist(tier_id), &waitlist);

        env.events().publish(
            (symbol_short!("waitlist"), symbol_short!("join")),
            (user, tier_id)
        );

        Ok(())
    }

    /// Process waitlist and notify eligible users
    /// 
    /// # Arguments
    /// * `caller` - Must be owner
    /// * `tier_id` - Tier with available tickets
    /// 
    /// # Returns
    /// List of notified addresses
    pub fn process_waitlist(
        env: Env,
        caller: Address,
        tier_id: u32,
    ) -> Result<Vec<Address>, Error> {
        caller.require_auth();
        Self::require_owner(&env, &caller)?;
        
        let tier: TicketTier = env
            .storage()
            .persistent()
            .get(&DataKey::Tier(tier_id))
            .ok_or(Error::InvalidTier)?;
        
        if tier.remaining == 0 {
            return Err(Error::NoTicketsLeft);
        }
        
        let waitlist: Vec<WaitlistEntry> = env
            .storage()
            .persistent()
            .get(&DataKey::Waitlist(tier_id))
            .unwrap_or(Vec::new(&env));
        
        let mut notified = Vec::new(&env);
        for entry in waitlist.iter() {
            if entry.max_price >= tier.price {
                notified.push_back(entry.user.clone());
            }
        }
        
        env.events().publish(
            (symbol_short!("waitlist"), symbol_short!("notify")),
            notified.len()
        );
        
        Ok(notified)
    }

    /// Withdraw accumulated balance
    /// 
    /// # Arguments
    /// * `user` - User withdrawing funds
    /// 
    /// # Returns
    /// Amount withdrawn
    pub fn withdraw(env: Env, user: Address) -> Result<i128, Error> {
        user.require_auth();

        let owner = Self::get_owner(&env);
        let stage: Stage = env.storage().persistent().get(&DataKey::Stage).unwrap();

        let mut amount = Self::get_balance(env.clone(), user.clone());

        if user != owner {
            if stage == Stage::Cancelled {
                let refunded: bool = env
                    .storage()
                    .persistent()
                    .get(&DataKey::UserRefunded(user.clone()))
                    .unwrap_or(false);

                if !refunded {
                    let ticket_refund = Self::calculate_user_refund(&env, &user)?;
                    amount = amount.checked_add(ticket_refund).ok_or(Error::Overflow)?;
                    env.storage().persistent().set(&DataKey::UserRefunded(user.clone()), &true);
                }
            }
        } else {
            if stage != Stage::Closed {
                return Err(Error::EventNotClosed);
            }
        }

        if amount == 0 {
            return Err(Error::NoBalance);
        }

        let token_client = token::Client::new(&env, &Self::get_token(&env));
        token_client.transfer(&env.current_contract_address(), &user, &amount);

        env.storage().persistent().set(&DataKey::Balance(user.clone()), &0i128);

        env.events().publish(
            (symbol_short!("withdraw"), symbol_short!("done")),
            (user, amount)
        );

        Ok(amount)
    }

    /// Claim accumulated referral rewards
    /// 
    /// # Arguments
    /// * `user` - Referrer claiming rewards
    /// 
    /// # Returns
    /// Amount claimed
    pub fn claim_referral_rewards(env: Env, user: Address) -> Result<i128, Error> {
        user.require_auth();

        let rewards: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::ReferralRewards(user.clone()))
            .unwrap_or(0);

        if rewards == 0 {
            return Err(Error::NoRewards);
        }

        let token_client = token::Client::new(&env, &Self::get_token(&env));
        token_client.transfer(&env.current_contract_address(), &user, &rewards);

        env.storage().persistent().set(&DataKey::ReferralRewards(user.clone()), &0i128);

        env.events().publish(
            (symbol_short!("referral"), symbol_short!("claim")),
            (user, rewards)
        );

        Ok(rewards)
    }

    /// Set event stage
    /// 
    /// # Arguments
    /// * `caller` - Must be owner
    /// * `new_stage` - New stage to transition to
    pub fn set_stage(env: Env, caller: Address, new_stage: Stage) -> Result<(), Error> {
        caller.require_auth();
        Self::require_owner(&env, &caller)?;

        if new_stage == Stage::Cancelled {
            env.storage().persistent().set(&DataKey::IsCancelled, &true);

            let revenue: i128 = env.storage().persistent().get(&DataKey::EventRevenue).unwrap_or(0);
            let owner = Self::get_owner(&env);
            let current_balance = Self::get_balance(env.clone(), owner.clone());
            env.storage()
                .persistent()
                .set(&DataKey::Balance(owner), &current_balance.checked_sub(revenue).ok_or(Error::Overflow)?);
        }

        env.storage().persistent().set(&DataKey::Stage, &new_stage);

        env.events().publish(
            (symbol_short!("stage"), symbol_short!("change")),
            new_stage
        );

        Ok(())
    }

    // ========== View Functions ==========

    pub fn get_ticket(env: Env, ticket_id: u64) -> Result<Ticket, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .ok_or(Error::TicketNotFound)
    }

    pub fn get_tier(env: Env, tier_id: u32) -> Result<TicketTier, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Tier(tier_id))
            .ok_or(Error::InvalidTier)
    }

    pub fn get_perk(env: Env, perk_id: u32) -> Result<Perk, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Perk(perk_id))
            .ok_or(Error::InvalidPerk)
    }

    pub fn get_metadata(env: Env) -> EventMetadata {
        env.storage().persistent().get(&DataKey::Metadata).unwrap()
    }

    pub fn get_stage(env: Env) -> Stage {
        env.storage().persistent().get(&DataKey::Stage).unwrap()
    }

    pub fn get_revenue(env: Env) -> i128 {
        env.storage().persistent().get(&DataKey::EventRevenue).unwrap_or(0)
    }

    pub fn get_poap(env: Env, ticket_id: u64) -> Option<BytesN<32>> {
        env.storage().persistent().get(&DataKey::AttendanceProof(ticket_id))
    }

    pub fn get_user_tickets(env: Env, user: Address) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&DataKey::UserTicketIds(user))
            .unwrap_or(Vec::new(&env))
    }

    pub fn get_waitlist(env: Env, tier_id: u32) -> Vec<WaitlistEntry> {
        env.storage()
            .persistent()
            .get(&DataKey::Waitlist(tier_id))
            .unwrap_or(Vec::new(&env))
    }

    pub fn get_balance(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(user))
            .unwrap_or(0)
    }

    pub fn get_referral_rewards(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::ReferralRewards(user))
            .unwrap_or(0)
    }

    // ========== Helper Functions ==========

    fn get_owner(env: &Env) -> Address {
        env.storage().persistent().get(&DataKey::Owner).unwrap()
    }

    fn get_token(env: &Env) -> Address {
        env.storage().persistent().get(&DataKey::Token).unwrap()
    }

    fn add_balance(env: &Env, user: &Address, amount: i128) -> Result<(), Error> {
        let current: i128 = Self::get_balance(env.clone(), user.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(user.clone()), &current.checked_add(amount).ok_or(Error::Overflow)?);
        Ok(())
    }

    fn add_user_ticket(env: &Env, user: &Address, ticket_id: u64) -> Result<(), Error> {
        let mut tickets: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::UserTicketIds(user.clone()))
            .unwrap_or(Vec::new(env));
        tickets.push_back(ticket_id);
        env.storage()
            .persistent()
            .set(&DataKey::UserTicketIds(user.clone()), &tickets);
        Ok(())
    }

    fn remove_user_ticket(env: &Env, user: &Address, ticket_id: u64) -> Result<(), Error> {
        let tickets: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::UserTicketIds(user.clone()))
            .unwrap_or(Vec::new(env));
        
        // Find and remove the ticket
        let mut new_tickets = Vec::new(env);
        for i in 0..tickets.len() {
            let tid = tickets.get(i).unwrap();
            if tid != ticket_id {
                new_tickets.push_back(tid);
            }
        }
        
        env.storage()
            .persistent()
            .set(&DataKey::UserTicketIds(user.clone()), &new_tickets);
        Ok(())
    }

    fn calculate_user_refund(env: &Env, user: &Address) -> Result<i128, Error> {
        let ticket_ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::UserTicketIds(user.clone()))
            .unwrap_or(Vec::new(env));
        
        let mut total_refund = 0i128;
        
        for i in 0..ticket_ids.len() {
            let ticket_id = ticket_ids.get(i).unwrap();
            if let Some(ticket) = env.storage().persistent().get::<_, Ticket>(&DataKey::Ticket(ticket_id)) {
                if ticket.status != TicketStatus::Used {
                    total_refund = total_refund.checked_add(ticket.original_price).ok_or(Error::Overflow)?;
                }
            }
        }
        
        Ok(total_refund)
    }

    fn require_owner(env: &Env, caller: &Address) -> Result<(), Error> {
        let owner = Self::get_owner(env);
        if *caller != owner {
            return Err(Error::NotOwner);
        }
        Ok(())
    }

    fn require_stage(env: &Env, required: Stage) -> Result<(), Error> {
        let stage: Stage = env.storage().persistent().get(&DataKey::Stage).unwrap();
        if stage != required {
            return Err(Error::WrongStage);
        }
        Ok(())
    }
}
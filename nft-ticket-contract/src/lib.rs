#![no_std]
use soroban_sdk::{

/// Event stages representing the lifecycle of an event
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Prep,
    Active,
    CheckinOpen,
    Cancelled,
    Closed,
}

/// Status of individual tickets
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketStatus {
    Valid,
    Used,
    AvailableForSale,
}

/// Represents a single ticket NFT
#[derive(Debug, Clone)]
pub struct Ticket {
    pub ticket_id: u64,
    pub resale_price: u64,
    pub status: TicketStatus,
    pub owner: String,
    pub original_price: u64,
}

/// Main Event Contract representing an event with NFT tickets
#[derive(Debug, Clone)]
pub struct EventContract {
    pub owner: String,
    pub event_name: String,
    pub event_symbol: String,
    pub price: u64,
    pub num_tickets: u64,
    pub num_tickets_left: u64,
    pub can_be_resold: bool,
    pub royalty_percent: u8,
    pub stage: Stage,
    pub is_cancelled: bool,
    pub tickets: HashMap<u64, Ticket>,
    pub balances: HashMap<String, u64>,
    pub user_refunded: HashMap<String, bool>,
    pub approved_buyers: HashMap<u64, Vec<String>>,
    next_ticket_id: u64,
}

impl EventContract {
    /// Creates a new Event Contract
    pub fn new(
        owner: String,
        num_tickets: u64,
        price: u64,
        can_be_resold: bool,
        royalty_percent: u8,
        event_name: String,
        event_symbol: String,
    ) -> Result<Self, String> {
        // Validation
        if royalty_percent > 100 {
            return Err("Royalty percent must be between 0 and 100".to_string());
        }
        if num_tickets == 0 {
            return Err("Number of tickets must be greater than 0".to_string());
        }

        Ok(EventContract {
            owner: owner.clone(),
            event_name,
            event_symbol,
            price,
            num_tickets,
            num_tickets_left: num_tickets,
            can_be_resold,
            royalty_percent,
            stage: Stage::Prep,
            is_cancelled: false,
            tickets: HashMap::new(),
            balances: HashMap::new(),
            user_refunded: HashMap::new(),
            approved_buyers: HashMap::new(),
            next_ticket_id: 0,
        })
    }

    /// Buy a ticket from the event organizer
    pub fn buy_ticket(&mut self, buyer: String, payment: u64) -> Result<u64, String> {
        if self.stage != Stage::Active {
            return Err("Event is not in Active stage".to_string());
        }
        if self.num_tickets_left == 0 {
            return Err("No tickets left".to_string());
        }
        if payment < self.price {
            return Err("Insufficient payment".to_string());
        }

        // Create ticket
        let ticket_id = self.next_ticket_id;
        let ticket = Ticket {
            ticket_id,
            resale_price: self.price,
            status: TicketStatus::Valid,
            owner: buyer.clone(),
            original_price: self.price,
        };

        self.tickets.insert(ticket_id, ticket);
        self.next_ticket_id += 1;
        self.num_tickets_left -= 1;

        // Handle overpayment
        if payment > self.price {
            let overpay = payment - self.price;
            *self.balances.entry(buyer.clone()).or_insert(0) += overpay;
        }

        // Credit owner
        *self.balances.entry(self.owner.clone()).or_insert(0) += self.price;

        Ok(ticket_id)
    }

    /// Set a ticket for sale on the secondary market
    pub fn set_ticket_for_sale(
        &mut self,
        ticket_id: u64,
        seller: &str,
        resale_price: u64,
    ) -> Result<(), String> {
        if self.stage != Stage::Active {
            return Err("Event is not in Active stage".to_string());
        }
        if !self.can_be_resold {
            return Err("Reselling is not allowed for this event".to_string());
        }

        let ticket = self.tickets.get_mut(&ticket_id)
            .ok_or("Ticket not found")?;

        if ticket.owner != seller {
            return Err("Only ticket owner can set it for sale".to_string());
        }
        if ticket.status == TicketStatus::Used {
            return Err("Cannot sell used ticket".to_string());
        }

        ticket.status = TicketStatus::AvailableForSale;
        ticket.resale_price = resale_price;

        Ok(())
    }

    /// Buy a ticket from another user on the secondary market
    pub fn buy_ticket_from_user(
        &mut self,
        ticket_id: u64,
        buyer: String,
        payment: u64,
    ) -> Result<(), String> {
        if self.stage != Stage::Active {
            return Err("Event is not in Active stage".to_string());
        }

        let ticket = self.tickets.get(&ticket_id)
            .ok_or("Ticket not found")?;

        if ticket.status != TicketStatus::AvailableForSale {
            return Err("Ticket is not available for sale".to_string());
        }

        let ticket_price = ticket.resale_price;
        if payment < ticket_price {
            return Err("Insufficient payment".to_string());
        }

        let seller = ticket.owner.clone();

        // Check if buyer is approved
        if let Some(approved) = self.approved_buyers.get(&ticket_id) {
            if !approved.contains(&buyer) {
                return Err("Buyer not approved by seller".to_string());
            }
        }

        // Calculate royalty
        let royalty = (self.royalty_percent as u64 * ticket_price) / 100;
        let seller_amount = ticket_price - royalty;

        // Handle overpayment
        if payment > ticket_price {
            let overpay = payment - ticket_price;
            *self.balances.entry(buyer.clone()).or_insert(0) += overpay;
        }

        // Credit seller and owner
        *self.balances.entry(seller.clone()).or_insert(0) += seller_amount;
        *self.balances.entry(self.owner.clone()).or_insert(0) += royalty;

        // Transfer ownership
        let ticket = self.tickets.get_mut(&ticket_id).unwrap();
        ticket.owner = buyer;
        ticket.status = TicketStatus::Valid;

        // Clear approvals
        self.approved_buyers.remove(&ticket_id);

        Ok(())
    }

    /// Mark ticket as used (check-in at event)
    pub fn set_ticket_to_used(&mut self, ticket_id: u64, user: &str) -> Result<(), String> {
        if self.stage != Stage::CheckinOpen {
            return Err("Check-in is not open".to_string());
        }

        let ticket = self.tickets.get_mut(&ticket_id)
            .ok_or("Ticket not found")?;

        if ticket.owner != user {
            return Err("Only ticket owner can use it".to_string());
        }
        if ticket.status != TicketStatus::Valid {
            return Err("Ticket is not valid".to_string());
        }

        ticket.status = TicketStatus::Used;
        Ok(())
    }

    /// Approve a buyer to purchase a ticket on secondary market
    pub fn approve_buyer(&mut self, ticket_id: u64, seller: &str, buyer: String) -> Result<(), String> {
        if self.stage != Stage::Active {
            return Err("Event is not in Active stage".to_string());
        }

        let ticket = self.tickets.get(&ticket_id)
            .ok_or("Ticket not found")?;

        if ticket.owner != seller {
            return Err("Only ticket owner can approve buyers".to_string());
        }

        self.approved_buyers.entry(ticket_id)
            .or_insert_with(Vec::new)
            .push(buyer);

        Ok(())
    }

    /// Withdraw funds for users (overpayment or refund) or owner (ticket sales)
    pub fn withdraw(&mut self, user: &str) -> Result<u64, String> {
        let mut amount = *self.balances.get(user).unwrap_or(&0);

        if user != self.owner {
            // Regular user withdrawal
            if self.stage == Stage::Cancelled && !self.user_refunded.get(user).unwrap_or(&false) {
                // Add refund for tickets owned
                let tickets_owned = self.tickets.values()
                    .filter(|t| t.owner == user && t.status != TicketStatus::Used)
                    .count() as u64;
                amount += tickets_owned * self.price;
                self.user_refunded.insert(user.to_string(), true);
            }

            if amount == 0 {
                return Err("No balance to withdraw".to_string());
            }

            self.balances.insert(user.to_string(), 0);
            Ok(amount)
        } else {
            // Owner withdrawal
            if self.stage != Stage::Closed {
                return Err("Event must be closed for owner to withdraw".to_string());
            }
            if amount == 0 {
                return Err("No balance to withdraw".to_string());
            }

            self.balances.insert(user.to_string(), 0);
            Ok(amount)
        }
    }

    /// Set the event stage (only owner)
    pub fn set_stage(&mut self, caller: &str, new_stage: Stage) -> Result<(), String> {
        if caller != self.owner {
            return Err("Only owner can change stage".to_string());
        }

        if new_stage == Stage::Cancelled {
            self.is_cancelled = true;
            // Deduct ticket sales from owner balance
            let total_tickets_sold = (self.num_tickets - self.num_tickets_left) * self.price;
            if let Some(owner_balance) = self.balances.get_mut(&self.owner) {
                *owner_balance = owner_balance.saturating_sub(total_tickets_sold);
            }
        }

        self.stage = new_stage;
        Ok(())
    }

    /// Get ticket information
    pub fn get_ticket(&self, ticket_id: u64) -> Option<&Ticket> {
        self.tickets.get(&ticket_id)
    }

    /// Get user balance
    pub fn get_balance(&self, user: &str) -> u64 {
        *self.balances.get(user).unwrap_or(&0)
    }

    /// Count tickets owned by a user
    pub fn get_ticket_count(&self, user: &str) -> u64 {
        self.tickets.values()
            .filter(|t| t.owner == user && t.status != TicketStatus::Used)
            .count() as u64
    }
}

/// Factory contract to create multiple events
#[derive(Debug)]
pub struct EventCreator {
    pub events: Vec<EventContract>,
}

impl EventCreator {
    pub fn new() -> Self {
        EventCreator {
            events: Vec::new(),
        }
    }

    /// Create a new event
    pub fn create_event(
        &mut self,
        owner: String,
        num_tickets: u64,
        price: u64,
        can_be_resold: bool,
        royalty_percent: u8,
        event_name: String,
        event_symbol: String,
    ) -> Result<usize, String> {
        let event = EventContract::new(
            owner,
            num_tickets,
            price,
            can_be_resold,
            royalty_percent,
            event_name,
            event_symbol,
        )?;

        self.events.push(event);
        Ok(self.events.len() - 1)
    }

    /// Get an event by index
    pub fn get_event(&self, index: usize) -> Option<&EventContract> {
        self.events.get(index)
    }

    /// Get mutable event by index
    pub fn get_event_mut(&mut self, index: usize) -> Option<&mut EventContract> {
        self.events.get_mut(index)
    }

    /// Get total number of events
    pub fn event_count(&self) -> usize {
        self.events.len()
    }
}

impl Default for EventCreator {
    fn default() -> Self {
        Self::new()
    }
}
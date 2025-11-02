# 🎫 Event Ticket NFT - Decentralized Event Management on Stellar Blockchain

**Transparent, Secure, and Feature-Rich Event Ticketing with NFTs**

[![Stellar](https://img.shields.io/badge/Stellar-Testnet-blue)](https://stellar.org)
[![Soroban](https://img.shields.io/badge/Soroban-Smart%20Contracts-purple)](https://soroban.stellar.org)
[![Rust](https://img.shields.io/badge/Rust-1.75+-orange)](https://www.rust-lang.org)

---

## 🎯 Problem Statement

Traditional event ticketing systems face critical challenges:
- **Ticket fraud and counterfeiting** costing the industry billions annually
- **Scalping and bot attacks** driving prices to unfair levels
- **High platform fees** (15-30%) eating into organizer revenue
- **No secondary market control** or royalties for organizers
- **Poor attendee experience** with paper tickets and manual check-ins
- **Limited engagement** with no post-event value or perks

**Result:** Lost revenue for organizers, frustrated attendees, and rampant ticket fraud.

---

## 💡 Our Solution

**Event Ticket NFT Contract** is a decentralized, blockchain-based event management system that enables:

- ✅ **NFT-based tickets** - Unique, non-fungible tokens preventing fraud
- ✅ **Tiered pricing** - VIP, General Admission, Early Bird with custom perks
- ✅ **Secondary marketplace** - Built-in resale with automatic royalties
- ✅ **POAP generation** - Proof of Attendance Protocol for event memories
- ✅ **Redeemable perks** - Exclusive benefits for tier holders
- ✅ **Referral rewards** - 5% commission for ticket promoters
- ✅ **Waitlist management** - Automated notifications for sold-out events
- ✅ **Early bird discounts** - Time-limited promotional pricing
- ✅ **Event lifecycle** - Prep → Active → Check-in → Closed/Cancelled
- ✅ **Automated refunds** - Smart contract-powered cancellation handling

---

## 🏗️ Architecture

```
┌────────────────────────────────────────────────────────┐
│              Event Organizer                           │
│  - Creates event and ticket tiers                      │
│  - Sets perks and early bird discounts                 │
│  - Manages event stages                                │
│  - Withdraws revenue after event                       │
└───────────────┬────────────────────────────────────────┘
                │
                ▼
┌────────────────────────────────────────────────────────┐
│       Event Ticket NFT Smart Contract                  │
│  - Issues NFT tickets                                  │
│  - Manages secondary market with royalties             │
│  - Tracks attendance and generates POAPs               │
│  - Handles perks, referrals, and waitlists             │
└───────────────┬────────────────────────────────────────┘
                │
     ┌──────────┴──────────┐
     ▼                     ▼
┌─────────────┐      ┌─────────────┐
│   Buyers    │      │  Secondary  │
│  - Purchase │      │   Market    │
│  - Check-in │      │  - Resale   │
│  - Redeem   │      │  - Royalty  │
│    perks    │      │    split    │
└─────────────┘      └─────────────┘
```

---

## 🚀 Features

### Core Functionality

1. **Event Initialization**
   - Set event metadata (name, venue, dates, description)
   - Configure royalty percentage (0-100%)
   - Designate payment token contract

2. **Tiered Ticketing**
   - Multiple ticket tiers (VIP, GA, etc.)
   - Custom pricing per tier
   - Maximum supply limits
   - Transferability control
   - Tier-specific perks

3. **Dynamic Pricing**
   - Early bird discounts with expiry
   - Automatic price calculation
   - Referral commission tracking (5%)

4. **Secondary Marketplace**
   - List tickets for resale
   - Automatic royalty distribution
   - Seller receives (price - royalty)
   - Organizer receives royalty

5. **Check-in & POAP**
   - Verify tickets at event
   - Generate unique POAP (Proof of Attendance)
   - SHA-256 hash-based attendance proof
   - Collectible event memories

6. **Perk Redemption**
   - Create tier-based perks
   - Limited quantity availability
   - Expiry date management
   - One-time redemption per user

7. **Waitlist System**
   - Join waitlist for sold-out tiers
   - Set maximum willing price
   - Automated buyer notification
   - Priority-based processing

8. **Event Lifecycle Management**
   - **Prep** - Setup tiers and perks
   - **Active** - Ticket sales open
   - **CheckinOpen** - Attendees can check in
   - **Closed** - Event completed
   - **Cancelled** - Automatic refund handling

### Security Features

- ✅ **Authorization checks** - Caller authentication required
- ✅ **Overflow protection** - Checked arithmetic operations
- ✅ **Stage validation** - Functions locked to appropriate stages
- ✅ **Ownership verification** - Only ticket owners can transfer
- ✅ **Payment validation** - Ensures payment before transfer
- ✅ **Double-spend prevention** - Ticket status tracking

---

## 🛠️ Tech Stack

| Component | Technology |
|-----------|------------|
| **Smart Contract** | Rust + Soroban SDK v23.1.0 |
| **Blockchain** | Stellar Network (Testnet) |
| **Frontend** | React.js (optional) |
| **Storage** | IPFS (for metadata) |
| **Wallet** | Freighter Wallet Integration |
| **CLI Tools** | Stellar CLI |
| **Token Standard** | Stellar SEP-41 (Token Interface) |

---

## 📦 Installation & Setup

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WebAssembly target
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt
```

### Clone Repository

```bash
git clone https://github.com/yourusername/event-ticket-nft.git
cd event-ticket-nft
```

### Build Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Optimize WASM

```bash
stellar contract optimize --wasm target/wasm32-unknown-unknown/release/event_ticket_contract.wasm
```

### Run Tests

```bash
cargo test
```

---

## 🎮 Usage Guide

### 1. Configure Network

```bash
stellar network add --global testnet \
  --rpc-url https://soroban-testnet.stellar.org:443 \
  --network-passphrase "Test SDF Network ; September 2015"
```

### 2. Create and Fund Accounts

```bash
# Create identities
stellar keys generate organizer --network testnet
stellar keys generate buyer1 --network testnet
stellar keys generate buyer2 --network testnet

# Fund accounts
stellar keys fund organizer --network testnet
stellar keys fund buyer1 --network testnet
stellar keys fund buyer2 --network testnet
```

### 3. Deploy Token Contract (for payments)

```bash
stellar contract asset deploy \
  --asset native \
  --source organizer \
  --network testnet
```

**Save the token contract ID!**

### 4. Deploy Event Contract

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/event_ticket_contract.optimized.wasm \
  --source organizer \
  --network testnet
```

**Output:** Contract ID (save this!)

Example: `CCTOKEN123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890`

### 5. Initialize Event

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- initialize \
  --owner <ORGANIZER_ADDRESS> \
  --metadata '{"name":"Web3 Conference 2025","symbol":"W3C25","description":"Annual blockchain conference","venue":"San Francisco Convention Center","event_date":1735689600,"event_end_date":1735776000,"image_uri":"ipfs://QmEventImage","organizer_info":"Web3 Foundation"}' \
  --royalty_percent 10 \
  --token <TOKEN_CONTRACT_ID>
```

### 6. Add Ticket Tiers

**VIP Tier:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- add_tier \
  --caller <ORGANIZER_ADDRESS> \
  --name "VIP Access" \
  --price 1000000000 \
  --max_supply 100 \
  --perks '["Backstage access","Meet & greet","Exclusive lounge","Free merchandise"]' \
  --transferable true
```

**General Admission:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- add_tier \
  --caller <ORGANIZER_ADDRESS> \
  --name "General Admission" \
  --price 500000000 \
  --max_supply 500 \
  --perks '["Conference access","Networking events"]' \
  --transferable true
```

### 7. Add Perks

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- add_perk \
  --caller <ORGANIZER_ADDRESS> \
  --name "Limited Edition T-Shirt" \
  --description "Exclusive Web3 Conference T-Shirt" \
  --quantity 50 \
  --tier_requirement 0 \
  --expiry_date 1735862400
```

### 8. Set Early Bird Discount

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- set_early_bird \
  --caller <ORGANIZER_ADDRESS> \
  --discount_percent 20 \
  --expiry_timestamp 1733097600
```

### 9. Activate Event (Start Sales)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- set_stage \
  --caller <ORGANIZER_ADDRESS> \
  --new_stage 1
```

### 10. Buy Ticket

**Without Referrer:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer1 \
  --network testnet \
  -- buy_ticket \
  --buyer <BUYER1_ADDRESS> \
  --tier_id 0 \
  --referrer null
```

**With Referrer (5% commission):**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer2 \
  --network testnet \
  -- buy_ticket \
  --buyer <BUYER2_ADDRESS> \
  --tier_id 1 \
  --referrer <BUYER1_ADDRESS>
```

### 11. List Ticket for Resale

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer1 \
  --network testnet \
  -- set_ticket_for_sale \
  --seller <BUYER1_ADDRESS> \
  --ticket_id 1 \
  --resale_price 600000000
```

### 12. Buy Ticket from Secondary Market

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer2 \
  --network testnet \
  -- buy_ticket_from_user \
  --buyer <BUYER2_ADDRESS> \
  --ticket_id 1
```

### 13. Open Check-in

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- set_stage \
  --caller <ORGANIZER_ADDRESS> \
  --new_stage 2
```

### 14. Check In to Event (Get POAP)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer1 \
  --network testnet \
  -- check_in \
  --user <BUYER1_ADDRESS> \
  --ticket_id 1
```

**Output:** Unique POAP hash (BytesN<32>)

### 15. Redeem Perk

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer1 \
  --network testnet \
  -- redeem_perk \
  --user <BUYER1_ADDRESS> \
  --ticket_id 1 \
  --perk_id 0
```

### 16. Join Waitlist (Sold Out Tier)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer2 \
  --network testnet \
  -- join_waitlist \
  --user <BUYER2_ADDRESS> \
  --tier_id 0 \
  --max_price 1200000000
```

### 17. Process Waitlist (Organizer)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- process_waitlist \
  --caller <ORGANIZER_ADDRESS> \
  --tier_id 0
```

### 18. Close Event

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- set_stage \
  --caller <ORGANIZER_ADDRESS> \
  --new_stage 4
```

### 19. Withdraw Revenue (Organizer)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- withdraw \
  --user <ORGANIZER_ADDRESS>
```

### 20. Claim Referral Rewards

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source buyer1 \
  --network testnet \
  -- claim_referral_rewards \
  --user <BUYER1_ADDRESS>
```

### 21. Query Functions

**Get Ticket:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_ticket \
  --ticket_id 1
```

**Get Tier:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_tier \
  --tier_id 0
```

**Get Event Metadata:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_metadata
```

**Get Revenue:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_revenue
```

**Get User Tickets:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_user_tickets \
  --user <BUYER1_ADDRESS>
```

**Get POAP:**
```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source organizer \
  --network testnet \
  -- get_poap \
  --ticket_id 1
```

---

## 📊 Smart Contract Functions

### Organizer Functions

| Function | Description | Authorization | Parameters |
|----------|-------------|---------------|------------|
| `initialize()` | Create event | Owner | owner, metadata, royalty_percent, token |
| `add_tier()` | Add ticket tier | Owner | caller, name, price, max_supply, perks, transferable |
| `add_perk()` | Add redeemable perk | Owner | caller, name, description, quantity, tier_requirement, expiry_date |
| `set_early_bird()` | Set discount | Owner | caller, discount_percent, expiry_timestamp |
| `set_stage()` | Change event stage | Owner | caller, new_stage |
| `process_waitlist()` | Notify waitlist | Owner | caller, tier_id |

### Buyer Functions

| Function | Description | Authorization | Parameters |
|----------|-------------|---------------|------------|
| `buy_ticket()` | Purchase ticket | Buyer | buyer, tier_id, referrer |
| `set_ticket_for_sale()` | List for resale | Ticket Owner | seller, ticket_id, resale_price |
| `buy_ticket_from_user()` | Buy from resale | Buyer | buyer, ticket_id |
| `check_in()` | Get POAP | Ticket Owner | user, ticket_id |
| `redeem_perk()` | Redeem perk | Ticket Owner | user, ticket_id, perk_id |
| `join_waitlist()` | Join waitlist | Buyer | user, tier_id, max_price |
| `withdraw()` | Withdraw funds | User | user |
| `claim_referral_rewards()` | Claim referrals | User | user |

### View Functions

| Function | Description | Returns |
|----------|-------------|---------|
| `get_ticket()` | Get ticket details | Ticket |
| `get_tier()` | Get tier info | TicketTier |
| `get_perk()` | Get perk details | Perk |
| `get_metadata()` | Get event info | EventMetadata |
| `get_stage()` | Get current stage | Stage |
| `get_revenue()` | Get total revenue | i128 |
| `get_poap()` | Get attendance proof | BytesN<32> |
| `get_user_tickets()` | Get user's tickets | Vec<u64> |
| `get_waitlist()` | Get tier waitlist | Vec<WaitlistEntry> |
| `get_balance()` | Get user balance | i128 |
| `get_referral_rewards()` | Get referral earnings | i128 |

---

## 🔒 Error Codes

| Error | Code | Description |
|-------|------|-------------|
| `InvalidRoyaltyPercent` | 1 | Royalty > 100% |
| `NotOwner` | 2 | Only organizer can call |
| `WrongStage` | 3 | Invalid stage for action |
| `InvalidTier` | 4 | Tier doesn't exist |
| `NoTicketsLeft` | 5 | Tier sold out |
| `NotTicketOwner` | 6 | Not ticket owner |
| `TicketUsed` | 7 | Ticket already used |
| `TicketNotForSale` | 8 | Ticket not listed |
| `InvalidPerk` | 9 | Perk doesn't exist |
| `PerkExpired` | 10 | Perk expired |
| `InsufficientTier` | 11 | Tier requirement not met |
| `PerkNotAvailable` | 12 | Perk sold out |
| `AlreadyRedeemed` | 13 | Perk already redeemed |
| `TierNotSoldOut` | 14 | Tier still available |
| `NoBalance` | 15 | No balance to withdraw |
| `EventNotClosed` | 16 | Event still active |
| `NoRewards` | 17 | No referral rewards |
| `TicketNotFound` | 18 | Invalid ticket ID |
| `InvalidDiscount` | 19 | Discount > 100% |
| `TicketNotTransferable` | 20 | Tier not transferable |
| `TicketNotValid` | 21 | Invalid ticket status |
| `Overflow` | 22 | Arithmetic overflow |
| `NotOnWaitlist` | 23 | User not on waitlist |

---

## 🧪 Testing

Run the comprehensive test suite:

```bash
cargo test
```

**Test Coverage:**
- ✅ Contract initialization
- ✅ Tier creation and management
- ✅ Perk creation and redemption
- ✅ Early bird discounts
- ✅ Ticket purchasing with referrals
- ✅ Secondary market transactions
- ✅ Royalty distribution
- ✅ Check-in and POAP generation
- ✅ Waitlist management
- ✅ Event lifecycle transitions
- ✅ Cancellation and refunds
- ✅ Withdrawal and reward claims
- ✅ Error condition handling

---

## 📈 Market Opportunity

| Metric | Value |
|--------|-------|
| **Global Event Ticketing Market** | $68 Billion (2024) |
| **Projected Market (2030)** | $91 Billion |
| **NFT Ticketing Growth** | 38% CAGR |
| **Ticket Fraud Loss** | $5+ Billion annually |
| **Platform Fee Savings** | 70%+ vs traditional |
| **Secondary Market Control** | 10-20% royalty capture |

---

## 🌟 Use Cases

### Music Concerts & Festivals
- Prevent scalping with transferability control
- Generate collectible POAPs for attendees
- Offer tier-based VIP experiences
- Capture secondary market royalties

### Sports Events
- Season tickets as NFTs
- Exclusive perks for VIP holders
- Authentic memorabilia integration
- Fan loyalty rewards

### Conferences & Workshops
- Multi-day pass management
- Speaker meet-and-greet perks
- Networking event access tiers
- Educational content unlocks

### Corporate Events
- Employee engagement tracking
- Attendance verification for training
- Tiered access for stakeholders
- Post-event surveys and rewards

---

## 🤝 Contributing

We welcome contributions! Please follow these steps:

1. Fork the repository
2. Create feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit changes (`git commit -m 'Add AmazingFeature'`)
4. Push to branch (`git push origin feature/AmazingFeature`)
5. Open Pull Request

### Code Standards
- Follow Rust style guidelines
- Add unit tests for new functions
- Update documentation
- Run `cargo fmt` before committing
- Ensure all tests pass (`cargo test`)
- Use checked arithmetic for overflow protection

---

## 📦 Project Structure

```
event-ticket-nft/
├── src/
│   └── lib.rs              # Main contract implementation
├── Cargo.toml              # Contract dependencies
├── README.md               # This file
└── target/
    └── wasm32-unknown-unknown/
        └── release/
            └── event_ticket_contract.wasm
```

---

## 🔮 Future Roadmap

### 🎨 Enhanced Features
- **Dynamic NFT metadata** that changes based on attendance
- **Multi-event passes** for festival series
- **Loyalty points system** for repeat attendees
- **Auction-based pricing** for premium tickets
- **Integration with streaming platforms** for virtual events

### 📱 User Experience
- **Mobile wallet integration** for easy check-ins
- **QR code generation** for ticket display
- **Push notifications** for event updates
- **Social media integration** for POAP sharing
- **Gamification elements** for engagement

### 🏢 Enterprise Features
- **White-label solution** for event organizers
- **Analytics dashboard** for ticket sales
- **API for third-party integrations**
- **Bulk ticket management** for corporate events
- **Custom branding** for NFT tickets

### 🌉 Cross-Chain
- **Bridge to Ethereum/Polygon** for broader reach
- **Multi-chain POAP compatibility**
- **Interoperability with OpenSea** and other marketplaces
- **Cross-chain secondary market**

---

## 📄 License

This project is licensed under the MIT License - see [LICENSE](LICENSE) file for details.

---

## 👥 Team

**Project Creator:** [Your Name]  
**GitHub:** [@yourusername](https://github.com/yourusername)  
**Repository:** [event-ticket-nft](https://github.com/yourusername/event-ticket-nft)

---

## 🙏 Acknowledgments

- **Stellar Development Foundation** - For Soroban smart contract platform
- **Rust Community** - For excellent documentation and tooling
- **Freighter Wallet** - For Web3 wallet infrastructure
- **IPFS** - For decentralized metadata storage
- **GET Protocol** - For NFT ticketing inspiration

---

## 📞 Support

For questions, issues, or contributions:
- **GitHub Issues:** [Report a bug or request a feature](https://github.com/yourusername/event-ticket-nft/issues)
- **Discussions:** [Join the community discussion](https://github.com/yourusername/event-ticket-nft/discussions)

---

## 🎯 Quick Links

- [Stellar Developer Documentation](https://developers.stellar.org/)
- [Soroban Documentation](https://soroban.stellar.org/docs)
- [Rust Programming Language](https://www.rust-lang.org/)
- [Stellar CLI Tools](https://developers.stellar.org/docs/tools/stellar-cli)

---

**⭐ Star this repo if you found it useful!**

**🚀 Deploy your own Event Ticket NFT contract today and revolutionize event management!**

---

## 🎪 Example Event Configuration

```rust
// Sample event initialization
EventMetadata {
    name: "Web3 Conference 2025",
    symbol: "W3C25",
    description: "The ultimate blockchain and Web3 conference",
    venue: "San Francisco Convention Center",
    event_date: 1735689600,        // Jan 1, 2025
    event_end_date: 1735776000,    // Jan 2, 2025
    image_uri: "ipfs://QmEventBanner",
    organizer_info: "Web3 Foundation"
}

// VIP Tier
TicketTier {
    name: "VIP Access",
    price: 1_000_000_000,          // 100 XLM
    max_supply: 100,
    remaining: 100,
    perks: ["Backstage", "Meet & Greet", "Lounge", "Merchandise"],
    transferable: true
}

// Early Bird (20% off until Nov 30)
EarlyBird {
    discount_percent: 20,
    expiry_timestamp: 1733011200
}
```

---

## 💰 Revenue Model

| Revenue Stream | Percentage | Description |
|----------------|------------|-------------|
| **Primary Sales** | 95-100% | Initial ticket sales minus fees |
| **Secondary Royalties** | 5-20% | Resale commission (configurable) |
| **Referral Deductions** | 5% | Paid to referrers from sale price |
| **Perk Sales** | 100% | Additional revenue from upgrades |

**Example Calculation:**
- Ticket Price: 100 XLM
- Early Bird (20% off): 80 XLM
- Referral (5%): 4 XLM goes to referrer
- Organizer receives: 76 XLM
- Secondary sale at 120 XLM with 10% royalty:
  - Seller receives: 108 XLM
  - Organizer receives: 12 XLM

---

**Built with ❤️ on Stellar Blockchain**
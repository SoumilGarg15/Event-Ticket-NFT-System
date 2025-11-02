#[cfg(test)]
mod tests {
    use crate::*;

    // Helper function to create a test event
    fn create_test_event() -> EventContract {
        EventContract::new(
            "owner".to_string(),
            5,
            50,
            true,
            20,
            "EventName".to_string(),
            "EventSymbol".to_string(),
        ).unwrap()
    }

    #[test]
    fn test_event_creation() {
        let event = create_test_event();
        assert_eq!(event.owner, "owner");
        assert_eq!(event.event_name, "EventName");
        assert_eq!(event.event_symbol, "EventSymbol");
        assert_eq!(event.price, 50);
        assert_eq!(event.num_tickets, 5);
        assert_eq!(event.num_tickets_left, 5);
        assert_eq!(event.can_be_resold, true);
        assert_eq!(event.royalty_percent, 20);
        assert_eq!(event.stage, Stage::Prep);
        assert_eq!(event.is_cancelled, false);
    }

    #[test]
    fn test_invalid_constructor_arguments() {
        // Invalid royalty percent
        let result = EventContract::new(
            "owner".to_string(),
            5,
            50,
            true,
            101,
            "EventName".to_string(),
            "EventSymbol".to_string(),
        );
        assert!(result.is_err());

        // Invalid number of tickets
        let result = EventContract::new(
            "owner".to_string(),
            0,
            50,
            true,
            20,
            "EventName".to_string(),
            "EventSymbol".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_buy_ticket_success() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        assert_eq!(ticket_id, 0);
        assert_eq!(event.num_tickets_left, 4);
        assert_eq!(event.get_ticket_count("buyer1"), 1);
        assert_eq!(event.get_balance("owner"), 50);
    }

    #[test]
    fn test_buy_ticket_wrong_stage() {
        let mut event = create_test_event();
        // Stage is Prep by default
        let result = event.buy_ticket("buyer1".to_string(), 50);
        assert!(result.is_err());
    }

    #[test]
    fn test_buy_ticket_insufficient_payment() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let result = event.buy_ticket("buyer1".to_string(), 49);
        assert!(result.is_err());
    }

    #[test]
    fn test_buy_ticket_with_overpayment() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 51).unwrap();
        assert_eq!(event.get_balance("buyer1"), 1);
        assert_eq!(event.get_balance("owner"), 50);
    }

    #[test]
    fn test_buy_ticket_no_tickets_left() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        // Buy all tickets
        for i in 1..=5 {
            event.buy_ticket(format!("buyer{}", i), 50).unwrap();
        }

        // Try to buy one more
        let result = event.buy_ticket("buyer6".to_string(), 50);
        assert!(result.is_err());
    }

    #[test]
    fn test_set_ticket_for_sale() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        event.set_ticket_for_sale(ticket_id, "buyer1", 100).unwrap();

        let ticket = event.get_ticket(ticket_id).unwrap();
        assert_eq!(ticket.status, TicketStatus::AvailableForSale);
        assert_eq!(ticket.resale_price, 100);
    }

    #[test]
    fn test_set_ticket_for_sale_not_owner() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        let result = event.set_ticket_for_sale(ticket_id, "buyer2", 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_set_ticket_for_sale_used_ticket() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::CheckinOpen).unwrap();
        event.set_ticket_to_used(ticket_id, "buyer1").unwrap();

        event.set_stage("owner", Stage::Active).unwrap();
        let result = event.set_ticket_for_sale(ticket_id, "buyer1", 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_buy_ticket_from_user() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        // Buyer1 buys ticket
        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        // Buyer1 sets ticket for sale
        event.set_ticket_for_sale(ticket_id, "buyer1", 100).unwrap();
        
        // Buyer1 approves buyer2
        event.approve_buyer(ticket_id, "buyer1", "buyer2".to_string()).unwrap();
        
        // Buyer2 buys from buyer1
        event.buy_ticket_from_user(ticket_id, "buyer2".to_string(), 100).unwrap();

        let ticket = event.get_ticket(ticket_id).unwrap();
        assert_eq!(ticket.owner, "buyer2");
        assert_eq!(ticket.status, TicketStatus::Valid);
        
        // Check balances (80 to seller, 20 royalty to owner)
        assert_eq!(event.get_balance("buyer1"), 80);
        assert_eq!(event.get_balance("owner"), 70); // 50 from initial + 20 royalty
    }

    #[test]
    fn test_buy_ticket_from_user_with_overpayment() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        event.set_ticket_for_sale(ticket_id, "buyer1", 100).unwrap();
        event.approve_buyer(ticket_id, "buyer1", "buyer2".to_string()).unwrap();
        
        event.buy_ticket_from_user(ticket_id, "buyer2".to_string(), 105).unwrap();

        // Check buyer2 got 5 back as overpayment
        assert_eq!(event.get_balance("buyer2"), 5);
    }

    #[test]
    fn test_set_ticket_to_used() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::CheckinOpen).unwrap();
        event.set_ticket_to_used(ticket_id, "buyer1").unwrap();

        let ticket = event.get_ticket(ticket_id).unwrap();
        assert_eq!(ticket.status, TicketStatus::Used);
    }

    #[test]
    fn test_set_ticket_to_used_wrong_stage() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        // Still in Active stage
        let result = event.set_ticket_to_used(ticket_id, "buyer1");
        assert!(result.is_err());
    }

    #[test]
    fn test_set_ticket_to_used_not_owner() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        let ticket_id = event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::CheckinOpen).unwrap();
        let result = event.set_ticket_to_used(ticket_id, "buyer2");
        assert!(result.is_err());
    }

    #[test]
    fn test_user_withdraw_overpayment() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 51).unwrap();
        
        let amount = event.withdraw("buyer1").unwrap();
        assert_eq!(amount, 1);
        assert_eq!(event.get_balance("buyer1"), 0);
    }

    #[test]
    fn test_user_withdraw_no_balance() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        let result = event.withdraw("buyer1");
        assert!(result.is_err());
    }

    #[test]
    fn test_user_withdraw_after_cancellation() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 51).unwrap();
        
        event.set_stage("owner", Stage::Cancelled).unwrap();
        
        let amount = event.withdraw("buyer1").unwrap();
        // Should get overpayment (1) + ticket refund (50)
        assert_eq!(amount, 51);
    }

    #[test]
    fn test_user_cannot_withdraw_twice_after_cancellation() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::Cancelled).unwrap();
        
        event.withdraw("buyer1").unwrap();
        let result = event.withdraw("buyer1");
        assert!(result.is_err());
    }

    #[test]
    fn test_owner_withdraw() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::Closed).unwrap();
        
        let amount = event.withdraw("owner").unwrap();
        assert_eq!(amount, 50);
        assert_eq!(event.get_balance("owner"), 0);
    }

    #[test]
    fn test_owner_cannot_withdraw_wrong_stage() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        // Not in Closed stage
        let result = event.withdraw("owner");
        assert!(result.is_err());
    }

    #[test]
    fn test_owner_cannot_withdraw_twice() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::Closed).unwrap();
        
        event.withdraw("owner").unwrap();
        let result = event.withdraw("owner");
        assert!(result.is_err());
    }

    #[test]
    fn test_owner_no_balance_after_cancellation() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        event.set_stage("owner", Stage::Cancelled).unwrap();
        event.set_stage("owner", Stage::Closed).unwrap();
        
        let result = event.withdraw("owner");
        assert!(result.is_err()); // No balance to withdraw
    }

    #[test]
    fn test_set_stage_only_owner() {
        let mut event = create_test_event();
        
        let result = event.set_stage("buyer1", Stage::Active);
        assert!(result.is_err());
        
        event.set_stage("owner", Stage::Active).unwrap();
        assert_eq!(event.stage, Stage::Active);
    }

    #[test]
    fn test_event_cancellation() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        assert_eq!(event.get_balance("owner"), 50);
        
        event.set_stage("owner", Stage::Cancelled).unwrap();
        
        assert_eq!(event.is_cancelled, true);
        assert_eq!(event.get_balance("owner"), 0); // Deducted
    }

    // EventCreator tests
    #[test]
    fn test_event_creator_creation() {
        let creator = EventCreator::new();
        assert_eq!(creator.event_count(), 0);
    }

    #[test]
    fn test_create_event() {
        let mut creator = EventCreator::new();
        
        let event_index = creator.create_event(
            "owner".to_string(),
            5,
            50,
            true,
            20,
            "EventName".to_string(),
            "EventSymbol".to_string(),
        ).unwrap();
        
        assert_eq!(event_index, 0);
        assert_eq!(creator.event_count(), 1);
        
        let event = creator.get_event(0).unwrap();
        assert_eq!(event.event_name, "EventName");
    }

    #[test]
    fn test_create_multiple_events() {
        let mut creator = EventCreator::new();
        
        creator.create_event(
            "owner1".to_string(),
            5,
            50,
            true,
            20,
            "Event1".to_string(),
            "E1".to_string(),
        ).unwrap();
        
        creator.create_event(
            "owner2".to_string(),
            10,
            100,
            false,
            15,
            "Event2".to_string(),
            "E2".to_string(),
        ).unwrap();
        
        assert_eq!(creator.event_count(), 2);
        
        let event1 = creator.get_event(0).unwrap();
        let event2 = creator.get_event(1).unwrap();
        
        assert_eq!(event1.event_name, "Event1");
        assert_eq!(event2.event_name, "Event2");
    }

    #[test]
    fn test_get_event_mut() {
        let mut creator = EventCreator::new();
        
        creator.create_event(
            "owner".to_string(),
            5,
            50,
            true,
            20,
            "EventName".to_string(),
            "EventSymbol".to_string(),
        ).unwrap();
        
        let event = creator.get_event_mut(0).unwrap();
        event.set_stage("owner", Stage::Active).unwrap();
        
        let event = creator.get_event(0).unwrap();
        assert_eq!(event.stage, Stage::Active);
    }

    #[test]
    fn test_royalty_calculation() {
        let mut event = create_test_event();
        event.set_stage("owner", Stage::Active).unwrap();

        // Initial balance
        let initial_owner_balance = 50;
        
        // Buyer1 buys ticket
        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        
        // Buyer1 sells for 100
        event.set_ticket_for_sale(0, "buyer1", 100).unwrap();
        event.approve_buyer(0, "buyer1", "buyer2".to_string()).unwrap();
        event.buy_ticket_from_user(0, "buyer2".to_string(), 100).unwrap();
        
        // Royalty is 20% of 100 = 20
        // Seller gets 80
        assert_eq!(event.get_balance("owner"), initial_owner_balance + 20);
        assert_eq!(event.get_balance("buyer1"), 80);
    }

    #[test]
    fn test_complete_event_lifecycle() {
        let mut event = create_test_event();
        
        // Prep stage
        assert_eq!(event.stage, Stage::Prep);
        
        // Activate event
        event.set_stage("owner", Stage::Active).unwrap();
        
        // Sell tickets
        event.buy_ticket("buyer1".to_string(), 50).unwrap();
        event.buy_ticket("buyer2".to_string(), 50).unwrap();
        
        // Open check-in
        event.set_stage("owner", Stage::CheckinOpen).unwrap();
        
        // Use tickets
        event.set_ticket_to_used(0, "buyer1").unwrap();
        event.set_ticket_to_used(1, "buyer2").unwrap();
        
        // Close event
        event.set_stage("owner", Stage::Closed).unwrap();
        
        // Owner withdraws
        let amount = event.withdraw("owner").unwrap();
        assert_eq!(amount, 100);
    }
}
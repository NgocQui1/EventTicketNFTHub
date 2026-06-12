#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    symbol_short, Address, Env, String, Vec,
};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Event(u32),
    Ticket(u32),
    EventCounter,
    TicketCounter,
}

#[derive(Clone)]
#[contracttype]
pub struct Event {
    pub id: u32,
    pub name: String,
    pub organizer: Address,
    pub active: bool,
}

#[derive(Clone)]
#[contracttype]
pub struct Ticket {
    pub id: u32,
    pub event_id: u32,
    pub owner: Address,
    pub used: bool,
}

#[contract]
pub struct EventTicketContract;

#[contractimpl]
impl EventTicketContract {

    // ---------------------------
    // Initialize
    // ---------------------------
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::EventCounter, &0u32);
        env.storage().instance().set(&DataKey::TicketCounter, &0u32);
    }

    // ---------------------------
    // Create Event
    // ---------------------------
    pub fn create_event(
        env: Env,
        organizer: Address,
        name: String,
    ) -> u32 {

        organizer.require_auth();

        let mut counter: u32 = env
            .storage()
            .instance()
            .get(&DataKey::EventCounter)
            .unwrap();

        counter += 1;

        let event = Event {
            id: counter,
            name,
            organizer,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Event(counter), &event);

        env.storage()
            .instance()
            .set(&DataKey::EventCounter, &counter);

        counter
    }

    // ---------------------------
    // Mint Ticket
    // ---------------------------
    pub fn mint_ticket(
        env: Env,
        event_id: u32,
        owner: Address,
    ) -> u32 {

        owner.require_auth();

        let event: Event = env
            .storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .unwrap();

        if !event.active {
            panic!("event inactive");
        }

        let mut counter: u32 = env
            .storage()
            .instance()
            .get(&DataKey::TicketCounter)
            .unwrap();

        counter += 1;

        let ticket = Ticket {
            id: counter,
            event_id,
            owner,
            used: false,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(counter), &ticket);

        env.storage()
            .instance()
            .set(&DataKey::TicketCounter, &counter);

        counter
    }

    // ---------------------------
    // Transfer Ticket
    // ---------------------------
    pub fn transfer_ticket(
        env: Env,
        ticket_id: u32,
        from: Address,
        to: Address,
    ) {

        from.require_auth();

        let mut ticket: Ticket = env
            .storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap();

        if ticket.owner != from {
            panic!("not owner");
        }

        if ticket.used {
            panic!("ticket already used");
        }

        ticket.owner = to;

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(ticket_id), &ticket);
    }

    // ---------------------------
    // Check In
    // ---------------------------
    pub fn check_in(
        env: Env,
        ticket_id: u32,
        owner: Address,
    ) {

        owner.require_auth();

        let mut ticket: Ticket = env
            .storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap();

        if ticket.owner != owner {
            panic!("invalid owner");
        }

        if ticket.used {
            panic!("already checked in");
        }

        ticket.used = true;

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(ticket_id), &ticket);
    }

    // ---------------------------
    // Clawback Ticket
    // ---------------------------
    pub fn clawback_ticket(
        env: Env,
        ticket_id: u32,
    ) {

        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        admin.require_auth();

        let mut ticket: Ticket = env
            .storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap();

        ticket.used = true;

        env.storage()
            .persistent()
            .set(&DataKey::Ticket(ticket_id), &ticket);
    }

    // ---------------------------
    // Cancel Event
    // ---------------------------
    pub fn cancel_event(
        env: Env,
        event_id: u32,
    ) {

        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        admin.require_auth();

        let mut event: Event = env
            .storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .unwrap();

        event.active = false;

        env.storage()
            .persistent()
            .set(&DataKey::Event(event_id), &event);
    }

    // ---------------------------
    // View Ticket
    // ---------------------------
    pub fn get_ticket(
        env: Env,
        ticket_id: u32,
    ) -> Ticket {

        env.storage()
            .persistent()
            .get(&DataKey::Ticket(ticket_id))
            .unwrap()
    }

    // ---------------------------
    // View Event
    // ---------------------------
    pub fn get_event(
        env: Env,
        event_id: u32,
    ) -> Event {

        env.storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .unwrap()
    }
}
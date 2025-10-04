use mollusk_svm::{result::Check, Mollusk, MolluskContext};
use mollusk_svm::account_store::AccountStore;
use solana_instruction::{Instruction, AccountMeta};
use solana_account::Account;
use solana_pubkey::Pubkey;
use std::collections::HashMap;
use std::env;
use std::str::FromStr;
use solana_clock::Clock;

// Simple in-memory account store implementation
#[derive(Default)]
struct InMemoryAccountStore {
    accounts: HashMap<Pubkey, Account>,
}

impl AccountStore for InMemoryAccountStore {
    fn get_account(&self, pubkey: &Pubkey) -> Option<Account> {
        self.accounts.get(pubkey).cloned()
    }

    fn store_account(&mut self, pubkey: Pubkey, account: Account) {
        self.accounts.insert(pubkey, account);
    }
}

fn init<AS: AccountStore>(context: &MolluskContext<AS>, program_id: Pubkey, instruction_data: &[u8], accounts: Vec<AccountMeta>) {
    let instruction = Instruction::new_with_bytes(program_id, instruction_data, accounts);
    context.process_and_validate_instruction(&instruction, &[Check::success(), Check::all_rent_exempt()]);
}

fn run(program_name: &str, instruction_data: &[u8], instruction_accounts: Vec<AccountMeta>, init_clock: &Clock, init_exec: usize, clock: Clock) {
    let payer_id = Pubkey::from_str("11157t3sqMV725NVRLrVQbAu98Jjfk1uCKehJnXXQs").unwrap();
    let program_id = Pubkey::from_str("ccdrffnha6dB7JCmiM4XHfBVbGiYoCsfDnphQXwGJW1").unwrap();
    let state_id = Pubkey::from_str("csGMK41xQr5UAiSaoMYQeUXZT4V6RvyQ9CwHTW59fBr").unwrap();
    let system_id = solana_system_program::id();
    let clock_id = solana_clock::sysvar::ID;

    unsafe {
        env::set_var("BPF_OUT_DIR", "../ccd/");
    }
    let mollusk = Mollusk::new(&program_id, program_name);
    let store = {
        let mut store = InMemoryAccountStore::default();
        store.store_account(payer_id, Account {
            lamports: 1000000000,
            data: vec![],
            owner: system_id,
            executable: false,
            rent_epoch: 18446744073709551615,
        });
        store.store_account(state_id, Account {
            lamports: 1000000000,
            data: vec![],
            owner: program_id,
            executable: false,
            rent_epoch: 18446744073709551615,
        });
        store
    };
    let mut context = mollusk.with_context(store);
    context.mollusk.sysvars.clock = init_clock.clone();
    for _ in 0..init_exec {
        init(&context, program_id, &instruction_data, instruction_accounts.clone());
    }
    context.mollusk.sysvars.clock = clock;

    let instruction = Instruction::new_with_bytes(program_id, &instruction_data, instruction_accounts);
    let result = context.process_and_validate_instruction(&instruction, &[/* Check::all_rent_exempt() */]);
    println!("{:?}", result.program_result);
    let state_account = context.account_store.borrow().get_account(&state_id).unwrap();
    println!("{:?}", state_account);
}

fn main() {
    let payer_id = Pubkey::from_str("11157t3sqMV725NVRLrVQbAu98Jjfk1uCKehJnXXQs").unwrap();
    let program_id = Pubkey::from_str("ccdrffnha6dB7JCmiM4XHfBVbGiYoCsfDnphQXwGJW1").unwrap();
    let state_id = Pubkey::from_str("csGMK41xQr5UAiSaoMYQeUXZT4V6RvyQ9CwHTW59fBr").unwrap();
    let system_id = solana_system_program::id();
    let clock_id = solana_clock::sysvar::ID;

    // let instruction_data = [21, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new_readonly(system_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 20,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 22,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd21", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd21", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [200, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 100,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 20000000,
    // };
    // run("ccd22", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd22", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [200, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 86400,
    // };
    // run("ccd23", &instruction_data, instruction_accounts.clone(), &init_clock, 2, clock1);
    // run("ccd23", &instruction_data, instruction_accounts.clone(), &init_clock, 2, clock2);

    // let instruction_data = [42, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new(payer_id, true),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 41,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 43,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd24", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd24", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 42,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 43,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 45,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd25", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd25", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [1, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 42,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 42,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 43,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd26", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd26", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [1, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 42,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 43,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 44,
    // };
    // run("ccd27", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd27", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [1, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 42,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 100,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 103,
    // };
    // run("ccd28", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd28", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [1, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 100,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 102,
    // };
    // run("ccd29", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd29", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [1, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 100,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 101,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd30", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd30", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [31, 0, 0, 0, 0, 0, 0, 0];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 30,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 32,
    //     unix_timestamp: 0,
    // };
    // run("ccd31", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd31", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 32,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 33,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 34,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("ccd32", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("ccd32", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 1187,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 1189,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("epoch12", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("epoch12", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 141,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 142,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("epoch16", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("epoch16", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    //     AccountMeta::new(payer_id, true),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 1,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("epoch19", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("epoch19", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 1735689600,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 1735689601,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("epochstart10", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("epochstart10", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 332,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 333,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("epochstart15", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("epochstart15", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 1,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 1,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 11101,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 1,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 11102,
    // };
    // run("epochstart18", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("epochstart18", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 1,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 2,
    //     unix_timestamp: 0,
    // };
    // run("leaderscheduleepoch11", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("leaderscheduleepoch11", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    let instruction_data = [];
    let instruction_accounts = vec![
        AccountMeta::new(state_id, false),
    ];
    let init_clock  = Clock {
        slot: 0,
        epoch_start_timestamp: 0,
        epoch: 0,
        leader_schedule_epoch: 0,
        unix_timestamp: 0,
    };
    let clock1: Clock = Clock {
        slot: 0,
        epoch_start_timestamp: 0,
        epoch: 0,
        leader_schedule_epoch: 41,
        unix_timestamp: 0,
    };
    let clock2 = Clock {
        slot: 0,
        epoch_start_timestamp: 0,
        epoch: 0,
        leader_schedule_epoch: 42,
        unix_timestamp: 0,
    };
    run("leaderscheduleepoch17", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    run("leaderscheduleepoch17", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 100000,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 1,
    //     unix_timestamp: 1638316800,
    // };
    // let clock2 = Clock {
    //     slot: 100001,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 2,
    //     unix_timestamp: 1638316801,
    // };
    // run("mixslotts14", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("mixslotts14", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 1,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 3600,
    // };
    // let clock2 = Clock {
    //     slot: 101,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 3601,
    // };
    // run("mixslotts20", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock1);
    // run("mixslotts20", &instruction_data, instruction_accounts.clone(), &init_clock, 1, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(payer_id, false),
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 999,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 1000,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("slot1", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("slot1", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 4999,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 5000,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("slot2", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("slot2", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 9000,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock2 = Clock {
    //     slot: 9025,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // run("slot33", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("slot33", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316799,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316850,
    // };
    // run("timestamp3", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("timestamp3", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638288000,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638288001,
    // };
    // run("timestamp7", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("timestamp7", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 39,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 40,
    // };
    // run("timestamp8", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("timestamp8", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 111,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 112,
    // };
    // run("timestamp9", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("timestamp9", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 86400000,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 86400001,
    // };
    // run("ts4", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("ts4", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1735689600,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1735689601,
    // };
    // run("ts5", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("ts5", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new_readonly(clock_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316799,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316800,
    // };
    // run("ts6", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("ts6", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);

    // let instruction_data = [];
    // let instruction_accounts = vec![
    //     AccountMeta::new_readonly(state_id, false),
    // ];
    // let init_clock  = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 0,
    // };
    // let clock1: Clock = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316800,
    // };
    // let clock2 = Clock {
    //     slot: 0,
    //     epoch_start_timestamp: 0,
    //     epoch: 0,
    //     leader_schedule_epoch: 0,
    //     unix_timestamp: 1638316801,
    // };
    // run("ts13", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock1);
    // run("ts13", &instruction_data, instruction_accounts.clone(), &init_clock, 0, clock2);
}

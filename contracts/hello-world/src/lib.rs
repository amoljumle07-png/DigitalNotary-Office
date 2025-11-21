#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, Bytes, symbol_short};

const NOTARY_DATA: Symbol = symbol_short!("NOTRYDAT");

#[contracttype]
#[derive(Clone)]
pub struct NotaryRecord {
    pub record_id: u64,
    pub document_hash: Bytes,
    pub notary: Symbol,
    pub timestamp: u64,
    pub verified: bool,
}

#[contract]
pub struct DigitalNotaryOffice;

#[contractimpl]
impl DigitalNotaryOffice {
    // Notarize a document by storing its hash on blockchain
    pub fn notarize_document(env: Env, record_id: u64, document_hash: Bytes, notary: Symbol) {
        let timestamp = env.ledger().timestamp();
        
        let record = NotaryRecord {
            record_id,
            document_hash,
            notary,
            timestamp,
            verified: true,
        };
        env.storage().instance().set(&record_id, &record);
    }

    // Verify a document by comparing its hash with stored record
    pub fn verify_document(env: Env, record_id: u64, provided_hash: Bytes) -> bool {
        let record: Option<NotaryRecord> = env.storage().instance().get(&record_id);
        
        match record {
            Some(r) => r.document_hash == provided_hash && r.verified,
            None => false,
        }
    }

    // Check if a document exists in the notary system
    pub fn document_exists(env: Env, record_id: u64) -> bool {
        let record: Option<NotaryRecord> = env.storage().instance().get(&record_id);
        record.is_some()
    }

    // Retrieve complete notarization record details
    pub fn get_notary_record(env: Env, record_id: u64) -> Option<NotaryRecord> {
        env.storage().instance().get(&record_id)
    }
}

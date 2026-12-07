//! A Monero wallet library built on `monero-oxide` and `monero-wallet` that
//! runs natively and on `wasm32-unknown-unknown`.
//!
//! - Seeds and keys: [`seed_compat`], [`bip39_conv`], [`derive_keys`],
//!   [`derive_address`], [`wallet_keys_file`]
//! - Daemon RPC: [`monero_rpc`]
//! - Scanning: [`scanner`], [`scan_coordinator`]
//! - Wallet state: [`wallet_state`], [`wallet_output`], [`ring_db`]
//! - Sending: [`tx_prepare`], [`tx_builder`], [`fee_estimate`],
//!   [`coin_selection`]
//! - Cold signing and wallet2 interop: [`unsigned_tx`], [`epee_compat`],
//!   [`key_image_import`], [`key_image_signing`], [`ur_codec`]
//! - Encryption of wallet data: [`encryption`]
//!
//! ```
//! use monero_rust::{derive_address, generate_seed, Network, SeedFormat};
//!
//! # fn main() -> Result<(), String> {
//! let seed = generate_seed(SeedFormat::Polyseed)?;
//! let address = derive_address(&seed, Network::Mainnet, "")?;
//! assert!(address.to_string().starts_with('4'));
//! # Ok(())
//! # }
//! ```

// Compatibility wrappers call deprecated fixed-fee entry points internally.
#![allow(deprecated)]

mod checkpoints;
mod rpc_client_id;
mod safe_epee;

// Core modules
pub mod bip39_conv;
pub mod coin_selection;
pub mod crypto;
pub(crate) mod decoy_select;
pub mod encryption;
pub mod key_image_import;
pub mod monero_rpc;
pub mod ring_db;
pub mod scan_coordinator;
pub mod scanner;
pub mod seed_compat;
pub mod wallet_output;
pub mod wallet_state;

// Transaction building
pub mod epee_compat;
pub mod fee_estimate;
pub mod key_image_signing;
pub mod signed_tx_checks;
pub mod tx_builder;
pub mod tx_prepare;
pub mod tx_utils;
pub mod txset_checks;
pub mod unsigned_tx;
pub mod ur_codec;
pub mod validation;
pub use tx_builder::native;
pub use tx_prepare::{
    prepare_send_inputs, prepare_send_inputs_at, prepare_send_inputs_at_with_fee,
    prepare_send_inputs_with_fee, prepare_send_inputs_with_rpc, prepare_sweep_inputs,
    prepare_sweep_inputs_at, prepare_sweep_inputs_at_with_fee,
    prepare_sweep_inputs_from_subaddresses, prepare_sweep_inputs_from_subaddresses_with_rpc,
    prepare_sweep_inputs_with_fee, prepare_sweep_inputs_with_rpc, prepare_sweep_transactions,
    prepare_sweep_transactions_with_rpc, PreparedInputs, SweepSubaddresses,
};
pub use tx_utils::{
    adjust_recipients_for_fee, classify_broadcast_error, subtract_fee_from_recipients,
};

// -- Wallet state & output types --
pub use wallet_output::WalletOutput;
pub use wallet_state::{
    block_id_from_hex, is_spendable, is_spendable_at, Balance, BlockHashChain, BlockId,
    ChangeOutputRef, PendingSpend, RollbackResult, SpentConflict, TrackedTransaction, TxStatus,
    WalletState, MAX_REORG_DEPTH, PENDING_SPEND_TTL_SECS,
};

pub use ring_db::{RingDatabase, RingPersister, RingsNotPersisted};

// -- Coin selection --
pub use coin_selection::{
    estimate_fee, estimate_fee_with_rate, find_best_combination, fractional_threshold,
    select_inputs, select_inputs_with_fee, select_inputs_with_fee_and_rng, CoinSelectionResult,
    DUST_THRESHOLD,
};

// -- Scan coordination --
pub use scan_coordinator::{
    apply_processed_batch, compute_lookahead, filter_outputs_by_accounts,
    process_batch_with_reorg_detection, process_single_wallet_batch, sync_progress,
    BlockOutputSummary, ProcessedBatch, ReorgInfo, ScanBatchOutcome, SyncProgress,
};

// -- BIP39 conversion --
pub use bip39_conv::{bip39_to_legacy_mnemonic, generate_bip39, validate_bip39};

// -- Encryption --
pub use encryption::{decrypt, derive_key_fresh, encrypt, encrypt_with_key, EncryptionError};

// -- Key image import --
pub use key_image_import::{
    extract_key_image_hex, parse_rpc_export, verify_and_extract, verify_key_image_signature,
    KeyImageImportResult, SignedKeyImage, SignedKeyImageImport,
};

// -- Scanning --
pub use monero_wallet::address::{MoneroAddress, Network};
pub use scanner::{
    cached_scanner_for_wallet,
    daemon_height,
    // Key derivation
    derive_address,
    derive_address_from_view_only,
    derive_keys,
    derive_keys_from_view_only,
    derive_subaddress,
    fetch_blocks_batch,
    fetch_blocks_batch_with_history,
    generate_seed,
    genesis_block_hash,
    // Single-block scanning
    key_image_spent_status,
    // View-only wallet
    parse_view_only_keys,
    process_batch_multi_wallet_response,
    process_batch_response,
    process_fetched_batch,
    process_fetched_batch_cached,
    process_fetched_batch_multi_wallet,
    process_fetched_batch_multi_wallet_cached,
    resolve_seed,
    resolve_seed_bip39,
    // Mempool scanning
    scan_mempool,
    scan_pool_update,
    seed_birthday,
    // Fingerprint computation
    spend_key_fingerprint,
    validate_seed,
    // Types
    BlockScanResult,
    CachedScanner,
    CachedScanners,
    DerivedKeys,
    // Double-buffered pipelining
    FetchedBlocks,
    Lookahead,
    MempoolScanResult,
    MempoolView,
    MultiWalletScanResult,
    PoolUpdate,
    Refresh,
    SeedFormat,
    WalletScanConfig,
    WalletScanData,
    // Constants
    DEFAULT_LOOKAHEAD,
};

#[cfg(not(target_arch = "wasm32"))]
pub use scanner::{
    fetch_blocks_batch_with_history_url, fetch_blocks_batch_with_url, get_daemon_height,
    is_key_image_spent, scan_block_for_outputs_with_url,
    scan_block_for_outputs_with_url_and_lookahead, scan_block_multi_wallet_with_url,
    scan_blocks_batch_multi_wallet_with_url, scan_blocks_batch_with_history_url,
    scan_blocks_batch_with_url, scan_mempool_for_outputs,
    scan_mempool_for_outputs_with_account_lookahead, scan_mempool_for_outputs_with_lookahead,
};

#[cfg(not(target_arch = "wasm32"))]
pub use scanner::scan_block_multi_wallet;

#[cfg(target_arch = "wasm32")]
pub use scanner::scan_block_multi_wallet_wasm;

// -- .keys file import --
pub mod wallet_keys_file;
pub use wallet_keys_file::{
    decrypt_keys_data, encrypt_keys_data, parse_decrypted_keys, ImportedKeysFile,
};
#[cfg(not(target_arch = "wasm32"))]
pub use wallet_keys_file::{decrypt_keys_file, read_keys_file, write_keys_file};

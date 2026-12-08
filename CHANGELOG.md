# Changelog

## 0.0.4 - 2026-12-08

The first release since 0.0.3, and a rewrite. 0.0.3 was a small command-line
tool and C library on `monero-serai`. This is a wallet library on
`monero-oxide` and `monero-wallet` for native and wasm32 targets, and none of
the 0.0.3 API remains. The entries below cover the most recent work, not
everything since 0.0.3.

### Added

- Added priority-aware fee policies and RPC-backed preparation APIs for sends
  and sweeps.
- Added a durable ring database interface that records rings and decoy candidate
  sets across transaction rebuilds, restarts, imports, and reorgs.
- Added wallet refresh and mempool state types, pruned-block scanning, and
  explicit handling for deeper reorgs.
- Added checks for unsigned and signed wallet2 transaction sets and for
  transactions returned by an offline signer before relay.
- Added support for wallet2 ASCII-armored exports and keys files with configured
  KDF rounds.
- Added hostile-node, restricted-node, cold-signing, ring-reuse, fee, input
  selection, regtest, stagenet, and statistical comparison harnesses.
- Polyseeds can be imported in any of the ten Polyseed languages, typed in
  NFC or NFKD, and are written back in the language they were imported in.
  Generation stays English. A phrase that is a different valid seed in two
  languages is rejected with `SeedError::AmbiguousPolyseedLanguage`. This
  adds `unicode-normalization` as a direct dependency.

### Changed

- Replaced the `wallet_compat` types with `monero-wallet` outputs, decoys, view
  pairs, and fee-rate types, and moved fee estimation into its own module.
- Changed `monero-wallet` 0.2.0 from a patched vendored dependency to the
  published crate.
- Changed transaction preparation to expose fee and change bounds, use checked
  amount arithmetic, reject zero-value destinations, and split or stop adding
  inputs when a transaction reaches its configured weight policy.
- Changed sweep preparation to support explicit subaddress selection and
  multiple transactions.
- Changed scanning to persist global output indexes and spend heights, validate
  batch ancestry and output indexes, track pool outputs and spends, retain
  duplicate-key recovery data, and store block IDs as bytes.
- Changed daemon RPC handling to bound response sizes and call durations, slice
  large transaction and key-image requests, distinguish refused or missing
  transactions, and use wallet-specific request headers and client IDs.
- Changed transaction construction to reuse recorded rings, honor local output
  blackballs, persist ring data before export or relay, and check relayed rings
  against the ring database.
- Changed fee handling to support priorities, bound fee rates and quantization
  masks, use conservative transaction-weight bounds, and settle automatic
  priority once per transaction.
- Changed the native unsigned transaction format so it does not carry the view
  key or a preselected change key, binds change to the source account, bounds
  input counts, and mixes signer entropy into transaction seeds.
- Changed keys-file and signing code to redact and zeroize more secret material,
  use fresh encryption IVs, and require canonical signature scalars.
- Replaced vendored Polyseed support with the official `polyseed` crate from
  `monero-oxide/monero-wallet-util`, published as `polyseed-mirror`. Encrypted
  Polyseeds are rejected on import.
- CryptoNight and Epee come from `cuprate-cryptonight-mirror` and
  `monero-epee-bin-serde-mirror` on crates.io, which publish the upstream
  revisions the Git dependencies pinned. No dependency comes from Git.
- `RingPersister` is `Send + Sync` on every target, so `WalletState` is too,
  including on wasm32. Only the persister's futures stay non-`Send` there.
- `resolve_seed` and `resolve_seed_bip39` report seed errors with their
  messages instead of the error's variant name.
- The unit tests run on wasm32 as well as natively.
- Removed the unused `base58-monero` dependency.
- Removed pre-RingCT output reporting, balance accounting, and spend-selection
  handling.

### Fixed

- Fixed output selection across accounts, unlock-height calculation, integrated
  address handling, payment-ID placement, change scanning, and recipient fee
  subtraction.
- Fixed scan rollback, pool cleanup, frozen-output balances, zero-amount output
  handling, duplicate one-time keys, change payment IDs, and multi-wallet chain
  validation.
- Fixed parsing and validation of malformed binary RPC replies, wallet2 files,
  UR frames, key-image imports, and offline signed transactions.

// Extracted by logos-module-atlas from logos-co/logos-zcash-wallet-core-module@75d8218d3d77:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs

pub trait ZcashWalletCoreModule: Send + Sync + 'static {
    /// `{ ok, version, crates }`.
    fn version(&self) -> String;
    /// Starts `create_wallet`, `restore_wallet`, `open_wallet`, `close_wallet`,
    /// `change_password`, `propose` (`{ send }`), `propose_shielding` (`{ address }`),
    /// `propose_migrate_now`, `sign_and_send` (`{ proposalId, password }`), `plan_migration`,
    /// `sign_migration` (`{ planId, digest, password }`), `pause_migration`,
    /// `resume_migration` or `cancel_migration`. `params` is a JSON object. `{ ok, jobId, receipt }`.
    fn start_job(&self, kind: String, params: String) -> String;
    /// `{ ok, jobId, kind, state: queued|running|done|failed|cancelled, error }`.
    fn job_status(&self, job_id: String, receipt: String) -> String;
    /// `{ ok, result }` once done.
    fn job_result(&self, job_id: String, receipt: String) -> String;
    fn ack_job(&self, job_id: String, receipt: String) -> bool;
    fn cancel_job(&self, job_id: String, receipt: String) -> bool;
    /// `{ ok, wallets: [{ name, network, accountUuid, birthdayHeight, createdAt }] }`.
    fn list_wallets(&self, network: String) -> String;
    /// `{ ok, open, name?, network?, accountUuid?, birthdayHeight? }`.
    fn wallet_status(&self) -> String;
    /// `{ ok, sync: { state, tip, fullyScanned, blocksFetched, blocksScanned, ... } }`.
    fn sync_status(&self) -> String;
    /// Spendable, pending and total per pool, in zatoshis. `shielded` is Ironwood plus
    /// Sapling; Orchard, spend-only after NU6.3, is `orchardToMigrate`.
    fn balances(&self, account: String) -> String;
    /// `{ ok, unified, transparent }`: the current shielded-only Unified Address and
    /// the current transparent address.
    fn addresses(&self, account: String) -> String;
    /// A new diversified shielded address.
    fn new_address(&self, account: String) -> String;
    /// `{ ok, valid, kind: unified|sapling|transparent|tex, shielded, receivers? }` or
    /// `{ ok, valid: false, reason }`.
    fn address_valid(&self, text: String, network: String) -> String;
    /// `{ ok, page, pageSize, rows: [{ txid, kind: received|sent|shielded|migration, height,
    /// pending, expired, expiryHeight, time, delta, fee, pools, memos, to, amountMadePublic }] }`.
    fn history(&self, account: String, page: i64) -> String;
    /// The Orchard-to-Ironwood run, if any: status, counts, ZEC migrated, paused, and
    /// whether it needs approval again.
    fn migration_status(&self) -> String;
    /// The recovery phrase, once, after checking the password.
    fn reveal_seed(&self, password: String) -> String;
    /// The account's Unified Full Viewing Key, after checking the password.
    fn export_viewing_key(&self, account: String, password: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

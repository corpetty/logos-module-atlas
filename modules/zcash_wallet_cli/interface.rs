// Extracted by logos-module-atlas from logos-co/logos-zcash-wallet-cli@c211533df4ee:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-zcash-wallet-cli/blob/c211533df4eefc812caf4d534399566f9bc6d12c/rust-lib/src/glue.rs

pub trait ZcashWalletCliModule: Send + Sync + 'static {
    fn caller_identity(&self) -> String;
    fn list_networks(&self) -> String;
    fn set_active_network(&self, network: String) -> String;
    fn list_wallets(&self) -> String;
    fn create_wallet(&self, name: String, password: String) -> String;
    /// `params_json`: `{ name, password, phrase, birthdayHeight }`, best passed as `@file`.
    fn restore_wallet(&self, params_json: String) -> String;
    fn open_wallet(&self, name: String, password: String) -> String;
    fn change_password(&self, old_password: String, new_password: String) -> String;
    fn close_wallet(&self) -> String;
    fn job_status(&self, job_id: String) -> String;
    fn reveal_seed(&self, password: String) -> String;
    fn export_viewing_key(&self, password: String) -> String;
    fn wallet_status(&self) -> String;
    fn sync_status(&self) -> String;
    fn balances(&self) -> String;
    fn receive_info(&self) -> String;
    fn address_new(&self) -> String;
    fn history(&self, page: i64) -> String;
    fn address_valid(&self, text: String) -> String;
    fn servers(&self) -> String;
    fn server_health(&self) -> String;
    fn apply_preset(&self, name: String) -> String;
    fn set_proxy(&self, config_json: String) -> String;
    /// A JSON array of `{ id, url, operator, label?, enabled, classes? }`; needs the custodian role.
    fn set_servers(&self, list_json: String) -> String;
    fn clear_suspect(&self, server_id: String) -> String;
    /// Reads from the local node over IPC, broadcasts over Tor; needs the custodian role.
    fn set_local_node(&self, enabled: bool) -> String;
    fn local_node(&self) -> String;
    /// What goes through Tor on every network: `all`, `identifying` or `none`. Needs the
    /// custodian role, and no wallet open.
    fn set_tor_use(&self, mode: String) -> String;
    fn tor_use(&self) -> String;
    /// `request_json`: `{ recipients: [{ address, amount (zatoshis), memo? }] }` or `{ uri }`.
    fn prepare_send(&self, request_json: String) -> String;
    fn send_status(&self, request_id: String) -> String;
    fn list_sends(&self) -> String;
    /// Needs the approver role; the password is best passed as `@file`.
    fn approve_send(&self, request_id: String, password: String) -> String;
    fn cancel_send(&self, request_id: String) -> String;
    fn prepare_shielding(&self, address: String) -> String;
    fn migration_status(&self) -> String;
    /// `choice` is "private", the ZIP 318 run, or "now": every Orchard note in one
    /// transaction, the whole amount public, then reviewed and approved like a send.
    fn prepare_migration(&self, choice: String) -> String;
    /// Needs the approver role; the password is best passed as `@file`.
    fn approve_migration(&self, plan_id: String, digest: String, password: String) -> String;
    fn pause_migration(&self) -> String;
    fn resume_migration(&self) -> String;
    fn cancel_migration(&self) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

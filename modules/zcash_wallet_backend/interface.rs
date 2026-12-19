// Extracted by logos-module-atlas from logos-co/logos-zcash-wallet-backend@510e9c325886:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs

pub trait ZcashWalletBackendModule: Send + Sync + 'static {
    /// CUSTODIAN. Replaces both roles: `{ approvers?, custodians? }`. Total, and saved.
    fn configure(&self, roles_json: String) -> String;
    /// `{ ok, kind, identity, approvers, custodians }`: who this call came from.
    fn caller_identity(&self) -> String;

    /// `{ ok, networks, active }`.
    fn list_networks(&self) -> String;
    /// CUSTODIAN. Refused while a wallet is open.
    fn set_active_network(&self, network: String) -> String;
    /// `{ ok, wallets }` on the active network.
    fn list_wallets(&self) -> String;

    /// CUSTODIAN. Each returns `{ ok, jobId }`; poll job_status.
    fn create_wallet(&self, name: String, password: String) -> String;
    /// `params_json`: `{ name, password, phrase, birthdayHeight }`.
    fn restore_wallet(&self, params_json: String) -> String;
    fn open_wallet(&self, name: String, password: String) -> String;
    fn change_password(&self, old_password: String, new_password: String) -> String;
    /// Either role.
    fn close_wallet(&self) -> String;
    /// `{ ok, jobId, kind, state, result?, error? }`.
    fn job_status(&self, job_id: String) -> String;

    /// CUSTODIAN. Passed to the engine, which checks the password.
    fn reveal_seed(&self, password: String) -> String;
    fn export_viewing_key(&self, password: String) -> String;

    fn wallet_status(&self) -> String;
    fn sync_status(&self) -> String;
    fn balances(&self) -> String;
    /// `{ ok, unified, transparent }`.
    fn receive_info(&self) -> String;
    /// Either role. A new diversified shielded address.
    fn new_address(&self) -> String;
    /// What kind of address `text` is on the active network, or why it is not one.
    fn address_valid(&self, text: String) -> String;
    /// The engine's history page, newest first.
    fn history(&self, page: i64) -> String;

    /// The node module's view, for the active network.
    fn servers(&self) -> String;
    fn server_health(&self) -> String;
    /// CUSTODIAN. Passed to the node module.
    fn apply_preset(&self, name: String) -> String;
    fn set_proxy(&self, config_json: String) -> String;
    /// `[{ id, url, operator, label?, enabled?, classes? }]`; the preset becomes `custom`.
    fn set_servers(&self, list_json: String) -> String;
    fn clear_suspect(&self, server_id: String) -> String;
    /// CUSTODIAN. The app shows the servers (renewed within 3 minutes) or no longer. With no
    /// wallet open, the active network's servers are checked only while it does.
    fn watch_servers(&self, on: bool) -> String;
    /// CUSTODIAN. Reads from the local node (zebrad_module or zakurad_module) over IPC; sends as set_local_sends says.
    fn set_local_node(&self, enabled: bool) -> String;
    /// CUSTODIAN. Selects which local-node module handles local reads (`zebrad_module`, `zakurad_module`, or `""` for auto).
    fn set_local_node_module(&self, module: String) -> String;
    /// CUSTODIAN. Lets reads of history a pruned local node dropped go to the public servers (over Tor); off by default.
    fn set_pruned_fallback(&self, on: bool) -> String;
    /// CUSTODIAN. Where the active network's chain comes from: `public`, `local` or `own`.
    fn set_chain_source(&self, source: String) -> String;
    /// CUSTODIAN. `{ url, tor, label? }`: the user's own server, which then takes every read, and
    /// the sends as set_local_sends says; an empty url forgets it.
    fn set_own_server(&self, config_json: String) -> String;
    /// CUSTODIAN. With your own node, in Logos or a server at an address, sends go through the
    /// servers over Tor (`servers`) or through your node, with no server contacted (`node`).
    fn set_local_sends(&self, via: String) -> String;
    /// `{ ok, enabled, available, status?, error? }` for the active network.
    fn local_node(&self) -> String;
    /// CUSTODIAN. What goes through Tor on the active network: `all`, `identifying` or `none`.
    /// Refused while a wallet is open or opening.
    fn set_tor_use(&self, mode: String) -> String;
    /// The active network's `{ ok, network, torUse, torUseChosen, torUseMigrated }`, from the
    /// node module.
    fn tor_use(&self) -> String;

    /// Any named module. `request_json`: `{ recipients: [{ address, amount (zatoshis),
    /// memo? }] }` or `{ uri }`, plus `allowMixedPools?`. `{ ok, requestId }`; one open
    /// send per wallet.
    fn prepare_send(&self, request_json: String) -> String;
    /// `{ ok, requestId, state: preparing|previewed|signing|sent|failed|expired|cancelled|unknown,
    /// requester, preview, result, error, ttlSecs }`.
    fn send_status(&self, request_id: String) -> String;
    /// `{ ok, sends: [{ requestId, state, requester }] }`.
    fn list_sends(&self) -> String;
    /// APPROVER. Proves, signs and broadcasts a previewed send with the wallet password.
    fn approve_send(&self, request_id: String, password: String) -> String;
    /// The requester or an approver, until approval.
    fn cancel_send(&self, request_id: String) -> String;
    /// Either role. Shields everything at one transparent address, or with an empty
    /// address every address above the threshold, one transaction each; reviewed and
    /// approved through approve_send like a send. `{ ok, requestId }`.
    fn prepare_shielding(&self, address: String) -> String;

    /// The Orchard-to-Ironwood run: status, counts, ZEC migrated, paused, needs approval.
    fn migration_status(&self) -> String;
    /// Either role. `choice` "private" plans the ZIP 318 run for review: `{ ok, jobId }`, whose
    /// result holds `{ planId, preview }` with the schedule, fees, expiry, the amounts made
    /// public and a digest. "now" moves every spendable Orchard note into Ironwood in one
    /// transaction, the whole amount public, reviewed and approved through approve_send like a
    /// send: `{ ok, requestId }`.
    fn prepare_migration(&self, choice: String) -> String;
    /// APPROVER. Signs exactly the plan reviewed, checked by its digest. `{ ok, jobId }`.
    fn approve_migration(&self, plan_id: String, digest: String, password: String) -> String;
    /// Either role. `{ ok, jobId }`.
    fn pause_migration(&self) -> String;
    fn resume_migration(&self) -> String;
    fn cancel_migration(&self) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

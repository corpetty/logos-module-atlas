// Extracted by logos-module-atlas from logos-co/logos-evm-signer-cli@2cb46d8d2a84:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-evm-signer-cli/blob/2cb46d8d2a8456afa01b26906ffb206d064e26ec/rust-lib/src/glue.rs

pub trait EvmSignerCliModule: Send + Sync + 'static {
    /// `{ ok, held, identity, approvers, custodians, rendered, pending_count, last_error, hint }`.
    fn status(&self) -> String;
    /// The signer manager's queue summaries — never leg detail.
    fn list(&self) -> String;
    /// Claim `handle` for display: the manager's lines, verbatim, this signer's own
    /// reading of them, and the prompt text.
    fn show(&self, handle: String) -> String;
    /// The human said yes to the request on screen. `bundle_id` must be the value shown.
    fn approve(&self, handle: String, bundle_id: String, password: String) -> String;
    /// Yes, with no secret: the account is unlocked for this request, or its device asks the
    /// person itself. `{ ok, handle, signed_count }`, or `{ ok, handle, state: "signing" }`.
    fn confirm(&self, handle: String, bundle_id: String) -> String;
    /// The human said no.
    fn reject(&self, handle: String) -> bool;
    /// What was signed without being shown, inside an unlock the person granted that way:
    /// `{ ok, signed: [{ handle, requester, account, ageMs }] }`.
    fn unattended(&self) -> String;
    /// Re-read the queue now, then answer as `status` does.
    fn refresh(&self) -> String;
    /// Pick the signer of a request whose account several hold: `{ ok }`.
    fn choose_signer(&self, handle: String, bundle_id: String, signer: String) -> String;

    // ── wallets: unlocked once per session, by the rule each has ─────────────────────
    /// The manager's wallets as the approver sees them: names, holders, ways in, passwords' names.
    fn wallets(&self) -> String;
    /// `{ seed, way, holder?, secret?, passwords? }`, the secrets from files (`@pin`); waits while
    /// the holder works and answers its last step: `{ ok, state: done|needs_password|failed, handle? }`.
    /// `needs_password`: call again with `{ handle, passwords }`.
    fn unlock_wallet(&self, params_json: String) -> String;
    fn unlock_progress(&self, handle: String) -> String;
    fn cancel_unlock(&self, handle: String) -> bool;
    /// `{ seeds? }`; every wallet for `{}`.
    fn lock_wallets(&self, params_json: String) -> String;
    /// A wallet's ways in: `{ seed, ways: [[factor]], holder?, secret?, passwords? }`.
    fn set_rule(&self, params_json: String) -> String;
    /// `{ seed, newIndex?, holder?, secret?, passwords? }`.
    fn change_keys(&self, params_json: String) -> String;
    /// `{ seed, name?, privateName? }`.
    fn set_names(&self, params_json: String) -> String;
    /// `{ name, password }` → `{ ok, id }`.
    fn create_password(&self, params_json: String) -> String;
    /// `{ id, name }`.
    fn rename_password(&self, params_json: String) -> String;
    /// `{ id, old, new }`.
    fn change_password(&self, params_json: String) -> String;
    /// `{ id }`.
    fn remove_password(&self, params_json: String) -> String;

    // ── opens: an app asks to open a wallet, the approver consents ───────────────────
    /// Opens waiting: `{ ok, requests: [{ handle, requester, kind, state, ageMs, seed }] }`.
    fn opens(&self) -> String;
    /// Claim one for display: `{ ok, handle, requester, bundle_id, lines, asked, seed }`.
    fn show_open(&self, handle: String) -> String;
    /// Consent to the open on screen; its wallet must be unlocked (`code: locked` until then).
    /// `group` names the wallet for an open that let the person pick, else empty.
    fn approve_open(&self, handle: String, bundle_id: String, group: String) -> String;
    fn reject_open(&self, handle: String) -> bool;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

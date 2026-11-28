// Extracted by logos-module-atlas from logos-co/logos-keycard-shell-module@a6db30ea9075:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-keycard-shell-module/blob/a6db30ea90751a8df0201274459d82112890ade9/rust-lib/src/glue.rs

pub trait KeycardShellModule: Send + Sync + 'static {
    // ── logos.signer/1 ──────────────────────────────────────────────────
    fn signer_info(&self) -> String;
    fn signer_accounts(&self) -> String;
    fn sign(&self, request_json: String) -> String;
    fn sign_status(&self, job: String) -> String;
    fn sign_result(&self, job: String) -> String;
    fn cancel_sign(&self, job: String) -> String;
    /// A seed's unlock key, for the signer manager alone: `{ seed, index }` → `{ ok, job }`; the
    /// job waits in `confirm_on_device` until the person confirms on a Shell holding the seed.
    fn unlock_key(&self, request_json: String) -> String;
    fn unlock_key_status(&self, job: String) -> String;
    /// `{ ok, job, key }`, once: the job forgets it.
    fn unlock_key_result(&self, job: String) -> String;
    fn cancel_unlock_key(&self, job: String) -> String;

    // ── the Shell's app ─────────────────────────────────────────────────
    /// The Shells connected now: `{ ok, devices: [{ serial, firmware?, database?, busy }] }`.
    fn devices(&self) -> String;
    fn wallet_groups(&self) -> String;
    fn rename_wallet(&self, id: String, name: String) -> String;
    fn forget_wallet(&self, id: String) -> String;
    /// Export accounts from a connected Shell, each confirmed on it:
    /// `{ families | entries, chain?, account?, label?, serial?, preview?, fromPreview? }` → `{ ok, job }`.
    fn add_accounts(&self, params_json: String) -> String;
    /// An export's progress: `{ ok, job, state, accounts?, error? }`.
    fn add_status(&self, job: String) -> String;
    /// Stop offering an account: `{ ok, removed }`. Nothing on the Shell changes.
    fn remove_account(&self, id: String) -> String;
    /// Rename a locally offered account; an empty name restores the default.
    fn rename_account(&self, id: String, name: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

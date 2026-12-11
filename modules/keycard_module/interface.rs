// Extracted by logos-module-atlas from logos-co/logos-keycard-module@b810e623bc93:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-keycard-module/blob/b810e623bc93045a1eb3379a94c807a304a70a37/rust-lib/src/glue.rs

pub trait KeycardModule: Send + Sync + 'static {
    // ── logos.signer/1 ──────────────────────────────────────────────────
    fn signer_info(&self) -> String;
    fn signer_accounts(&self) -> String;
    fn sign(&self, request_json: String) -> String;
    fn sign_status(&self, job: String) -> String;
    fn sign_result(&self, job: String) -> String;
    fn cancel_sign(&self, job: String) -> String;
    /// A seed's unlock key, for the signer manager alone: `{ seed, index, secret }`, the secret
    /// being the card's PIN → `{ ok, job }`, once the PIN is checked.
    fn unlock_key(&self, request_json: String) -> String;
    fn unlock_key_status(&self, job: String) -> String;
    /// `{ ok, job, key }`, once: the job forgets it.
    fn unlock_key_result(&self, job: String) -> String;
    fn cancel_unlock_key(&self, job: String) -> String;

    // ── the Keycard's app ────────────────────────────────────────────────
    /// The readers holding a card, and what each card tells before its PIN:
    /// `{ ok, cards: [{ reader, version?, initialized?, keyUid?, secureChannel?, pinRetries?, taproot?, identity?, trustedByPerson?, paired, error?, untrusted? }] }`.
    fn cards(&self) -> String;
    /// Every connected reader, empty or not, and why there may be none:
    /// `{ ok, readers: [{ reader, card }], service, os: { platform, id, idLike, ostree } }`. `service` is
    /// `ok`, `not_installed` (Linux: no pcsc-lite on the host), `not_loadable` (Linux: its library doesn't
    /// load), `not_running` (no pcscd answers) or
    /// `not_allowed` (pcscd refuses this process: not started from the active desktop session).
    fn readers(&self) -> String;
    /// Physical card administration; see README for the strict action schema. Secrets are transient.
    fn administer(&self, params_json: String) -> String;
    /// Remembered cards with local names and their offered accounts: `{ ok, groups: [...] }`.
    fn card_groups(&self) -> String;
    /// Public account address previews, in input order; no card access or stored changes.
    fn account_previews(&self, accounts_json: String) -> String;
    /// Set a local card name (empty restores the default): `{ ok }`.
    fn rename_card(&self, id: String, name: String) -> String;
    /// Forget a seed wallet (`seed:<keyUid>`, its cards may stay inserted), or an absent card: its
    /// local name, exclusive offers, pairing and trust.
    fn forget_saved_card(&self, id: String) -> String;
    /// Export accounts once the card's PIN opens it:
    /// `{ families | entries, chain?, account?, label?, reader?, pin, preview?, fromPreview? }` → `{ ok, job }`.
    fn add_accounts(&self, params_json: String) -> String;
    /// An export's progress: `{ ok, job, state, accounts?, error? }`.
    fn add_status(&self, job: String) -> String;
    /// Stop offering an account: `{ ok, removed }`. Nothing on the card changes.
    fn remove_account(&self, id: String) -> String;
    /// Rename a locally offered account; an empty name restores the default.
    fn rename_account(&self, id: String, name: String) -> String;
    /// Pair a 3.x card for its secure channel: `{ reader?, pairingPassword }` → `{ ok }`.
    fn pair(&self, params_json: String) -> String;
    /// Change the PIN: `{ reader?, pin, newPin }` → `{ ok }`.
    fn change_pin(&self, params_json: String) -> String;
    /// Set a new PIN with the PUK: `{ reader?, puk, newPin }` → `{ ok }`.
    fn unblock_pin(&self, params_json: String) -> String;
    /// Trust a 4.0 card Keycard didn't sign, by the identity `cards` shows as `untrusted`:
    /// `{ reader?, identity }` → `{ ok }`.
    fn trust_card(&self, params_json: String) -> String;
    /// Stop trusting such a card: `{ ok, removed }`.
    fn forget_card(&self, identity: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

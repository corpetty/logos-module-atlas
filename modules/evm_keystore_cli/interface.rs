// Extracted by logos-module-atlas from logos-co/logos-evm-keystore-cli@c6db2ad320f6:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-evm-keystore-cli/blob/c6db2ad320f6e14d938d63d5d3fe4977ec909ca5/rust-lib/src/glue.rs

pub trait EvmKeystoreCliModule: Send + Sync + 'static {
    /// `{ ok, held, identity, approvers, custodians, hint, manager_held, manager_hint }`.
    fn status(&self) -> String;

    // Tier D — admitted only once `configure` names evm_keystore_cli a custodian.
    fn create_mnemonic(&self, words: i64) -> String;
    fn import_mnemonic(&self, params_json: String) -> String;
    /// A wallet from a phrase only if it is `sourceGroup`'s, checked before anything is written.
    fn import_seed_wallet(&self, params_json: String) -> String;
    fn derive_next_account(&self, params_json: String) -> String;
    fn derive_account_at(&self, params_json: String) -> String;
    fn preview_addresses(&self, params_json: String) -> String;
    /// What a phrase, or a kept one with its password, would derive, written nowhere.
    fn preview_mnemonic(&self, params_json: String) -> String;
    fn create_unrelated_account(&self, params_json: String) -> String;
    fn forget_derivation(&self, params_json: String) -> String;
    fn remove_group(&self, params_json: String) -> String;
    fn settle(&self) -> String;
    fn remove_unexplained(&self, params_json: String) -> String;
    fn set_group_label(&self, params_json: String) -> String;
    /// `{ group, label, address?, password? }`: name the wallet, every account file of its seed.
    fn set_wallet_name(&self, params_json: String) -> String;
    fn import_private_key(&self, priv_hex: String, password: String) -> String;
    fn import_keystore_json(&self, key_json: String, password: String, new_password: String) -> String;
    fn export_keystore_json(&self, address: String, password: String) -> String;
    /// `{ ok }` rather than the keystore's bare bool, so a refusal can say why.
    fn delete_account(&self, address: String, password: String) -> String;
    fn change_password(&self, address: String, old_password: String, new_password: String) -> String;
    /// `{ seed, passwords, newPassword }`: every file of a wallet under one password. `left` names
    /// the files none of `passwords` opened, so the next call adds theirs.
    fn change_wallet_password(&self, params_json: String) -> String;
    /// `{ seed, password }`: whether the password opens the wallet, which adding to it takes.
    fn opens_wallet(&self, params_json: String) -> String;
    /// `{ group, password }`: remove a Bitcoin account, whose wallet file holds its only key here.
    fn delete_bitcoin_account(&self, params_json: String) -> String;
    fn set_label(&self, address: String, label: String, password: String) -> String;
    /// A Bitcoin wallet from a phrase, or from a kept one; keeps the phrase when asked.
    fn import_bitcoin(&self, params_json: String) -> String;
    /// A kept phrase's words: `{ phrase, password }`.
    fn show_phrase(&self, params_json: String) -> String;
    /// `{ phrase }`: remove a kept phrase.
    fn forget_phrase(&self, params_json: String) -> String;
    /// The device accounts whose wallet has a database key in the keystore.
    fn device_wallets(&self) -> String;
    /// `{ signer, account }`: forget a device wallet's database key, the way out of a forgotten password.
    fn forget_device_wallet(&self, params_json: String) -> String;
    /// Move in what an older build left in `keystore/`: `{ ok, accounts, keys, phrases, devices,
    /// documents, left }` of what moved, `left` being what stays.
    fn move_older_keystore(&self) -> String;
    /// Add again a wallet made before wallets kept an unlock root, so the manager can unlock it:
    /// `{ ok, seed }`.
    fn restore_unlock_root(&self, params_json: String) -> String;

    // The signer manager's custodian: apps' open and unlock requests, and the person's own unlocks.
    /// The requests waiting: `{ ok, requests: [{ handle, requester, kind, state, ageMs }] }`.
    fn access_requests(&self) -> String;
    /// Claim one for display: its lines, the commitment to echo, and what was asked.
    fn show_access(&self, handle: String) -> String;
    /// Decide it: `{ handle, bundle_id, group?, password, unlock? }`, as a file; a device wallet's
    /// first open sets its data password.
    fn approve_access(&self, params_json: String) -> String;
    fn reject_access(&self, handle: String) -> String;
    /// The person's own unlock: `{ account, password, ttlMs?, count?, apps, confirm? }`, as a file.
    fn unlock(&self, params_json: String) -> String;
    /// `{ account? }`, everything for `{}`.
    fn lock(&self, params_json: String) -> String;
    fn unlocked(&self) -> String;
    fn open_accounts(&self) -> String;
    /// `{ group, module }`: close a wallet opened for an app.
    fn close_account(&self, params_json: String) -> String;

    // Ungated reads, relayed so one module covers the whole headless session.
    fn list_phrases(&self) -> String;
    fn list_accounts(&self) -> String;
    fn get_labels(&self) -> String;
    fn get_group_labels(&self) -> String;
    fn list_groups(&self) -> String;
    fn list_derivation_keys(&self) -> String;
    fn get_provenance(&self) -> String;
    /// What `move_older_keystore` would move, in the same shape.
    fn older_keystore(&self) -> String;
    fn caller_identity(&self) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

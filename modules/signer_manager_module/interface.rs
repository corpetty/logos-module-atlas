// Extracted by logos-module-atlas from logos-co/logos-signer-manager-module@152c96d185f4:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/glue.rs

/// The signer manager's IPC contract.
pub trait SignerManagerModule: Send + Sync + 'static {
    /// Name the roles and the signer modules consulted: `{ approvers?, custodians?, signers? }` →
    /// `{ ok, approvers, custodians, signers }`. TOTAL — what the document doesn't name is held by
    /// nobody — and effective at once. UNGATED for now, as keystore_module's: see docs/specs.md.
    fn configure(&self, config_json: String) -> String;

    // ── Tier B: any NAMED module may ask ────────────────────────────────
    /// Ask a person to approve signing; returns at once with `{ ok, handle, receipt, state }`.
    /// The handle is announced on the event plane; the receipt, returned once, authorises collecting.
    fn request_approval(&self, intent_json: String) -> String;
    /// `{ ok, state, reason? }`: offered, rendered, signing or settled. Never the intent or results.
    fn approval_status(&self, handle: String, receipt: String) -> String;
    /// `{ ok, signed: [...] }`, idempotent until `ack_result`.
    fn fetch_result(&self, handle: String, receipt: String) -> String;
    /// The requester has the results; erase them.
    fn ack_result(&self, handle: String, receipt: String) -> bool;
    /// The requester gave up; a signer still working is told to stop.
    fn cancel_approval(&self, handle: String, receipt: String) -> bool;
    /// Every account once, with every signer that holds it, ranked: `{ ok, accounts: [{ key,
    /// family, chain?, address?, path?, label?, labels?, wallet?: { fingerprint?, name? }, holders:
    /// [{ signer, accountId, kind, model, transport, presence, available, collects, showsRequest,
    /// requestKinds }], firstAddress? }] }`. No xpub; `firstAddress` (a Bitcoin account's 0/0, while
    /// unlocked) to approvers only.
    fn roster(&self) -> String;

    // ── Tier A: the configured approver only ────────────────────────────
    /// Queue summaries, never leg detail: `{ ok, pending: [{ handle, requester, state, purpose,
    /// legs, ageMs, error? }] }`.
    fn pending(&self) -> String;
    /// Claim a request for display: `{ ok, handle, bundle_id, requester, claim_lines,
    /// render_lines, signer, collects, account, unlocked, signers, explicit }`. `collects` says what
    /// `approve` must carry, unless `unlocked`, when an unlock covers the request and no password is
    /// needed. `signers` are every holder of the account, ranked, as `{ signer, accountId, kind,
    /// model, transport, presence, available, collects, showsRequest, canTake, why? }`; `signer` is
    /// the one it goes to, chosen by the person when `explicit`.
    fn acknowledge(&self, handle: String) -> String;
    /// The person chose which holder signs the request on screen: the `acknowledge` reply for it.
    /// The request and its commitment don't change.
    fn choose_signer(&self, handle: String, bundle_id: String, signer: String) -> String;
    /// The `acknowledge` reply again, as the holders stand now: after a signer's accounts change.
    fn approval_signers(&self, handle: String) -> String;
    /// The person said yes: `{ ok, signed_count }` once signed, or `{ ok, state: "signing" }` while a
    /// device works. A wrong password answers `{ ok: false, code: "wrong_secret" }` and the request
    /// stays on screen. `password` is the vault password or a card's PIN, or empty.
    fn approve(&self, handle: String, bundle_id: String, password: String) -> String;
    /// The person said no.
    fn reject(&self, handle: String) -> bool;

    // ── Opening and unlocking: asked by any named module, decided by the custodian ──
    /// Ask a person to open a Bitcoin wallet for the caller: `{ group, network?, seed? }` to reopen
    /// one (`seed` names it while its seed is locked), or `{ family, network }` to let the person
    /// pick, create or restore one, with optional `unlock` terms and a `reason` → `{ ok, handle,
    /// receipt, state }`. Given in the Signer app, `fetch_result` returns `{ ok, result: { group,
    /// family, chain, network, external, internal, fingerprint, seed } }`, and the caller takes its
    /// database key from `data_key`. The keys app's older path returns a `databaseKey` and
    /// `unlocked` instead of `seed`. Tier B.
    fn request_open(&self, params_json: String) -> String;
    /// Ask for an account to stay unlocked: `{ account, ttlMs?, count?, apps?, confirm?, reason? }`
    /// → `{ ok, handle, receipt, state }`. The person decides the terms. Tier B.
    fn request_unlock(&self, params_json: String) -> String;
    /// The queue: `{ ok, requests: [{ handle, requester, kind, state, ageMs, seed }] }`, `seed` the
    /// wallet an open names when known; an approver sees opens only. Approvers and the custodian.
    fn access_requests(&self) -> String;
    /// Claim one for display: `{ ok, handle, requester, kind, bundle_id, lines, asked, seed }`.
    /// `asked` is `{ group, family, network, unlock, seed }` for an open and `{ account, terms }` for
    /// an unlock; `seed` is the named wallet's. The first app to claim it keeps it.
    fn acknowledge_access(&self, handle: String) -> String;
    /// The person decided: an approver's consent `{ handle, bundle_id, group? }`, once the wallet is
    /// unlocked (`code: locked` until then), or the custodian's `{ handle, bundle_id, group?,
    /// password, unlock? }` → `{ ok }`, or `{ ok: false, code }` with the request left on screen.
    fn approve_access(&self, params_json: String) -> String;
    /// The person said no: the app that claimed it.
    fn reject_access(&self, handle: String) -> bool;
    /// An open wallet's descriptors again: `{ ok, group, external, internal }`, only for a module
    /// the wallet is open for.
    fn account_descriptors(&self, group: String) -> String;
    /// Close a wallet: `{ group }` for the caller's own, or as the custodian `{ group, module }` →
    /// `{ ok, closed }`. An unlock scoped to that module alone ends with it.
    fn close_account(&self, params_json: String) -> String;
    /// Every open wallet and its module: `{ ok, open: [{ module, group }] }`. Tier D.
    fn open_accounts(&self) -> String;
    /// The person's own unlock, from the keys app: `{ account, password, ttlMs?, count?, apps,
    /// confirm? }` → `{ ok, account, expiresInMs, countLeft }`. Tier D.
    fn unlock(&self, params_json: String) -> String;
    /// `{ account? }`, every account for `{}` → `{ ok, locked }`. Tier D.
    fn lock(&self, params_json: String) -> String;
    /// `{ ok, unlocked: [{ account, expiresInMs, countLeft, apps, confirm }] }`. Approver and custodian.
    fn unlocked(&self) -> String;
    /// Requests signed without being shown: `{ ok, signed: [{ handle, requester, account, ageMs }] }`.
    /// Approver and custodian.
    fn unattended_signatures(&self) -> String;

    // ── Wallets: each seed unlocked once per session, in the Signer app ─────
    /// Every wallet: `{ ok, wallets: [{ seed, name, named, locked, kinds, privateName?, holderSeed?,
    /// device?, wayIn? }] }`, the last three to its holders only. `named`: the person gave `name`,
    /// so holders take it. Tier B.
    fn wallets(&self) -> String;
    /// The caller's own key for a wallet's data: `{ seed, scope, generation? }`, `seed` a wallet's
    /// or `"profile"` → `{ ok, key, generation }`, or `code: locked`. Tier B: a module gets only
    /// keys of its own.
    fn data_key(&self, params_json: String) -> String;
    /// A signer registers the seed it just added, with the holder's unlock key at index 0 when it
    /// gives one: `{ seed, kind, unlockKey?, name }` → `{ ok, seed, new, unlocked, device, wayIn }`,
    /// or `code: invalid` with `wallet` when the key is another wallet's. `seed` in is the signer's
    /// own name for it. The configured signers only.
    fn enroll_seed(&self, params_json: String) -> String;
    /// A holder's app renamed a wallet: `{ seed, name }`, `seed` the signer's own name for it →
    /// `{ ok, seed, name }`. The one name every app shows; holders take it on `wallets_changed`.
    /// The configured signers holding that seed only.
    fn name_seed(&self, params_json: String) -> String;
    /// A holder removed a wallet in its own app: `{ seed }`, the signer's own name for it →
    /// `{ ok, seed, removed }`. The wallet goes with its last holder. The configured signers
    /// holding that seed only.
    fn forget_seed(&self, params_json: String) -> String;
    /// The Signer app's view: `{ ok, wallets: [{ seed, name, privateName?, locked, holders, device,
    /// index, generation, ways: [{ id, factors: [{ kind, id?, name? }] }], alwaysUnlocked }],
    /// passwords: [{ id, name, wallets }] }`. `device`: its holders give an unlock key, so a way
    /// may take the device. Approvers.
    fn wallet_settings(&self) -> String;
    /// Unlock a wallet by one of its ways in: `{ seed, way, holder?, secret?, passwords? }`, or `{
    /// handle, passwords }` to type a password again → `{ ok, state: "done" }`, or `{ ok, state:
    /// "device", handle }` while the holder works. `passwords` maps a password's id to it. Approvers.
    fn unlock_wallet(&self, params_json: String) -> String;
    /// How a device step stands: `{ ok, state, seed, step?, code?, error? }`, `state` one of
    /// `device`, `needs_password`, `done`, `failed`. Approvers.
    fn unlock_progress(&self, handle: String) -> String;
    /// Stop a device step: the holder stops asking. Approvers.
    fn cancel_unlock(&self, handle: String) -> bool;
    /// `{ seeds? }`, every wallet for `{}` → `{ ok, locked }`. Approvers.
    fn lock_wallets(&self, params_json: String) -> String;
    /// A wallet's ways in: `{ seed, ways: [[factor]], holder?, secret?, passwords? }`, each factor
    /// `device` or `password:<id>` → as `unlock_wallet`; `[[]]` alone leaves it always unlocked.
    /// Approvers.
    fn set_rule(&self, params_json: String) -> String;
    /// New keys for a wallet: `{ seed, newIndex?, holder?, secret?, passwords? }`; `newIndex: true`
    /// moves to the next unlock key → as `unlock_wallet`. Approvers.
    fn change_keys(&self, params_json: String) -> String;
    /// `{ seed, name?, privateName? }` → `{ ok }`; an empty `privateName` clears it. Approvers.
    fn set_names(&self, params_json: String) -> String;
    /// `{ name, password }` → `{ ok, id }`. Approvers.
    fn create_password(&self, params_json: String) -> String;
    /// `{ id, name }` → `{ ok }`. Approvers.
    fn rename_password(&self, params_json: String) -> String;
    /// `{ id, old, new }` → `{ ok }`. Approvers.
    fn change_password(&self, params_json: String) -> String;
    /// `{ id }` → `{ ok }`, refused while a wallet's rule takes it. Approvers.
    fn remove_password(&self, params_json: String) -> String;

    // ── Tier C: ungated reads ───────────────────────────────────────────
    /// Every signer's accounts, each under the first signer that offers it: `{ ok, accounts: [{
    /// id, key, family, chain?, address?, label?, signer, available }] }`. No xpub: it would show a
    /// Bitcoin wallet's whole history to anyone who asked. `key` is the account's `roster` key.
    fn accounts(&self) -> String;
    /// The signer modules consulted, with what each says it is: `{ ok, signers: [{ name, info? }] }`.
    fn signers(&self) -> String;
    /// What this module sees as its caller, with the roles and signers in force:
    /// `{ ok, kind, identity, approvers, custodians, signers }`.
    fn caller_identity(&self) -> String;
    /// Framework hook — defaulted, so not part of the IPC contract.
    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

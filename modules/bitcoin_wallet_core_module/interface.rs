// Extracted by logos-module-atlas from logos-co/logos-bitcoin-wallet-core-module@e80fa5e2b29a:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/src/glue.rs

pub trait BitcoinWalletCoreModule: Send + Sync + 'static {
    /// `{ ok, version, crates }`.
    fn version(&self) -> String;
    /// `{ ok, jobId, receipt }` for open_wallet, close_wallet, build_send, bump_fee, rebroadcast, and
    /// for the backend sign_and_broadcast, cancel_send, abandon_send, set_birthday and set_gap_limit
    /// (README, Job kinds). open_wallet's params and result carry `gapLimit`, 20 to 1000.
    fn start_job(&self, kind: String, params: String) -> String;
    /// `{ ok, jobId, kind, state: queued|running|done|failed|cancelled, error }`.
    fn job_status(&self, job_id: String, receipt: String) -> String;
    /// `{ ok, result }` once done.
    fn job_result(&self, job_id: String, receipt: String) -> String;
    fn ack_job(&self, job_id: String, receipt: String) -> bool;
    fn cancel_job(&self, job_id: String, receipt: String) -> bool;
    /// `{ ok, state, network, group, family, authority: { kind, height, tipAgeSecs, peers, asked, headers,
    /// catchingUp }, synced, busy, needsBirthday, gapLimit, openHandle?, approvalHandle?, ... }`; `asked` is
    /// false until the open's first round of asking the chain's sources ends or a server's first headers
    /// are taken; `headers` is `{ have, target }` while the chain's headers come in (`target` null for
    /// Kyoto), else null; `catchingUp` is true while the open's first catch-up runs: the chain not yet at
    /// its sources' best, and a new height within the last 10 minutes. Never waits on the wallet.
    fn status(&self) -> String;
    /// `{ ok, confirmed, waiting, pending, sent, immature, tooSmall: { count, sat }, beyondGap: { count,
    /// sat, confirmedSat } }`, satoshis as decimal strings; empty strings while busy, never zero.
    fn balance(&self) -> String;
    /// `{ ok, address, index, fresh, unused, gapLimit }`: a fresh receive address, or with `fresh`
    /// false the first unused one, when `unused` addresses already stand unused and reach `gapLimit`.
    fn next_address(&self) -> String;
    /// `{ ok, address, index }`: the first unused receive address, revealed only when none is.
    fn current_address(&self) -> String;
    /// `{ ok, addresses: [{ index, address, used, receivedSat, label }] }`, the revealed receive addresses;
    /// `receivedSat` is all its outputs ever paid, unconfirmed included, `label` "" for none. Backend only.
    fn addresses(&self) -> String;
    /// `{ ok, index, label }`: labels a revealed receive address, at most 64 characters, trimmed; ""
    /// removes it. Kept in the wallet's encrypted database. Backend only.
    fn set_address_label(&self, index: i64, label: String) -> String;
    /// `{ ok, utxos: [...] }`, outputs confirmed on the authority's chain.
    fn utxos(&self) -> String;
    /// `{ ok, rows: [{ txid, intent: send|self|combine|fee_bump|receive, amountSat, feeSat,
    /// counterparties, height, confirmations, time, state, reportedBy, beyondGap }] }`, newest first.
    fn history(&self, page: i64) -> String;
    /// `{ ok, fast, normal, slow, minimum, sources, estimated, basis }` in sat/vB, once every level
    /// has an estimate; until then `{ ok: false, error: "no fee estimate yet" }`. `basis` is
    /// `mempool` when the sources read the levels off their mempools, `floor` for signet's relay floor
    /// where nothing estimates, else `estimate`.
    fn fee_rates(&self) -> String;
    /// An address or BIP21 URI on a network: `{ ok, valid, address, type, dustSat, amountSat? }`; `dustSat`
    /// is the least it can receive, below which build_send fails with code `dust`.
    fn address_valid(&self, text: String, network: String) -> String;
    /// `{ ok, proxy, chainBy, local, kyoto, sources: [{ id, roles, state, suspect, lastSync, error, ... }] }`.
    fn sources_status(&self) -> String;
    /// `{ ok, servers: [{ source, url, operator, role, since, last }] }`.
    fn exposure(&self) -> String;
    /// The wallet's public descriptors, as the keystore gave them. Backend only.
    fn descriptors(&self) -> String;
    /// A send's preview with its state and `approvalHandle`.
    fn preview(&self, preview_id: String) -> String;
    /// `{ ok, wallets: [{ group, family, network, createdAt }] }`.
    fn list_wallets(&self, network: String) -> String;
    /// Clears a source the core marked suspect. Backend only.
    fn clear_suspect(&self, source: String) -> String;
    /// Reads `route_table` again. Backend only.
    fn reload_routes(&self) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

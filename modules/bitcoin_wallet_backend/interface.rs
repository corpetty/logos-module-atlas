// Extracted by logos-module-atlas from logos-co/logos-bitcoin-wallet-backend@207aca3dcf4d:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-bitcoin-wallet-backend/blob/207aca3dcf4d51ddbbde990a3efb928cee517b23/rust-lib/src/glue.rs

pub trait BitcoinWalletBackendModule: Send + Sync + 'static {
    /// CUSTODIAN. Replaces the custodian set, `{ custodians }`: total (`{}` is nobody), unknown
    /// keys refused, saved to roles.json. `{ ok, custodians }`.
    fn configure(&self, roles_json: String) -> String;
    /// `{ ok, kind, identity, custodians, rolesFile }`: who this call came from, who holds the
    /// role, and the file a headless operator writes to enrol a module.
    fn caller_identity(&self) -> String;

    /// `{ ok, networks, active, pending }`; `pending` is a switch waiting for a close to settle.
    fn list_networks(&self) -> String;
    /// CUSTODIAN. While a close settles the switch is queued: `{ ok, active, pending }`, and opens are
    /// refused with code busy until it applies. Refusals carry `code`: busy, wallet_open, send_open.
    fn set_active_network(&self, network: String) -> String;
    /// `{ ok, active, wallets: [{ group, seed, family, network, label, birthday, gapLimit, firstOpened, lastOpened }],
    /// locked }`: wallets opened before whose seed is unlocked, newest first; `locked` is the core's count of the
    /// active network's seeds it can't list, 0 when it can't be asked. No secrets.
    fn list_wallets(&self) -> String;
    /// CUSTODIAN. `{ network?, group?, family?, birthday?, label?, gapLimit? }` on the active network; gapLimit
    /// 20 to 1000, else the core's 20 or the wallet's stored one. `{ ok, jobId }`; wallet_status carries
    /// `openHandle` while the person decides in the keys app.
    fn open_wallet(&self, params_json: String) -> String;
    /// CUSTODIAN. Withdraws open sends first; refused while one is going out. `{ ok, jobId }`.
    fn close_wallet(&self) -> String;
    /// `{ ok, jobId, kind, state: queued|running|done|failed|cancelled, result?, error? }`.
    fn job_status(&self, job_id: String) -> String;
    /// CUSTODIAN. The open wallet's public descriptors, as a call result only, never an event.
    fn descriptors(&self) -> String;
    /// CUSTODIAN. `{ date: "YYYY-MM-DD" }` or `{ height }` for the open wallet; the core scans again from
    /// it. `{ ok, jobId }`; the job's result is `{ birthday: { height, source }, rescanFrom }`.
    fn set_birthday(&self, params_json: String) -> String;
    /// CUSTODIAN. `{ gapLimit }`, 20 to 1000, for the open wallet; a raise scans again from the birthday.
    /// `{ ok, jobId }`; the job's result is `{ gapLimit, rescanFrom }`. Refusal codes: invalid, busy, no_wallet.
    fn set_gap_limit(&self, params_json: String) -> String;

    /// The core's status, `seed`, `gapLimit`, `authority.asked` and `authority.headers` (`{ have, target }`
    /// while the chain's headers come in, else null) included, plus `syncPercent` (none during that download),
    /// `activeNetwork`, `label` and `openSend`.
    fn wallet_status(&self) -> String;
    /// `{ ok, busy, confirmed, waiting, pending, sent, immature, tooSmall, beyondGap: { count, sat, confirmedSat } }`
    /// in satoshis, each with a `…Btc` twin. beyondGap is coins past the gap limit, confirmedSat its confirmed
    /// part: outside confirmed, waiting, pending and sent, still spendable. Empty while busy, never zero.
    fn balances(&self) -> String;
    /// The core's history page, newest first; rows gain `amountBtc` and `feeBtc`, and keep `beyondGap` (false
    /// unless the wallet's part is only through addresses past the gap limit).
    fn history(&self, page: i64) -> String;
    /// `{ ok, address, index, fresh, unused, gapLimit }`: a fresh receive address, or with `fresh` false the
    /// first unused one, when `unused` unused addresses already reach the gap limit.
    fn receive_address(&self) -> String;
    /// `{ ok, address, index }`: the first unused receive address, revealed only when none is.
    fn current_address(&self) -> String;
    /// CUSTODIAN. The open wallet's revealed receive addresses, by index: `{ ok, addresses: [{ index, address,
    /// used, receivedSat, receivedBtc, label }], unused, gapLimit }`; `unused` counts the rows not used, as
    /// receive_address does; change addresses are never listed. `{ ok, busy }` while the core is busy.
    fn receive_addresses(&self) -> String;
    /// CUSTODIAN. `{ index, label }` for a revealed receive address: at most 64 characters, trimmed, "" removes
    /// it; the core keeps it in the wallet's encrypted database. `{ ok, index, label }`.
    fn set_address_label(&self, params_json: String) -> String;
    /// `{ ok, fast, normal, slow, minimum, sources, estimated, basis }` in sat/vB, or `{ ok: false, error }`
    /// until every level has an estimate. On signet, where nothing estimates, `basis: floor`.
    fn fee_rates(&self) -> String;
    /// An address or BIP21 URI on the wallet's network: `{ ok, valid, address, type, dustSat, amountSat?, reason? }`;
    /// `dustSat` is the least it can receive, below which a send fails with errorCode `dust`.
    fn address_valid(&self, text: String) -> String;
    /// Satoshis, a decimal string, as BTC: `{ ok, sat, btc }`.
    fn format_btc(&self, sat: String) -> String;
    /// BTC as satoshis, exactly; more than 8 decimals is refused. `{ ok, btc, sat }`.
    fn parse_btc(&self, btc: String) -> String;

    /// The node module's sources for the wallet's network, with `torUse` and `torUseChosen`.
    fn sources(&self) -> String;
    /// The node module's source health (with `tor`, the built-in Tor's state while it is the
    /// proxy and Tor is used, and `torUse`, `torUseChosen`), plus `wallet`, the open wallet's own
    /// view of them, and on a network that lists the node in Logos (a source of kind "local"),
    /// `localNode`: the node module's `local_node` reply, `{ ok, network, enabled, available,
    /// status?, error? }`. `localNode` is in this call's reply only, not in the node module's
    /// `source_health_changed` events.
    fn source_health(&self) -> String;
    /// `{ network?, source }`: the node module probes that source now, or every enabled server for "",
    /// within 15 s; a TLS server's row carries `certificate`.
    fn probe(&self, params_json: String) -> String;
    /// The servers that have seen the open wallet's addresses, and since when.
    fn exposure(&self) -> String;
    /// CUSTODIAN. Replaces the network's sources, a JSON array. Refused while a wallet is open.
    fn set_sources(&self, list_json: String) -> String;
    /// CUSTODIAN. `{ use?, history?, tor? }` for one source. Refused while a wallet is open.
    fn set_source(&self, source_id: String, changes_json: String) -> String;
    /// CUSTODIAN. The Tor proxy for every source: `tor` (the Tor that comes with Logos, the
    /// default) or socks5h://host:port. Refused while a wallet is open.
    fn set_proxy(&self, proxy: String) -> String;
    /// CUSTODIAN. What Tor carries on the active network: `all`, `identifying` or `none`; it sets
    /// that network's `torUseChosen`. `{ ok, network, torUse, torUseChosen }`. Refused while a
    /// wallet is open.
    fn set_tor_use(&self, mode: String) -> String;
    /// CUSTODIAN. With your own node, where the active network's payments go: `servers` (public
    /// Electrum servers over Tor) or `node`. `{ ok, network, localSends, localSendsChosen,
    /// localSendsRecommended, sendServers }`. Refused while a wallet is open.
    fn set_local_sends(&self, via: String) -> String;
    /// CUSTODIAN. Clears a suspect mark in the node module and, with a wallet open, in the core.
    fn clear_suspect(&self, source_id: String) -> String;
    /// CUSTODIAN. `{ network, peers: [host[:port]] }`, at most 64: Kyoto's own peers, which replace the
    /// curated list (`[]` restores it). Refused while a wallet is open. Answers as peer_list.
    fn set_own_peers(&self, params_json: String) -> String;
    /// CUSTODIAN. `{ network? }`: the node module's peer list, with `ownPeers` and `usable`.
    fn peer_list(&self, params_json: String) -> String;

    /// Any named module. `{ recipients: [{ address, amountSat | amountBtc }], feeRate? | target?,
    /// sendMax? }` → `{ ok, requestId }`. One open send per wallet.
    fn request_send(&self, request_json: String) -> String;
    /// Any named module. `{ txid, feeRate }` replaces an unconfirmed send with RBF, approved like
    /// any send. `{ ok, requestId }`.
    fn request_fee_bump(&self, request_json: String) -> String;
    /// `{ ok, requestId, kind, state, requester, summary, approvalHandle, txid, broadcast, via, error, errorCode,
    /// cancelling }`; states preparing, awaiting_approval, committing, sent, failed, cancelled, unknown.
    fn send_status(&self, request_id: String) -> String;
    /// `{ ok, sends: [{ requestId, kind, state, requester, approvalHandle, txid, errorCode, createdAt, updatedAt }] }`, newest first.
    fn list_sends(&self) -> String;
    /// The requester or a custodian. Withdraws the approval request and unlocks the inputs;
    /// refused once the transaction is going out. `{ ok, requestId, state, cancelling }`.
    fn cancel_send(&self, request_id: String) -> String;
    /// CUSTODIAN. Broadcasts a send's transaction again, named by request id or txid. `{ ok, jobId }`.
    fn rebroadcast(&self, request_or_txid: String) -> String;
    /// CUSTODIAN. `{ txid }` of a send in `unknown`: the core frees its coins. `{ ok, jobId, requestId,
    /// txid, note }`; if the original still confirms, a later send from them fails, or replaces it first.
    fn abandon_send(&self, params_json: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

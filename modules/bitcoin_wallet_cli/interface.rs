// Extracted by logos-module-atlas from logos-co/logos-bitcoin-wallet-cli@568d3a5d3f6e:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-bitcoin-wallet-cli/blob/568d3a5d3f6eaf5734a5f148b6fc5d85b8635484/rust-lib/src/glue.rs

pub trait BitcoinWalletCliModule: Send + Sync + 'static {
    /// `{ ok, enrolled, identity, custodians, rolesFile, awaiting, fix, beyondGap }`: whether the backend
    /// holds this module as a custodian, the sends awaiting approval, the exact fix when it doesn't, and
    /// the open wallet's coins past its gap limit, `{ count, sat, btc, note }` (null without one).
    fn status(&self) -> String;

    fn caller_identity(&self) -> String;
    fn list_networks(&self) -> String;
    fn list_wallets(&self) -> String;
    fn wallet_status(&self) -> String;
    fn balances(&self) -> String;
    fn history(&self, page: i64) -> String;
    fn receive_address(&self) -> String;
    fn fee_rates(&self) -> String;
    fn address_valid(&self, text: String) -> String;
    fn format_btc(&self, sat: String) -> String;
    fn parse_btc(&self, btc: String) -> String;
    fn sources(&self) -> String;
    fn source_health(&self) -> String;
    /// `{ network?, source }`: probes a source now ("" for every enabled server), with its certificate.
    fn probe(&self, params_json: String) -> String;
    fn exposure(&self) -> String;
    fn job_status(&self, job_id: String) -> String;
    fn send_status(&self, request_id: String) -> String;
    fn list_sends(&self) -> String;

    /// Needs the custodian role, as do the methods down to rebroadcast.
    fn set_active_network(&self, network: String) -> String;
    /// `{ network?, group?, family?, birthday?, label?, gapLimit? }`. The reply adds `openHandle` and `next`:
    /// how the person unlocks the wallet and allows the open with evm_signer_cli.
    fn open_wallet(&self, params_json: String) -> String;
    fn close_wallet(&self) -> String;
    fn descriptors(&self) -> String;
    /// `{ date: "YYYY-MM-DD" }` or `{ height }`: the open wallet scans again from there.
    fn set_birthday(&self, params_json: String) -> String;
    /// `{ gapLimit }`, 20 to 1000: the open wallet's gap limit; a raise scans again from the birthday.
    fn set_gap_limit(&self, params_json: String) -> String;
    fn set_sources(&self, list_json: String) -> String;
    fn set_source(&self, source_id: String, changes_json: String) -> String;
    fn set_proxy(&self, proxy: String) -> String;
    fn clear_suspect(&self, source_id: String) -> String;
    /// `{ network, peers: [host[:port]] }`, at most 64; `[]` goes back to the curated list.
    fn set_own_peers(&self, params_json: String) -> String;
    /// `{ network? }`: the peer list, with `ownPeers`.
    fn peer_list(&self, params_json: String) -> String;
    fn rebroadcast(&self, request_or_txid: String) -> String;
    /// `{ txid }` of a send in `unknown`: frees its coins; the reply's `note` says what that risks.
    fn abandon_send(&self, params_json: String) -> String;

    /// `{ recipients: [{ address, amountSat | amountBtc }], feeRate? | target?, sendMax? }`. A
    /// `prompt` event follows once the send awaits approval.
    fn request_send(&self, request_json: String) -> String;
    /// `send <address> str:<BTC>`: one recipient at the normal fee target.
    fn send(&self, address: String, amount_btc: String) -> String;
    /// `{ txid, feeRate }`: replace an unconfirmed send with a higher fee.
    fn request_fee_bump(&self, request_json: String) -> String;
    /// This module's own sends; a custodian's, any.
    fn cancel_send(&self, request_id: String) -> String;
    /// The backend's send_status plus `text`, the block a person reads.
    fn show(&self, request_id: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

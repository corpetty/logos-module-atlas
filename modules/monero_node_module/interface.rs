// Extracted by logos-module-atlas from logos-co/logos-monero-node-module@179c0a867b53:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-monero-node-module/blob/179c0a867b532841ce85c76861ba448b9b9eeb63/rust-lib/src/glue.rs

pub trait MoneroNodeModule: Send + Sync + 'static {
    /// Store one network's config from `{ url, onionUrl?, username?, password?, proxy?, timeoutSecs?, trusted?, mode?,
    /// own?, reachThroughTor?, source? }`. A full replace: `mode` is `remote` unless the config says `local`. `proxy` is
    /// which Tor: empty or `tor` for the built-in one, else `socks5h://host:port`. `own`: a node you run, routed by its
    /// address and `reachThroughTor`. `source: "default"`: the node this module picks. Refused while a wallet is open on it.
    fn set_node_config(&self, network: String, config_json: String) -> String;
    fn get_node_config(&self, network: String) -> String;
    /// What a wallet dials under "Use Tor for": `{ ok, result: { url, proxy, proxyRequired,
    /// trusted, torUse, route, torReady?, catchUp?: { url }, localSends?, send?: { url, proxy } } }`.
    /// proxy is `tor` while the built-in Tor cannot carry traffic yet. In local mode, monerod_module's
    /// loopback URL. `send`: with your own node, the public node payments go to over Tor.
    /// On a seeded mainnet record it first checks the node to be dialled, and may move it.
    fn effective_node(&self, network: String) -> String;
    /// `network`'s setting: `{ ok, network, torUse: "all"|"identifying"|"none", torUseChosen, existing,
    /// sends? }`. `sends`, with your own node: as `set_local_sends` answers.
    fn tor_use(&self, network: String) -> String;
    /// The wallet backend only: store the user's choice for `network`. `{ ok:false, error }`
    /// while a wallet is open.
    fn set_tor_use(&self, network: String, mode: String) -> String;
    /// The wallet backend only: with your own node, where `network`'s payments go: `servers` (a
    /// public node over Tor) or `node`. `{ ok, network, localSends, localSendsChosen,
    /// localSendsRecommended, sendNode? }`, or `{ ok:false, error }` while a wallet is open.
    fn set_local_sends(&self, network: String, via: String) -> String;
    /// The wallet core only: a wallet opened or closed on `network`, locking its settings.
    fn set_wallet_open(&self, network: String, open: bool) -> String;
    /// `{ ok, available, rpcUrl?, status?, error? }`: whether monerod_module can serve `network`.
    fn local_node(&self, network: String) -> String;
    fn remove_node_config(&self, network: String) -> bool;
    /// `{ ok, networks: [name, ...] }`.
    fn list_networks(&self) -> String;

    /// `{ ok, state: "unready"|"unconfigured"|"configured", source, networks }`.
    fn config_status(&self) -> String;
    /// Seed well-known defaults per-field-if-absent. `{ ok, applied: [...] }`.
    fn init_defaults(&self) -> String;

    /// `{ reachable, height, targetHeight, synced, restricted, rttMs, mode, torUse, torUseChosen,
    /// url?, catchUp?, tor?, local?, operator?, pick?, sends? }`. A Tor route is not dialled while Tor is
    /// not ready. `operator` and `pick` (this run's checks) are for a seeded mainnet record.
    fn node_health(&self, network: String) -> String;

    fn get_info(&self, network: String) -> String;
    fn get_fee_estimate(&self, network: String) -> String;
    fn get_version(&self, network: String) -> String;
    fn hard_fork_info(&self, network: String) -> String;
    /// Broadcast a signed tx blob via `/send_raw_transaction`.
    fn send_raw_transaction(&self, network: String, tx_as_hex: String) -> String;
    /// regtest only: mine `amount` blocks to `address`.
    fn generateblocks(&self, network: String, address: String, amount: i64) -> String;

    /// Escape hatch: an arbitrary `/json_rpc` method. `params_json` is a JSON value.
    fn raw_json_rpc(&self, network: String, method: String, params_json: String) -> String;
    /// Escape hatch: an arbitrary "other" endpoint (POST `<url>/<path>`).
    fn raw_endpoint(&self, network: String, path: String, body_json: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

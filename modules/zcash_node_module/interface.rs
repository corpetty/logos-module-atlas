// Extracted by logos-module-atlas from logos-co/logos-zcash-node-module@bff0c4b8377b:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/glue.rs

pub trait ZcashNodeModule: Send + Sync + 'static {
    /// `{ ok, network, preset, servers: [{ id, url, operator, label, enabled, classes, source,
    /// direct }], proxy, proxyRequired, localNode, chainSource, own, localSends,
    /// localSendsFor }`. localSendsFor: the sources localSends applies to; absent, `local` only.
    fn servers(&self, network: String) -> String;
    /// Replaces the list with a JSON array of servers (https only, unique ids, one
    /// enabled at least); the preset becomes `custom`. Regtest also takes
    /// `http://127.0.0.1:port`, and an empty list. Backend only.
    fn set_servers(&self, network: String, list_json: String) -> String;
    /// `two-operators`, `single` or `custom`; regtest has none. Backend only.
    fn apply_preset(&self, network: String, name: String) -> String;
    /// `{ proxy, proxyRequired }`; the proxy is `tor` (the built-in Tor, the default), the
    /// user's own as socks5h://host:port, or `direct` on regtest. Backend only.
    fn set_proxy(&self, network: String, config_json: String) -> String;
    /// `{ ok, network, proxy, proxyRequired, crossCheck, sync, details, taddr, broadcast,
    /// mempool, tip, direct, torUse, directFor }`, each class a list of `{ id, url, operator }`.
    /// `proxy` is what to dial through; `direct` the servers and `directFor` the classes that
    /// go without it. Backend and wallet core.
    fn route_table(&self, network: String) -> String;
    /// `{ ok, network, overall, pending, servers: [{ id, reachable, rttMs, chain, branchId,
    /// height, protocolVersion, lightwalletdVersion, vendor, suspect, lastError, checkedAt }],
    /// tor, torUse, torUseChosen, torUseMigrated }`; `tor` is the built-in Tor's `{ state,
    /// progress, detail }` when the network uses it, else null.
    fn server_health(&self, network: String) -> String;
    /// `{ ok, network, serverId, cleared }`. Backend only.
    fn clear_suspect(&self, network: String, server_id: String) -> String;
    /// `{ ok, enabled, available, status?, error? }`: whether reads go to the local node, and
    /// whether zebrad_module runs it for `network`; `status` is its status().
    fn local_node(&self, network: String) -> String;
    /// Reads from the local node over IPC, sends as set_local_sends says. `{ ok, network,
    /// localNode }`. Backend only.
    fn set_local_node(&self, network: String, enabled: bool) -> String;
    /// Selects which local-node module handles local reads (`zebrad_module`, `zakurad_module`,
    /// or empty string for auto). `{ ok, network, localNodeModule }`. Backend only.
    fn set_local_node_module(&self, network: String, module: String) -> String;
    /// Lets reads of history a pruned local node dropped go to the public servers (over Tor);
    /// off by default. `{ ok, network, prunedFallback }`. Backend only.
    fn set_pruned_fallback(&self, network: String, on: bool) -> String;
    /// `public`, `local` or `own`: the server list, the local node, or the user's own server.
    /// Only public servers follow Use Tor for. `{ ok, network, chainSource }`. Backend only.
    fn set_chain_source(&self, network: String, source: String) -> String;
    /// `{ url, tor, label? }`: the user's own lightwalletd, which then takes every read, and the
    /// sends as set_local_sends says; an empty url forgets it. `{ ok, network, own, chainSource }`. Backend only.
    fn set_own_server(&self, network: String, config_json: String) -> String;
    /// With the local node or the user's own server, `servers` (through them, always over Tor) or
    /// `node` (through the node or that server; no public server is contacted). `{ ok, network, localSends }`. Backend only.
    fn set_local_sends(&self, network: String, via: String) -> String;
    /// The network a wallet is open on, or "" for none: only its servers are checked, and only
    /// it keeps the built-in Tor asked. Until a backend calls this, every network is.
    /// `{ ok, watching }`. Backend only.
    fn watch(&self, network: String) -> String;
    /// `{ ok, network, torUse, torUseChosen, torUseMigrated }`: what goes through Tor on `network`.
    fn tor_use(&self, network: String) -> String;
    /// `all`, `identifying` or `none` for `network`; refused while a wallet is open. Backend only.
    fn set_tor_use(&self, network: String, mode: String) -> String;
    /// Whether a wallet is open on `network`, which locks torUse. Backend only.
    fn set_wallet_open(&self, network: String, open: bool) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

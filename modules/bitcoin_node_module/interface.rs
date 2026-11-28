// Extracted by logos-module-atlas from logos-co/logos-bitcoin-node-module@680bda0715d1:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0715d1da4377354e88aaee5933f292dc87/rust-lib/src/glue.rs

pub trait BitcoinNodeModule: Send + Sync + 'static {
    /// `{ ok, networks }`: mainnet, testnet4 and signet, and regtest when the instance directory
    /// holds regtest.json.
    fn list_networks(&self) -> String;
    /// `{ ok, state: unconfigured|unready|configured, configured, unconfigured, proxySet, walletOpen,
    /// torUse, torUseChosen }`, the last two by network name.
    fn config_status(&self) -> String;
    /// Fills what is absent: the Tor proxy, and each network's sources (Kyoto on, one Electrum
    /// server for fee rates but on signet, every other source off). `{ ok, applied }`. Backend only.
    fn init_defaults(&self) -> String;
    /// `{ ok, network, configured, walletOpen, proxy, torUse, torUseChosen, sources: [{ id, kind, url, operator, label, use,
/// history, tor, lan, hasCredentials, certSha256, route, suspect }], exposes, withoutTor }`; no credential.
    fn get_sources(&self, network: String) -> String;
    /// Replaces the list (a JSON array of sources); answers as get_sources. A source's
/// `certSha256` (TLS servers only) is kept when absent and cleared by null. Plain tcp:// or
/// http:// to a public host, and an `esplora` entry, are refused with `invalid parameters: …`.
/// At most one node (`local` or `rpc`) may be on. Backend only; refused while a wallet is open
/// on `network`.
    fn set_sources(&self, network: String, list_json: String) -> String;
    /// Changes one source: `{ use?, history?, tor?, certSha256? }`. tor: false is refused for an
    /// onion service. certSha256 pins the server's end-entity certificate (64 hex characters,
    /// colons allowed; ssl:// or https:// only); null or "" clears it. Answers as get_sources.
    /// Backend only; refused while a wallet is open.
    fn set_source(&self, network: String, source_id: String, changes_json: String) -> String;
    /// The Tor proxy for every source: `tor`, the Tor that comes with Logos (the default), or the
    /// user's own at socks5h://host:port; empty clears it, which leaves every source routed
    /// through Tor without a route. Backend only; refused while a wallet is open.
    fn set_proxy(&self, proxy: String) -> String;
    /// What Tor carries on `network`: `all`, `identifying` (headers and filters direct, matched
    /// blocks and broadcasts over Tor) or `none` (Tor off, onion sources unrouted); it sets that
    /// network's `torUseChosen`. `{ ok, network, torUse, torUseChosen }`. Backend only; refused
    /// while any wallet is open.
    fn set_tor_use(&self, network: String, mode: String) -> String;
    /// With your own node on, where `network`'s payments go: `servers` (public Electrum servers
    /// over Tor) or `node`; until set, the node in Logos when bitcoind sends privately, else
    /// servers. `{ ok, network, localSends, localSendsChosen, localSendsRecommended,
    /// sendServers }`. Backend only; refused while any wallet is open.
    fn set_local_sends(&self, network: String, via: String) -> String;
    /// Whether a wallet is open on `network`, which locks its settings. Backend only.
    fn set_wallet_open(&self, network: String, open: bool) -> String;
    /// `{ ok, network, proxy, chain, history, pending, fees, broadcast, check, peers, unrouted,
/// torUse, kyotoSplit }`, each role `[{ id, kind, url, operator, route: tor|direct|onion, credentials?,
/// certSha256?, userAdded? }]`, `peers` `[{ peer: "host:port", source: list|learned|seed|own, ok,
/// services? }]` (`ok`: it ever worked; `services` for clearnet peers). `kyotoSplit`, in
/// `identifying` only: `{ chain: { route: direct, peers }, tor: { route: onion, peers } }`.
/// Backend and wallet core.
    fn route_table(&self, network: String) -> String;
    /// Marks a source suspect until the backend clears it; `height` decimal, or empty.
    /// Backend and wallet core.
    fn report_mismatch(&self, network: String, source_id: String, kind: String, height: String) -> String;
    /// `{ ok, network, sourceId, cleared }`. Backend only.
    fn clear_suspect(&self, network: String, source_id: String) -> String;
    /// `{ ok, network, list: { format, network, version, created, date, note, peers },
    /// ownPeers, usable, counts: { list, learned, seed, usable, okLast30d },
    /// route, kyotoTor, torUse, clearnet: { list, usable, counts } }`; `usable` as route_table's
    /// `peers`; `clearnet` null on regtest.
    fn peer_list(&self, network: String) -> String;
    /// The user's own Kyoto peers (a JSON array of host[:port]), which replace the list; `[]`
    /// goes back to it. Answers as peer_list. Backend only; refused while a wallet is open.
    fn set_own_peers(&self, network: String, peers_json: String) -> String;
    /// What Kyoto saw: `{ outcomes: [{ peer, ok, reason? }], learned: [{ addr, port, services,
    /// seenAt, from }] }`, at most 500 of each. An outcome updates the peer's record; the third
    /// failure in a row skips it for 24 h. A learned peer is kept if it is onion v3, or a public
    /// IP address at most 2 per /16 or /32 (on regtest, on your network), with bits 0, 3 and 6,
    /// seen within 3 days. `{ ok, network, outcomes:
    /// { applied, unknown }, learned: { added, updated, refused }, counts }`. Wallet core only.
    fn report_peers(&self, network: String, report_json: String) -> String;
    /// `{ ok, network, overall, pending, sources: [{ id, kind, state, tipHeight, tipHash, rttMs,
    /// route, checkedAt, error, serverVersion, suspect, certificate?, ... }], tor, torUse, torUseChosen }`
    /// from address-free calls only. `tor` is the built-in Tor's `{ state, progress, detail, socks,
    /// answered }` while the proxy is it and Tor is used, else null; `answered` is false until tor_module answers. A TLS server's `certificate` is `{ certSha256, subject, issuer, notBefore,
    /// notAfter, trusted }`, also when untrusted, for the app to offer pinning it.
    fn source_health(&self, network: String) -> String;
    /// Probes `source_id` now, or every enabled server when empty, then answers as
    /// source_health plus `answered`, within 15 s.
    fn probe(&self, network: String, source_id: String) -> String;
    /// `{ ok, network, enabled, available, status?, error? }` from bitcoind_module, when loaded.
    fn local_node(&self, network: String) -> String;
    /// `{ ok, network, sourceId, username, password }` of an RPC server. Wallet core only.
    fn source_credentials(&self, network: String, source_id: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

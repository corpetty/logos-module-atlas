// Extracted by logos-module-atlas from logos-co/logos-evm-beacon-api-module@d0ac27ddbed6:rust-lib/src/glue.rs
// https://github.com/logos-co/logos-evm-beacon-api-module/blob/d0ac27ddbed65089a54e45a5c7b805891c4c0e47/rust-lib/src/glue.rs

pub trait BeaconApiModule: Send + Sync + 'static {
    /// Seed the built-in providers, per provider and only where absent; a default the user
    /// removed is never re-added. Any consumer may call it, any number of times.
    /// `{ ok, applied, seeded: { "<chainId>": [id, ...] } }`.
    fn init_defaults(&self) -> String;
    /// No network I/O. `{ ok, state: unready|unconfigured|configured, chains: [...] }`.
    fn config_status(&self) -> String;
    /// `{ ok, config: { providers, proxy?, proxyRequired, timeoutSecs } }`.
    fn get_beacon_config(&self, chain_id: i64) -> String;
    /// Patch `proxy` / `proxyRequired` / `timeoutSecs`, and replace `providers` when given.
    /// Omitted keeps; `"proxy": null` clears. Creates the chain if absent.
    fn set_beacon_config(&self, chain_id: i64, config_json: String) -> String;
    fn remove_beacon_config(&self, chain_id: i64) -> String;
    /// `{ ok, chainId, network, providers: [{ id, endpoint, enabled, source, https, health }] }`.
    fn list_providers(&self, chain_id: i64) -> String;
    /// `provider_json`: `{ endpoint, id?, enabled? }`. An omitted id is derived from the host.
    fn add_provider(&self, chain_id: i64, provider_json: String) -> String;
    fn remove_provider(&self, chain_id: i64, provider_id: String) -> String;
    fn set_provider_enabled(&self, chain_id: i64, provider_id: String, enabled: bool) -> String;
    /// Live check of one provider: whether it serves the light-client API, with the
    /// `Eth-Consensus-Version` header the verified proxy needs, and its slot lag.
    fn provider_health(&self, chain_id: i64, provider_id: String) -> String;

    /// One light-client request, named as libverifproxy's beacon transport names it:
    /// `getLightClientBootstrap` `{block_root}`, `getLightClientUpdatesByRange`
    /// `{start_period, count}`, `getLightClientOptimisticUpdate`, `getLightClientFinalityUpdate`.
    /// `provider` (may be empty) is tried first; the others follow on any failure.
    /// `deadline_ms` bounds the whole failover (0 = 30 s, capped at 600 s).
    /// `{ ok, provider, body, attempts }`; `body` is the provider's JSON text, verbatim.
    fn lc_request(&self, chain_id: i64, endpoint: String, params_json: String, provider: String,
                  deadline_ms: i64) -> String;
    /// The finalized header from https providers only. A starting point to show a user, not a
    /// trust anchor. `{ ok, root, slot, provider, endpoint }`.
    fn finalized_header(&self, chain_id: i64) -> String;
    /// A GET under `/eth/v1/` or `/eth/v2/`, for diagnostics. `{ ok, provider, result }`.
    fn raw_get(&self, chain_id: i64, path: String, provider: String) -> String;

    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

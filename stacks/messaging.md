# Messaging stack

**Pinned at:** delivery_module 0.3.3 (`1d995bd`), chat_module 0.4.0 (`2d1bb98`), chat_ui 0.4.0
(`c7f928a`), delivery_demo 0.3.0 (`8625dba`), libp2p_module 1.1.0 (`49f7743`),
liblogos_rln_module 0.12.0 + liblogos_lez_rln_module 5.1.0 (logos-rln-modules `d9f8b3d`); Basecamp 0.3.2 (`f2fae63`).

Scope: Logos Basecamp 0.3.2 default catalog `logos-co/logos-modules-release`, re-verified against the
index of 2026-11-30T12:29:49Z. All source facts below were read at the commits the registry pins; links are
commit-pinned. "Unverified" = read in code/docs but not exercised at runtime. **Read
[Catalog state](#catalog-state-delivery-040-withdrawn-chat-040-not-installable) first**: the newest chat
cannot be installed from the default catalog.

## Summary

`delivery_module` is the transport everything else rides on: a C++ "universal" Logos module
wrapping `liblogosdelivery` (Nim, logos-delivery / Waku lineage) behind a C FFI. It runs **one
node per Logos Core instance**, shared by every module that depends on it; the first module to
call `createNode` picks the network for all of them. Apps publish raw bytes to a *content
topic* (`send`), subscribe to topics (`subscribe`), and receive everything through the
module-wide `messageReceived` event. `chat_module` (Rust, libchat) layers e2e-encrypted 1:1 and
group chat on top; `chat_ui` and `delivery_demo` are `ui_qml` front ends. `libp2p_module` is an
optional delivery dependency (plugin-hosted Kademlia discovery) and a standalone libp2p API.
The two RLN modules supply rate-limit proofs: the `logos.test` preset turns RLN **on**, so a
`logos.test` node needs both RLN modules installed, and a funded, active membership to *send*
(since delivery 0.3.1 a node without one still starts and receives).

## Catalog state: delivery 0.4.0 withdrawn, chat 0.4.0 not installable

As of the 2026-11-30T12:29:49Z index:

- **`delivery_module`'s newest version is 0.3.3, and it is the mix-routing code.** 0.4.0 (tag `v0.4.0`, `1e1fb56`: native Mix
  routing [#148](https://github.com/logos-co/logos-delivery-module/pull/148) and `logos.test` on the LEZ v0.3.1 registry
  [#160](https://github.com/logos-co/logos-delivery-module/pull/160)) entered the catalog on 2026-10-14 (catalog
  [#117](https://github.com/logos-co/logos-modules-release/pull/117), merged 20:42Z). Under two hours later catalog
  [#118](https://github.com/logos-co/logos-modules-release/pull/118) moved the pointer to `1d995bd`, "Same code as v0.4.0; only
  `metadata.json` changes version", to publish a 0.3.3 package for `logos.test` (Jenkins `DELIVERY_VERSION=0.3.3`), with 0.4.0 "to be
  unpublished afterwards". The module repo says the same: [#166](https://github.com/logos-co/logos-delivery-module/pull/166)
  re-released the v0.4.0 code as 0.3.3 and [#167](https://github.com/logos-co/logos-delivery-module/pull/167) calls v0.4.0 "withdrawn".
  `git diff 1e1fb56 1d995bd` touches only `metadata.json`, so everything this page says about Mix, `manage-backend` and the new
  `logos.test` registry holds for 0.3.3. A first unpublish run on 2026-10-14 was given `v0.4.0` and matched nothing (it looked for
  tag `delivery_module-vv0.4.0`); the release and tag `delivery_module-v0.4.0` were deleted on 2026-11-04 at 20:37Z
  ([run 41908271628](https://github.com/logos-co/logos-modules-release/actions/runs/41908271628), which ended "cancelled" after
  the deletion). The 2026-11-04T12:26Z index still listed 0.4.0; the 2026-11-05T12:28Z index did not. The `v0.4.0` tag is gone
  from `logos-delivery-module` too. Published reasons stop at the 0.3.3 package for the `logos.test` fleet; why the version
  had to go down rather than stay 0.4.0 is not stated (**unverified**).
- **`chat_module` 0.4.0 and `chat_ui` 0.4.0 (both 2026-11-28) declare `delivery_module >=0.4.0`**, which no catalog version
  satisfies, so under liblogos' dependency gate neither loads from the default catalog. What Basecamp's Package Manager does when
  asked to install them (refuse, or install and then fail to load) is **unverified**. The newest chat that installs is
  `chat_module` 0.3.0 + `chat_ui` 0.3.0 (`>=0.3.0`, met by 0.3.3).
- **Forcing chat 0.4.0 onto 0.3.3 would not work either.** It is built against `logos-delivery-module` master `b0575d3`
  (metadata version 0.4.0, between v0.4.0-rc.2 and rc.3; [flake.nix#L16](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/flake.nix#L16)
  follows master), the new 0.4.0 line, where `send` returns the message hash, `messageSent`, `messagePropagated` and `messageError`
  carry that hash instead of a request id (`messageError` gains a kind, `messageQueued` is gone), and the node-info ids are renamed
  ([chat #110](https://github.com/logos-co/logos-chat-module/commit/c23ba27); [plugin.h at b0575d3](https://github.com/logos-co/logos-delivery-module/blob/b0575d33935ed97354c4dd95878111f057110ad4/src/delivery_module_plugin.h)).
  0.3.3 still answers with request ids, so chat 0.4.0 could not match send outcomes (read from source, not run: **unverified**).
- **The next delivery 0.4.0 is not in the catalog.** Upstream is at `v0.4.0-rc.5` (tagged 2026-11-30T13:59Z, after the index), which
  makes `rln_module` a required dependency ([#219](https://github.com/logos-co/logos-delivery-module/pull/219)); the catalog has no
  `rln_module`, only `liblogos_rln_module` and `liblogos_lez_rln_module`.

## Modules

| module | type / interface | role | depends on (metadata.json) | catalog version | pinned source |
|---|---|---|---|---|---|
| [`delivery_module`](../modules/delivery_module/README.md) | core / universal (C++ header codegen) | message transport node (relay/filter/lightpush/store, reliable channels, native Mix) | none; **optional** `libp2p_module`, `liblogos_rln_module` (both unversioned) | 0.3.3 (0.4.0 withdrawn) | logos-delivery-module `1d995bd` (tag v0.3.3; the withdrawn v0.4.0 `1e1fb56` plus a version bump) |
| [`chat_module`](../modules/chat_module/README.md) | core / cdylib (Rust, LIDL) | e2e chat (DirectV1, GroupV3 since 0.4.0) over delivery | `delivery_module >=0.4.0` (**unmet in the catalog**; 0.3.0 had `>=0.3.0`) | 0.4.0 | logos-chat-module `2d1bb98` (v0.4.0) |
| [`chat_ui`](../modules/chat_ui/README.md) | ui_qml (C++ backend + QML, .rep) | Chat app UI | `chat_module >=0.4.0`, `delivery_module >=0.4.0` (**unmet**; 0.3.0 had `>=0.3.0`) | 0.4.0 | logos-chat-ui `c7f928a` (v0.4.0) |
| [`delivery_demo`](../modules/delivery_demo/README.md) | ui_qml | educational playground for every delivery call | `delivery_module`, `liblogos_rln_module` | 0.3.0 | logos-delivery-demo `8625dbab` (v0.3.0) |
| [`libp2p_module`](../modules/libp2p_module/README.md) | core / universal | nim-libp2p node: peers, streams, gossipsub, kad DHT, service discovery | none | 1.1.0 | logos-libp2p-module `49f7743` (v1.1.0) |
| [`liblogos_rln_module`](../modules/liblogos_rln_module/README.md) | core / cdylib (Rust, zerokit) | RLN membership mgmt + proof gen/verify, encrypted keystore | `liblogos_lez_rln_module` | 0.12.0 | logos-rln-modules `d9f8b3d` (`logos-rln-module/`) |
| [`liblogos_lez_rln_module`](../modules/liblogos_lez_rln_module/README.md) | core / cdylib (Rust, LEZ wallet) | RLN registry provider: LEZ chain reads, Register tx, own wallet | none | 5.1.0 | logos-rln-modules `d9f8b3d` (`logos-lez-rln-module/`) |

Platforms (2026-11-30 index): `delivery_module` 0.3.3, `libp2p_module` and `liblogos_lez_rln_module` ship **no
windows-x86_64** build; the other four do. Since everything here except `libp2p_module` and the RLN pair needs
`delivery_module`, the catalog offers no working messaging on Windows. None of these is bundled in Basecamp 0.3.2; all
come from the catalog.

## Dependency / call direction

```mermaid
graph LR
  chat_ui -->|calls + events| chat_module
  chat_ui -. "declared dep only, no direct calls found" .-> delivery_module
  chat_module -->|createNode/start/send/subscribe| delivery_module
  delivery_demo --> delivery_module
  delivery_demo -->|get_epoch_quota, get_membership_state| liblogos_rln_module
  other["your module (e.g. Muster)"] --> delivery_module
  delivery_module -->|in-process C FFI| liblogosdelivery[(liblogosdelivery)]
  liblogosdelivery -->|p2p| fleet((logos.test / logos.dev fleet))
  delivery_module -. "optional: pluginKadDiscovery" .-> libp2p_module
  delivery_module -. "optional: RLN preset, in-process bridge" .-> liblogos_rln_module
  liblogos_rln_module --> liblogos_lez_rln_module
  liblogos_lez_rln_module -->|HTTP JSON-RPC| lez((LEZ sequencer))
  chat_module -->|HTTPS| reg((devnet.chat-kc.logos.co registry))
```

Events flow the other way: `delivery_module` events are broadcast to every subscriber in the
host, regardless of which module made the call.

## delivery_module

### Lifecycle (one node per host)

Contract: `createNode` exactly once per context, `start` before messaging, `stop` before
shutdown ([plugin.h L29-L49](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L29-L49)).

| call | returns | completion |
|---|---|---|
| `createNode(cfg: tstr) -> result` | sync; waits up to 30 s for the library callback | second call fails `"Context already initialized"` ([cpp L647-L654](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L647-L654)) |
| `start() -> result` | once dispatched | event `nodeStarted(success, message, ts)`; a failed start auto-stops the half-up node |
| `stop() -> result` | once dispatched | event `nodeStopped(success, message, ts)`; also stops the RLN backend unless the preset sets `manage-backend: false` (0.3.3; first shipped as 0.4.0) |
| `getNodeInfo(id)` | sync | ids: `Version`, `Metrics`, `MyMultiaddresses`, `MyENR`, `MyPeerId`, `IsRunning` (`"true"`/`"false"`) — fails `"Context not initialized"` before any `createNode` |
| `getConnectionStatus()` | sync | `Disconnected` / `PartiallyConnected` / `Connected`; event only fires on transitions |

There is no destroy/re-create: switching network means unloading the module (process
restart). `delivery_demo` documents the shared-node model explicitly
([README L107-L111](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/README.md#L107-L111)):
the event log shows all modules' traffic, and `unsubscribe` / `channelClose` affect topics other
modules opened.

### Publish / subscribe / receive (Messaging API — the stable layer)

Signatures from the generated contract (`nix build github:logos-co/logos-delivery-module/1d995bda3128e13f21ed17e0f925f4c04d2bd117#lidl`):

```
method send(contentTopic: tstr, payload: bstr) -> result        ; value = requestId
method subscribe(contentTopic: tstr) -> result
method unsubscribe(contentTopic: tstr) -> result
event  messageReceived(messageHash: tstr, contentTopic: tstr, payload: bstr, source: tstr, timestamp: int)
event  messageQueued|messageSent|messagePropagated(requestId: tstr, messageHash: tstr, timestamp: int)
event  messageError(requestId: tstr, messageHash: tstr, error: tstr, timestamp: int)
```

- `send` base64-wraps the bytes into `{contentTopic, payload, ephemeral:false}` for
  `logosdelivery_ctx_send` ([cpp L945-L976](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L945-L976)).
  Outcome is async: `messageQueued` (RLN budget spent, still pending) → `messagePropagated` →
  `messageSent` (validated, terminal success) or `messageError`. Correlate by `requestId`.
- `subscribe` fails until the node is started (chat queues topics until then —
  [inbound.rs L354-L364](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/inbound.rs#L354-L364)).
- `messageReceived.payload` is raw bytes; `source` is `"live"` or `"history"` (Store backfill at
  startup / after a gap, on by default). Upstream dedupe is in-memory for minutes only: **dedupe
  by `messageHash` yourself** ([plugin.h L444-L457](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L444-L457)).
- `messageReceived.timestamp` is the message's own timestamp; all other events carry local
  emission time; both int64 ns since epoch ([api_reference.rst L23-L29](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/api_reference.rst#L23-L29)).
- `messageReceived` is host-wide: chat observes it for topics it never subscribed to (other modules' topics on the shared node;
  chat 0.3.0's comment also said a relay node passes on the whole shard) and filters by its topic prefix ([inbound.rs L195-L209](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/inbound.rs#L195-L209)). **Always filter on `contentTopic`.**
- Content topic format: LIP-23 `/{app}/{version}/{name}/{encoding}`; chat uses
  `/logos-chat/1/<delivery_address>/proto` ([delivery.rs L27-L34](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/delivery.rs#L27-L34)).
  Max message size on both fleets: 150 KiB.

### Reliable channels, Store, metrics, RLN surface

- `channelCreate(channelId, contentTopic, senderId)` / `channelExists(channelId)` (`"true"`/`"false"`)
  / `channelSend(channelId, payload: bstr)` → requestId / `channelClose(channelId)`. Events
  `channelMessageReceived(channelId, senderId, payload, ts)`, `channelMessageSent(channelId,
  requestId, ts)`, `channelMessageError(channelId, requestId, error, ts)`. SDS state persists;
  re-create with the same id restores it ([plugin.h L220-L270](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L220-L270)).
  Both peers must `channelCreate` the same `channelId`.
- `storeQuery(jsonQuery, peerAddr, timeoutMs)` — kernel API, explicitly unstable; query keys
  `requestId, includeData, paginationForward` (required) + `contentTopics, timeStart/End (ns),
  messageHashes, paginationCursor, paginationLimit` ([plugin.h L182-L218](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L182-L218)).
- **Native Mix (0.3.3, first shipped as the withdrawn 0.4.0; [#148](https://github.com/logos-co/logos-delivery-module/pull/148))**:
  `anonymityLevel: "Required"` routes application `send()` through Mix, with no direct-send
  fallback when Mix is unavailable; set `mix-rln-registry-id`, `mix-rln-identifier-hex`,
  `mix-rln-metadata-topic` for the shared Mix proof provider, and all Mix peers must use
  compatible scopes, epochs and proof encoding. New methods `getLocalMixPeerRecord() -> result`
  (this node's Mix record) and `addMixPeer(recordJson: tstr) -> result` (install another
  participant's), both failing `"Context not initialized"` before `createNode`
  ([cpp L1373-L1384](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L1373-L1384)); the README says a created
  node with Mix enabled is required (**unverified** at runtime). The Mix exit must offer Lightpush
  and connect to Relay. Mix calls `liblogos_rln_module` through the bridge, so shared Mix needs
  Relay RLN enabled before startup and uses a separate RLN scope from Relay
  ([README L136-L166](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/README.md#L136-L166)). The two methods' generated `description` is the
  copy-pasted `getNodeInfo` doc, so ignore it.
- `collectOpenMetricsText() -> tstr` (Prometheus text for the `openmetrics` module); `getAvailableConfigs()`.
- `rlnState()` → `{state: Disabled|Initializing|Ready|Failed, message, registryId?, rlnIdentifier?, epochSizeSec?}`;
  event `rlnStateChanged(state, message, ts)`. `rlnRespond(reqId, resultJson)`,
  `rlnBridgeEnable()` and the four `dispatchRln*RequestEvent`s are plumbing; the in-process
  bridge answers them on RLN presets ([plugin.h L338-L403](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L338-L403)).

### Configuration & presets

`createNode` JSON passes through verbatim to logos-delivery (`parseLogosDeliveryConf`).
App-developer shape ([plugin.h L65-L136](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L65-L136)):

```json
{ "mode": "Core", "preset": "logos.test",
  "messagingOverrides": { "logLevel": "INFO", "anonymityLevel": "None", "nat": "extip:1.2.3.4" } }
```

- Top level may only hold `entryLayer, mode, preset, kernelConf, messagingOverrides,
  channelsOverrides` (case-insensitive). **Any other top-level key flips to the legacy flat
  parser**, whose fixed port defaults collide between instances; the layered shape gets
  OS-assigned ports ([cpp L551-L564](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L551-L564)).
- `entryLayer`: `kernel` | `messaging` | `channels` (default). Kernel-only nodes reject
  `send`/`subscribe`/`channel*`.
- `mode`: `Core` (relay) | `Edge` (light node).
- `messagingOverrides` keys seen in sources: `logLevel`, `anonymityLevel` (`None` default |
  `Preferred` | `Required`; >None mounts mix; a mix node reports Disconnected until a mix exit
  is ready), `nat` (`any` default | `none` | `upnp` | `pmp` | `extip:<IP>`), `tcp-port`,
  `discv5-udp-port`, `quic-port`, `entry-node` (array of multiaddrs, for local peering),
  `cluster-id`, `backfillEnabled` (true), `backfillRequestTimeoutSeconds` (10),
  `pluginKadDiscovery`, `kad-bootstrap-node`, `localStoragePath`.

| preset | cluster | RLN | notes ([networks.md L26-L38](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/networks.md#L26-L38)) |
|---|---|---|---|
| `logos.test` | 2 | **on**: registry `logos:testnet:fd322d32…b971` (deployment `testnet-v03-z3`, LEZ v0.3.1; **new in 0.3.3**, first shipped as 0.4.0), 600 s epochs, proofs attached, validation **off** | stable testnet fleet; default in chat |
| `logos.dev` | 3 | off | bleeding-edge fleet, may break |
| `twn`, `status.prod`, `""` | – | off | accepted preset names |

Both fleets: auto-sharding (8 shards), mix routing, discv5, Kademlia discovery on (networks.md unchanged since 0.3.2). RLN is not a
caller setting: it comes from the preset table in
[rln_presets.cpp L40-L62](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/rln_presets.cpp#L40-L62);
override via `LOGOS_DELIVERY_RLN_PRESETS=<json file>` (exact preset spellings only, typos are
fatal; 0.3.3 (as 0.4.0 before it) adds a boolean `manage-backend`, default true, which when false leaves RLN backend start/stop to the host — [README L136-L166](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/README.md#L136-L166)). RLN identifier is application-wide `sha256("rln/logos-delivery/v0.0.1")` =
`5e269b6a…b977`. Bring-up: `createNode` installs the RLN plugin, then a background thread starts
`liblogos_rln_module` with `{"registries":[registryId],"epoch_size_sec":600}`; if `start` fails,
`rlnState` goes to `Failed` with the RLN module's error. **Changed in 0.3.1**
([#158](https://github.com/logos-co/logos-delivery-module/pull/158)): the library's
`get_membership_state` check at startup no longer blocks `start`; a node without an
`active`/`grace_period` membership logs a notice, starts, subscribes and relays, and only its
sends fail ([rln.md L24-L88](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/rln.md#L24-L88)).
With rate limiting on (`rate-limit-enabled`), each send asks `get_epoch_quota` and is queued
(`messageQueued`) while `remaining` is 0.
**Changed in 0.3.3** (first shipped as 0.4.0; [#160](https://github.com/logos-co/logos-delivery-module/pull/160)): `logos.test` moved to a new registry on the LEZ v0.3.1 testnet (sequencer `https://testnet.lez.logos.co/`); the old registry `logos:testnet:841312e9…c893` is no longer used, a membership registered there does not carry over (`get_membership_state` reports `unknown`), and sends fail until the node holds a membership in the new one ([rln.md L24-L88](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/rln.md#L24-L88)). `enableValidation` is still false ([rln_presets.cpp L40-L62](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/rln_presets.cpp#L40-L62)).
`pluginKadDiscovery: true` requires `libp2p_module` installed (without it `start` fails and the
node is stopped — [run-node.md L370-L372](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/run-node.md#L370-L372)). Since 0.3.2 **every** DHT bootstrap peer is handed to
libp2p (0.3.0 passed only the first); libp2p dials them inside its `start`, whose fixed 10 s call
deadline a slow set can outlast — it carries on and is not reissued; `LD_DISCO_TRACE=<file>` traces the plugin boundary
([architecture.md L52-L70](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/architecture.md#L52-L70)).

### Persistence

Node state defaults to `<instance persistence path>/data` (injected as `localStoragePath` unless
the config names one) — [cpp L591-L645](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L591-L645).
Reliable-channel state persists there. Run multiple local instances with separate session dirs
(`--user-dir` for the standalone app, `--config-dir` for logoscore/logosctl).

## chat_module and chat_ui

Contract: [`rust-lib/chat_module.lidl`](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/chat_module.lidl) (0.4.0; `modules/chat_module/chat_module.lidl` here).
**0.4.0 does not load from the default catalog** ([Catalog state](#catalog-state-delivery-040-withdrawn-chat-040-not-installable));
the table describes 0.4.0, and [What changed in 0.4.0](#what-changed-in-chat-040) lists what differs from the installable 0.3.0.

| flow | call(s) |
|---|---|
| init | `init(config: ChatConfig{ ?delivery_preset (default "logos.test"), ?log_level }) -> result`. Returns before the network is up; readiness = event `delivery_state_changed` reaching `"online"`. Subscribe to events **before** `init`. Re-`init` while initialised is a no-op; `shutdown()` first to reconfigure ([lidl L119-L156](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/chat_module.lidl#L119-L156)) |
| identity | `get_address() -> tstr` (the account's address, stable across restarts since 0.4.0; share out-of-band), `get_display_name(address) -> tstr`, `set_display_name(display_name) -> result` (public, in the account's log on the registry; ≤ 64 bytes UTF-8, cannot be cleared) |
| create conversation | `create_conversation(peer_address) -> result` (convo_id); `create_group_conversation(name, desc)` (a GroupV3 group); `add_group_members(convo_id, peer_addresses: [tstr])` (one commit, applied ~2 min later; a second add from this installation fails until then) |
| send | `send_message(convo_id, content: tstr) -> result` — success = handed to delivery, not delivered; `message_delivered` follows once another member received it (GroupV3 only) |
| read | `list_conversations() -> [Conversation]` (now with `protocol`, `peer`), `get_messages(convo_id) -> [Message]` (newest 500 reloaded; `message_id`, `delivered`), `list_group_members`, `get_debug_data(convo_id) -> result`, `status() -> Status` |
| local mgmt | `set_conversation_nickname`, `delete_conversation`, `get_log_path`, `health` |

Events ([lidl L257-L294](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/chat_module.lidl#L257-L294)):
`message_received(convo_id, content, timestamp_ms, sender)`, `message_sent(convo_id, content,
timestamp_ms, message_id)`, `message_delivered(convo_id, message_id)`, `conversation_created(convo_id, is_outgoing, peer_label, kind, name, desc)`,
`conversation_updated(convo_id)`, `members_changed(convo_id)`, `conversation_deleted(convo_id)`,
`delivery_state_changed(delivery_state: initialising|online|offline|error|stopped, detail, delivery_adopted)`,
`display_name_changed(address, display_name)`.

How chat drives delivery ([actions.rs L422-L510](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L422-L510)):
`createNode({"mode":"Core","preset":<p>,"messagingOverrides":{"logLevel":"ERROR"}})`, or, when the module's environment sets
`LOGOS_CHAT_DELIVERY_CONFIG_PATH`, that file's JSON object verbatim ([L377-L399](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L377-L399)); if refused,
probe `getNodeInfo("Version")` — an answer means another module owns the node, so it **adopts**
it (`delivery_adopted=true`, keeps that node's preset) — then `start()`. Since 0.4.0 it marks itself
`online` on delivery's `nodeStarted`, not when `start()` is accepted ([L1000-L1019](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L1000-L1019)), and maps later
`connectionStateChanged`: `Connected|PartiallyConnected` → online, `Disconnected` → **offline** (new; calls still work), anything else → error
([inbound.rs L445-L453](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/inbound.rs#L445-L453)). It never stops
the node. It subscribes `messageReceived`, `nodeStarted`, `messagePropagated`, `messageError` and `connectionStateChanged` before starting
([actions.rs L210-L240](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L210-L240)), and matches each send's outcome by the **message hash** `send` returns,
which only the new delivery 0.4.0 line does.

Persistence/identity: `chat.db` (SQLCipher, WAL) in the instance persistence path, keyed from the
path itself — obfuscated, not protected ([persistence.rs L1-L21](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/persistence.rs#L1-L21)). Since 0.4.0 it also
keeps the seed of the **account key**, so the address and display name survive a restart, and whoever can read the instance directory can
run as the account. Each `init` is still a new *installation* of that account, which the account's log on the registry endorses in place of
the earlier ones (room for about 2,380 inits, fewer for each display name set; then `init` fails); libchat's MLS state stays
**in-memory only** (`LIBCHAT_PERSISTENCE_ENABLED = false`, [module.rs L44-L52](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/module.rs#L44-L52)), so old
conversations reload `history_only`. Accounts, key packages and account logs go to `https://devnet.chat-kc.logos.co`, or to
`LOGOS_CHAT_CONTACT_REGISTRY_URL` when set ([actions.rs L32-L43](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L32-L43)); `init` fails when that is unreachable.
`init` fails if the host assigned no persistence path.

`chat_ui` calls only `chat_module` (init with preset `logos.test`, or `LOGOS_CHAT_DELIVERY_PRESET` when set,
[ChatBackend.cpp L29-L40](https://github.com/logos-co/logos-chat-ui/blob/c7f928a6250266b1a173bd116ea9a0c439326fd9/src/ChatBackend.cpp#L29-L40), [L258-L271](https://github.com/logos-co/logos-chat-ui/blob/c7f928a6250266b1a173bd116ea9a0c439326fd9/src/ChatBackend.cpp#L258-L271));
its `delivery_module` dependency appears to exist only so the host installs/loads it. Its 0.4.0 backend contract
([ChatBackend.rep](https://github.com/logos-co/logos-chat-ui/blob/c7f928a6250266b1a173bd116ea9a0c439326fd9/src/ChatBackend.rep)) adds an `Offline` status, the account's name (`myAccountName`, `saveMyAccountName`),
`addGroupMembers(conversationId, peerAddresses)` in place of `addGroupMember`, the current conversation's `currentProtocol` and
`currentPeerLabel`, and a developer-tools panel over `get_debug_data` (`debugData`, `debugDataShown`, `refreshDebugData`).

### What changed in chat 0.4.0

From the 0.3.0 pins (`5053dd5`, `15c16ca`) to 0.4.0 (`2d1bb98`, `c7f928a`), read from the commits and the contract diff:

- **Breaking, contract:** `add_group_member(convo_id, peer_address)` became `add_group_members(convo_id, peer_addresses: [tstr])`
  ([#113](https://github.com/logos-co/logos-chat-module/commit/c508f0d)); `get_installation_name` / `set_installation_name` were removed
  ([#105](https://github.com/logos-co/logos-chat-module/commit/f11d55e)); `message_sent` gained `message_id`.
- **New:** GroupV3 groups instead of GroupV2 ([#100](https://github.com/logos-co/logos-chat-module/commit/b53abd6)); `get_display_name`,
  `set_display_name` and `display_name_changed` ([#107](https://github.com/logos-co/logos-chat-module/commit/28a38d9),
  [#109](https://github.com/logos-co/logos-chat-module/commit/8386227)); `message_delivered` and `Message.delivered` / `message_id`,
  `Conversation.protocol` ([#104](https://github.com/logos-co/logos-chat-module/commit/dee11bb)); `Conversation.peer`; `get_debug_data`
  ([#101](https://github.com/logos-co/logos-chat-module/commit/de43db4)); the `offline` delivery state; the two environment overrides
  ([#115](https://github.com/logos-co/logos-chat-module/commit/bb0bf0d)).
- **Behaviour:** the account persists across restarts ([#109](https://github.com/logos-co/logos-chat-module/commit/8386227));
  `online` waits for `nodeStarted` ([#91](https://github.com/logos-co/logos-chat-module/commit/0ef339e)); account logs are cached for
  30 minutes, so a revoked installation can pass for up to 30 minutes ([#117](https://github.com/logos-co/logos-chat-module/commit/b7d51fb)).
- **Delivery:** built on the new delivery 0.4.0 line (Store fetch via `StoreNodes`, hash-keyed send outcomes;
  [#110](https://github.com/logos-co/logos-chat-module/commit/c23ba27), [#118](https://github.com/logos-co/logos-chat-module/commit/0e51889),
  [#119](https://github.com/logos-co/logos-chat-module/commit/2d1bb98)), hence `delivery_module >=0.4.0`. #118 also says that line takes
  RLN from `rln_module`, `rln_lez_module` and `membership_allocation_client_module`, none of which the catalog has.

## delivery_demo

Reference C++ consumer; read it before writing a delivery client. `initLogos` builds
`LogosModules(api)`, wires events, then *reads* node state (node may already exist)
([plugin.cpp L23-L44](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/src/delivery_demo_plugin.cpp#L23-L44));
event handlers + queued hops ([L46-L171](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/src/delivery_demo_plugin.cpp#L46-L171));
`createNode`+`start` ([L313-L378](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/src/delivery_demo_plugin.cpp#L313-L378));
`send` with raw `QByteArray` ([L462-L475](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/src/delivery_demo_plugin.cpp#L462-L475)).
It also polls `liblogos_rln_module.get_epoch_quota` (2 s) and `get_membership_state` (10 s)
using the scope read back from `delivery_module.rlnState()`. Its README still documents a
`configureRln` method and "pinned to v0.2.0" — stale; the code and flake target v0.3.0, where
RLN comes from the preset.

## libp2p_module

Standalone nim-libp2p node, one per host, created with defaults at load. Config via env
`LIBP2P_MODULE_CONFIG` (inline JSON or path) or `createNode(configJson)` before `start`; schema
in [metadata.json L18-L58](https://github.com/logos-co/logos-libp2p-module/blob/49f77430fbe6cc8dbb8eee2361670d7396565e5b/metadata.json#L18-L58)
(`addrs`, `bootstrapNodes`, `transport` tcp|quic, `privKey`, `mountGossipsub`, `mountKad`,
`mountServiceDiscovery`, NAT/relay flags, gossipsub queue/size limits). API groups
([plugin.h L177-L251](https://github.com/logos-co/logos-libp2p-module/blob/49f77430fbe6cc8dbb8eee2361670d7396565e5b/src/plugin.h#L177-L251)):
peers (`connectPeer`, `connectedPeers`, `pingPeer`), streams, a JSON custom-protocol bridge
(`mountProtocol`, `protocolRequest{peerId,proto,requestB64,…}` → `{responseB64}`,
`protocolAcceptStream` polling — [README L142-L177](https://github.com/logos-co/logos-libp2p-module/blob/49f77430fbe6cc8dbb8eee2361670d7396565e5b/README.md#L142-L177)),
gossipsub (`gossipsubPublish(topic, data)`, `gossipsubSubscribe`, `gossipsubNextMessage(topic,
timeoutMs)` polling), kad DHT, service discovery (`disco*`), peerstore. Push events
`gossipsubMessage {topic,data}` and `protocolStream {streamId,proto,peerId}` are emitted but
**not declared in the LIDL**, so typed clients get no `on_*` accessor (use generic `on(name)`).
`delivery_module` with `pluginKadDiscovery` configures and shares this same node.

## RLN modules (liblogos_rln_module + liblogos_lez_rln_module)

`liblogos_rln_module` contract ([lidl](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/rust-lib/liblogos_rln_module.lidl)):
every call is scoped by `(registry_id CAIP-10, rln_identifier_hex)`. Two reply dialects: `result`
methods (`start`, `stop`, `generate_proof`, `validate_proof`, `get_epoch_quota`,
`get_registry_parameters`) vs `tstr` JSON methods with in-band `{"error":{class,kind,message}}`;
switch on `class` ∈ `not_ready|transient|budget_exhausted|permanent`
([lidl L14-L34](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/rust-lib/liblogos_rln_module.lidl#L14-L34)).
Key methods: `start(config_json{epoch_size_sec REQUIRED, max_epoch_gap?, registries?})`,
`register_membership(registry_id, rln_identifier_hex, options_json)`, `get_membership_state`,
`get_epoch_quota(…, timestamp) → {epoch_index, rate_limit, remaining}`, `generate_proof`,
`validate_proof`; event `membership_state_changed(registry_id, rln_identifier, membership_hash,
state, previous)`. Since 0.10.0 `start()` auto-provisions a **registry-wide** membership once the
lez module's own wallet payer is funded; since 0.12.0 it first checks the registry exists on the
wallet's chain and fails with `ErrorKind::UnknownRegistry` instead of waiting for funds ([ensure.rs L342-L348](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/rust-lib/src/ensure.rs#L342-L348)). `validate_proof` also accepts a decomposed Mix proof without `external_nullifier` and returns the derived one ([wire-binding.md](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/docs/wire-binding.md)) ([ensure.rs L1-L28](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/rust-lib/src/ensure.rs#L1-L28)).
Keystore lives in the instance persistence path (`rln_sealed.json`, `rln_allocations.json`,
`rln_cache.json`), auto-unlocked via `rln_autounlock.secret` by default
(`LOGOS_RLN_DISABLE_AUTO_UNLOCK=1` opts out); one process per keystore; never copy it
([README L130-L160](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-rln-module/README.md#L130-L160)).
`liblogos_lez_rln_module`: `wallet_status() → {payer, ready, state, network}` (fund that `payer`),
`use_network(reference)`, `get_native_balance`, `register_member`, registry reads, and (5.1.0)
`check_registry(config_account_id) -> {status: ok|not_deployed|wrong_generation|…, detail?}`; a
registration the program would refuse is no longer submitted. Built-in network `testnet` =
LEZ v0.3 zone, deployment `testnet-v03-z3`, sequencer `https://testnet.lez.logos.co/` (was
`http://209.38.241.182:3240/`, `testnet-z1`)
([networks.json L20-L32](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-lez-rln-module/rust-lib/networks.json#L20-L32)).
Funding for `logos.test`: ≥ 200 000 000 native LEZ testnet to the payer; membership active ~1–3
min later; rate limit 100 per 600 s epoch ([run-node.md L121-L150](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/run-node.md#L121-L155)).

## Using delivery_module from another module

1. **Declare the dependency.** `metadata.json`: `"dependencies": ["delivery_module"]` (or
   `[{ "name": "delivery_module", "version": ">=0.3.0" }]` as chat 0.3.0 does; a range like chat 0.4.0's `>=0.4.0`
   matches nothing in the catalog today, see [Catalog state](#catalog-state-delivery-040-withdrawn-chat-040-not-installable)). On a `logos.test`
   deployment also list (or ensure install of) `liblogos_rln_module`; delivery only lists it as
   optional. Optional dependencies that are *installed* are loaded with their dependent
   (measured on Basecamp 0.3.2 / logosctl 0.3.0: after `package install libp2p_module`,
   `module load delivery_module` printed "Dependencies loaded: libp2p_module" —
   [#6](https://github.com/corpetty/logos-module-atlas/issues/6)); uninstalled ones are skipped. If you read RLN state yourself, depend on it directly (delivery_demo does).
2. **Get the contract.** The builder resolves a declared dependency's contract only from a flake
   input with the **same name** (`delivery_module = { url = "github:logos-co/logos-delivery-module/v0.3.0"; inputs.logos-module-builder.follows = …; }`,
   [demo flake L13-L28](https://github.com/logos-co/logos-delivery-demo/blob/8625dbabd322f4dcc23feaaeec5108ff276f18ea/flake.nix#L13-L28)),
   or map it via `flakeInputs = { delivery_module = <input>; }` (chat). Keep emitter and consumer
   on the same `logos-module-builder` (binary event payload wire form). A cdylib module can
   instead pin a contract file with `"dependency_overrides": { "<dep>": { "file": "…lidl" } }`
   (pattern used by `liblogos_rln_module`). Exact contract: `nix build github:logos-co/logos-delivery-module/<commit>#lidl`.
3. **Subscribe first.** Register `messageReceived`, `connectionStateChanged`, `nodeStarted`
   (and `messageSent`/`messageError` if you track sends) before calling `createNode`/`start`;
   transition events are not replayed.
   - C++: `LogosModules m(api); m.delivery_module.on("messageReceived", [](const QVariantList& d){ /* d[0]=hash d[1]=topic d[2]=QByteArray payload d[3]=source d[4]=ts */ });`
   - Rust (generated client): `modules().delivery_module.on_message_received()` → `EventSubscription`;
     decode with `DeliveryModuleClient::decode_message_received(&evt)` (`message_hash`,
     `content_topic`, `payload`, `source`). Calls: `create_node_async`, `start_async`,
     `subscribe_async`, `send_async(&topic, &bytes, cb)`, `get_node_info_async`. The client's
     `Ok` only means the call arrived — unwrap the `{success,value,error}` envelope yourself
     ([delivery.rs L36-L59](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/delivery.rs#L36-L59)).
   - Nim (`logos-nim-sdk`): not covered by any source read here — unverified; generate from the same LIDL.
4. **Adopt-or-create the node.** `createNode(layered cfg)`; on failure probe
   `getNodeInfo("Version")` (or `"IsRunning"`) — success means the node exists (someone else's
   preset wins); then `start()` and wait for `nodeStarted(success=true)` or read
   `getNodeInfo("IsRunning")`/`getConnectionStatus()`. Do not call `stop()` on a node you share.
5. **Subscribe your topics after start**, publish with `send(topic, bytes)`, keep a map
   `requestId → your message` for `messageSent`/`messageError`/`messageQueued` (0.3.3; the coming 0.4.0 line returns and keys
   events by the message hash instead and drops `messageQueued`, so code written for one will not match outcomes on the other).
6. **Receive defensively:** filter `contentTopic` by your prefix, dedupe on `messageHash` (bounded
   LRU like chat's 10 000), expect `source:"history"` replays after restarts.
7. **Threading:** events arrive on the SDK dispatch thread and calls are `DirectConnection`;
   never make a synchronous delivery call from inside an event handler — hop to your own thread
   (`QMetaObject::invokeMethod(…, Qt::QueuedConnection)` in C++, a channel/worker in Rust), and
   prefer async calls for `send` (chat: sync `send` blocks the dispatch thread).
8. **Budget:** on `logos.test` every module on the node shares one RLN membership — default 100
   messages per 600 s epoch — so a chatty module starves chat and vice versa.

## Gotchas & open questions

- `createNode` is first-caller-wins for the whole host; `chat_module` defaults to `logos.test`,
  so whatever loads first decides the network for Muster too. `Status.delivery_adopted` /
  `delivery_adopted` events tell you chat joined someone else's node.
- **Installing chat from the default catalog gets you 0.3.0 at best.** 0.4.0 needs `delivery_module >=0.4.0`, which
  the catalog lacks ([Catalog state](#catalog-state-delivery-040-withdrawn-chat-040-not-installable)). Code written against the 0.4.0
  contract (`add_group_members`, `get_display_name`, `message_delivered`, …) gets bare `null` over `lp_*` from a 0.3.0 module.
- **RLN on `logos.test` changed at v0.3.0 final** (`e8f48b7`, PR #149). `chat_module` 0.3.0 is
  built against `v0.3.0-rc.3` ([flake L16](https://github.com/logos-co/logos-chat-module/blob/5053dd5062817f34a93055435781c1c448c7ce6c/flake.nix#L16)),
  where `logos.test` had RLN off, and its doctests install only delivery+chat. With catalog
  delivery 0.3.3 (rln.md: the membership gate no longer blocks `start`), a
  `logos.test` node without a funded membership should start and receive but fail sends; one
  without the RLN modules installed should end RLN bring-up in `Failed` — runtime behaviour in
  Basecamp unverified. Basecamp now offers optional
  packages during install (basecamp #452).
- **delivery_module 0.3.3 satisfies the 0.3.0 dependents.** `chat_module` 0.3.0 and
  `chat_ui` 0.3.0 declare `delivery_module >=0.3.0`; `delivery_demo` 0.3.0
  lists `delivery_module` and `liblogos_rln_module` unversioned, and delivery's own optional
  dependencies carry no range, so liblogos will load 0.3.3 with RLN 0.12.0 / lez 5.1.0 (metadata.json
  at the pinned commits). A host that installed 0.4.0 before 2026-11-04 holds the same code under a higher number; nothing
  in the catalog replaces it with 0.3.3 (whether Package Manager offers a "downgrade" is **unverified**), and that old 0.4.0
  satisfies chat 0.4.0's `>=0.4.0` without the hash-keyed API chat 0.4.0 expects. The risk is the unranged *optional* RLN pair: nothing stops an older
  `liblogos_rln_module` / `liblogos_lez_rln_module` staying installed beside delivery 0.3.3, and
  those older lez modules cannot sync the new `logos.test` zone (rln.md), so RLN bring-up or
  sends fail. Upgrade the pair to >= 0.12.0 / >= 5.1.0 together. The ABI is additive
  (`getLocalMixPeerRecord`, `addMixPeer`), so existing callers are unaffected. Not exercised at
  runtime (**unverified**).
- **Every `logos.test` membership from before 0.3.3 (first shipped as 0.4.0) is void.** The registry id changed, so a
  node that was sending on 0.3.2 starts but fails to send on 0.3.3 until it registers again
  (needs a payer funded on the v0.3.1 zone); chat has no RLN handling, so it will not say why.
- `chat_module` 0.3.0 reports `online` on `start()` acceptance, not on `nodeStarted` (0.4.0 waits for `nodeStarted`), and neither
  version has RLN handling — an RLN failure (`rlnState` `Failed`, or sends that fail for lack of a membership) is not surfaced
  by chat (unverified).
- Config keys at top level silently switch to the flat parser (port collisions between
  instances).
- `delivery_module` 0.3.3, `liblogos_lez_rln_module` and `libp2p_module` have no Windows build, so the catalog's delivery,
  chat, `pluginKadDiscovery` and `logos.test` RLN cannot work on Windows. The withdrawn 0.4.0 package did ship `windows-x86_64`
  (registry of 2026-11-04); the 0.3.3 package of the same code does not.
- `run-node.md` still says the RLN modules live in a separate catalog
  (`logos-rln-modules` index), and that `start` passes only once the membership is active
  (stale since 0.3.1, see `rln.md`); both are in the Basecamp 0.3.2 default catalog snapshot.
- `chat_module` 0.3.0's identity is ephemeral per `init`; 0.4.0 keeps the account (and its address) but each `init` is a new
  installation. Persisted history is read-only (`history_only`) in both.
- `libp2p_module` gossipsub events serialise payload as a JSON string; non-UTF-8 payloads appear
  to throw in `dump()` and be dropped before queueing ([callbacks.cpp L174-L196](https://github.com/logos-co/logos-libp2p-module/blob/49f77430fbe6cc8dbb8eee2361670d7396565e5b/src/callbacks.cpp#L174-L196)) — unverified; base64 your data.
- Open: no host-owned delivery lifecycle yet (chat TODO in actions.rs); whether `start()` on an
  already-started node is harmless is unverified (chat calls it when adopting).

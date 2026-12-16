# Messaging stack

**Pinned at:** delivery_module 0.4.2 (`c35b100`), chat_module 0.4.1 (`164f510`), chat_ui 0.4.1
(`0399b0d`), delivery_demo 0.4.1 (`1c5099f`), libp2p_module 1.1.2 (`8c21539`), rln_module 0.20.3
(`8eea90c`), rln_lez_module 6.3.2 (`6690cc6`), membership_allocation_client_module 0.3.5 (`a03a55c`),
membership_allocation_module 0.1.3 (`0865ba5`), liblogos_rln_module 0.12.0 (`d9f8b3d`), liblogos_lez_rln_module 5.1.0 (`d9f8b3d`).

Scope: Logos Basecamp 0.4.2 (`12e3506`, 2026-12-11) and its default catalog
`logos-co/logos-modules-release` (index of 2026-12-16, 2026-12-16T02:22Z). All source facts below were read at the
commits pinned in `registry.json` (`source.commit`); links are commit-pinned. "Unverified" = read in
code/docs but not exercised at runtime.

## Summary

`delivery_module` is the transport everything else rides on: a C++ "universal" Logos module
wrapping `liblogosdelivery` (Nim, logos-delivery / Waku lineage) behind a C FFI. It runs **one
node per Logos Core instance**, shared by every module that depends on it; the first module to
call `createNode` picks the network for all of them. Apps publish raw bytes to a *content
topic* (`send`), subscribe to topics (`subscribe`), and receive everything through the
module-wide `messageReceived` event. `chat_module` (Rust, libchat) layers e2e-encrypted 1:1 and
group chat on top; `chat_ui` and `delivery_demo` are `ui_qml` front ends. `libp2p_module` is a
standalone libp2p API and an optional delivery dependency that, since delivery 0.4.2, hosts a
node's Kademlia discovery by default outside Windows.

The catalog's `delivery_module` 0.4.2 (`c35b100`, published 2026-12-14) is 0.4.1 with three
changes: outside Windows a node runs Kademlia on `libp2p_module` unless its config says otherwise
([below](#configuration--presets)), the library moved to logos-delivery `7c44233`, which drops the old
`My*` node-info ids, and the node is now released when the host unloads the module rather than at
process exit. Its contract is 0.4.1's. 0.4.1 (`087f04a`, 2026-12-10) is 0.4.0's code under a new
number, so the catalog could publish it signed with Logos's new key
([commit](https://github.com/logos-co/logos-delivery-module/commit/087f04a349b6e2c16ba1790246cd6dbea31cf02e)). 0.4.0 is a December rebuild
(`acfe102`, published 2026-12-01) of a version number first published in October from `1e1fb56` and
then withdrawn. Against 0.3.x it breaks callers:
`send` now returns the message hash, the send-outcome events are keyed by that hash,
`messageQueued` is gone, and a refused send fails at once and is never retried. RLN moved to a new
three-module chain: `rln_module` (membership management and proofs), its registry provider
`rln_lez_module`, and `membership_allocation_client_module`. `rln_module` is now a **required**
dependency, so `delivery_module` does not load without all three, whatever the preset. On
`logos.test` a node holds two independent memberships, relay and Mix, on new registries in the LEZ
testnet zone; every earlier membership is void. A new node first asks a membership allocator for
one over libp2p and pays from its own LEZ wallet only when none grants. The allocator itself,
`membership_allocation_module`, joined the catalog on 2026-12-08, for operators who want to pay for
other nodes' memberships; an ordinary node does not need it. Proofs are attached but
**not validated** on `logos.test`. The older pair, `liblogos_rln_module` and
`liblogos_lez_rln_module`, is still in the catalog but nothing in the release uses it.

`delivery_module` publishes a Windows package again since 0.4.1, but `rln_lez_module` and
`membership_allocation_client_module`, which it needs through `rln_module`, do not. So nothing in this
stack runs on Windows from the catalog, even though several of its modules publish a Windows package.

**On Basecamp 0.4.2 the whole stack installs from the catalog since 2026-12-14.** 0.4.2 installs a
package under a Logos name only if Logos signed it, dependencies included. The catalog published the
RLN chain signed that day ([#165](https://github.com/logos-co/logos-modules-release/pull/165), [#167](https://github.com/logos-co/logos-modules-release/pull/167)), then `delivery_module` 0.4.2
([#173](https://github.com/logos-co/logos-modules-release/pull/173)). A first 0.4.2 that went out
unsigned through GitHub Actions the same day was unpublished and replaced by the signed one
([#175](https://github.com/logos-co/logos-modules-release/pull/175)). On 2026-12-15 it replaced the four
RLN modules with audited patch releases, signed with the same key: `rln_module` 0.20.3,
`rln_lez_module` 6.3.2, `membership_allocation_client_module` 0.3.5 and `membership_allocation_module`
0.1.3 ([#177](https://github.com/logos-co/logos-modules-release/pull/177); [below](#rln-modules)). Every latest release in this
stack, and everything it resolves to, is now signed with the current key, so `delivery_module`,
`chat_module`, `chat_ui`, `delivery_demo`, `libp2p_module` and the allocator all install. Install
`libp2p_module` with delivery: outside Windows a 0.4.2 node on `logos.test` or `logos.dev` needs it
to start ([below](#gotchas--open-questions)). Only the superseded `liblogos_rln_module` 0.12.0 and `liblogos_lez_rln_module` 5.1.0 are unsigned, and nothing
depends on them. On Basecamp 0.4.1 all of them install after the unsigned warning. The new RLN
releases check who calls them, so they need a host that reports the caller: Basecamp 0.4.0 or later,
or logosctl 0.3.2 or later (#177). On an older host `rln_module` refuses delivery's `start`. Read
from the index and source, **not run**; see [platform.md](platform.md).

## Modules

| module | type / interface | role | depends on (metadata.json) | catalog version | pinned source |
|---|---|---|---|---|---|
| [`delivery_module`](../modules/delivery_module/README.md) | core / universal (C++ header codegen) | message transport node (relay/filter/lightpush/store, reliable channels, native Mix) | **`rln_module`** (required, unversioned); optional `libp2p_module` (hosts Kademlia by default since 0.4.2) | 0.4.2 | logos-delivery-module `c35b100` (v0.4.2; v0.4.1 `087f04a` is v0.4.0 `acfe102`'s code, a tag moved from `1e1fb56`) |
| [`chat_module`](../modules/chat_module/README.md) | core / cdylib (Rust, LIDL) | e2e chat (DirectV1, GroupV3) over delivery; persistent account | `delivery_module >=0.4.0` | 0.4.1 | logos-chat-module `164f510` (v0.4.1) |
| [`chat_ui`](../modules/chat_ui/README.md) | ui_qml (C++ backend as core module `chat_ui_backend` + QML, .rep) | Chat app UI | `chat_module >=0.4.0`, `delivery_module >=0.4.0` | 0.4.1 | logos-chat-ui `0399b0d` (v0.4.1) |
| [`delivery_demo`](../modules/delivery_demo/README.md) | ui_qml (backend as core module `delivery_demo_backend`) | educational playground for every delivery call | `delivery_module`, `rln_module` (unversioned) | 0.4.1 | logos-delivery-demo `1c5099f` (v0.4.1) |
| [`libp2p_module`](../modules/libp2p_module/README.md) | core / universal | nim-libp2p node: peers, streams, gossipsub, kad DHT, service discovery | none | 1.1.2 | logos-libp2p-module `8c21539` (v1.1.2; 1.1.1's code, released again to be signed) |
| [`rln_module`](../modules/rln_module/README.md) | core / cdylib (Rust, zerokit) | RLN membership management, provisioning, proof gen/verify, encrypted keystore | `rln_lez_module`, `membership_allocation_client_module` (unversioned) | 0.20.3 | logos-rln-module `8eea90c` (0.20.1 was never published) |
| [`rln_lez_module`](../modules/rln_lez_module/README.md) | core / cdylib (Rust, LEZ `core_ffi`) | RLN registry provider: LEZ chain reads, Register tx, its own wallet | none | 6.3.2 | logos-rln-lez-module `6690cc6` |
| [`membership_allocation_client_module`](../modules/membership_allocation_client_module/README.md) | core / cdylib (Rust + nim-libp2p) | asks a membership allocator for an RLN membership over a libp2p node of its own | none | 0.3.5 | logos-membership-allocation-client-module `a03a55c` |
| [`membership_allocation_module`](../modules/membership_allocation_module/README.md) | core / cdylib (Rust) | the allocator: registers RLN memberships for other nodes and pays for them | `libp2p_module`, `rln_lez_module` (unversioned) | 0.1.3 | logos-membership-allocation-module `0865ba5` (0.1.1 was never published) |
| [`liblogos_rln_module`](../modules/liblogos_rln_module/README.md) | core / cdylib (Rust, zerokit) | **superseded** by `rln_module`; nothing depends on it | `liblogos_lez_rln_module` | 0.12.0 | logos-rln-modules `d9f8b3d` (`logos-rln-module/`) |
| [`liblogos_lez_rln_module`](../modules/liblogos_lez_rln_module/README.md) | core / cdylib (Rust, LEZ wallet) | **superseded** by `rln_lez_module`; only `liblogos_rln_module` depends on it | none | 5.1.0 | logos-rln-modules `d9f8b3d` (`logos-lez-rln-module/`) |

Platforms (catalog `main`): `delivery_module` (again since 0.4.1; 0.3.3 and 0.4.0 had none),
`chat_module`, `chat_ui`, `delivery_demo`, `rln_module`, `membership_allocation_module` and
`liblogos_rln_module` ship a windows-x86_64 package; `libp2p_module`, `rln_lez_module`,
`membership_allocation_client_module` and `liblogos_lez_rln_module` do not. Every Windows package
here needs at least one module with no Windows build, so none of them can load on Windows. The
published Windows `delivery_module` keeps `rln_module` required; delivery's flake makes it optional
only in a CI build
([flake.nix L155-L160](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/flake.nix#L155-L160)).
None of these is bundled in Basecamp 0.4.2; all come from the catalog.

## Dependency / call direction

```mermaid
graph LR
  chat_ui -->|calls + events| chat_module
  chat_ui -. "declared dep only, no direct calls found" .-> delivery_module
  chat_module -->|createNode/start/send/subscribe/storeQuery| delivery_module
  chat_module -->|HTTPS: account logs, key packages| reg((devnet.chat-kc.logos.co))
  delivery_demo --> delivery_module
  delivery_demo -->|get_epoch_quota, get_membership_state| rln_module
  other["your module (e.g. Muster)"] --> delivery_module
  delivery_module -->|in-process C FFI| liblogosdelivery[(liblogosdelivery)]
  liblogosdelivery -->|p2p| fleet((logos.test / logos.dev fleet))
  delivery_module -. "optional dep: Kademlia host, default since 0.4.2" .-> libp2p_module
  delivery_module -->|"required: start/stop, proof bridge"| rln_module
  rln_module -->|registry reads, Register tx| rln_lez_module
  rln_module -->|discover/request| membership_allocation_client_module
  membership_allocation_client_module -->|own libp2p node| alloc((membership allocators))
  alloc -. "an operator's host runs" .-> membership_allocation_module
  membership_allocation_module -->|mount protocol, advertise| libp2p_module
  membership_allocation_module -->|register_member, get_membership| rln_lez_module
  rln_lez_module -->|HTTP JSON-RPC| lez((LEZ testnet sequencer))
  liblogos_rln_module -. "superseded, unused" .-> liblogos_lez_rln_module
```

Events flow the other way: `delivery_module` events are broadcast to every subscriber in the
host, regardless of which module made the call.

## delivery_module

### Lifecycle (one node per host)

Contract: `createNode` exactly once per context, `start` before messaging, `stop` before
shutdown ([plugin.h L44-L63](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L44-L63)).

| call | returns | completion |
|---|---|---|
| `createNode(cfg: tstr) -> result` | sync; waits up to 30 s for the library callback | second call fails `"Context already initialized"`, and since 0.4.2 a call after the host began unloading the module fails `"Module is unloading"` ([cpp L908-L919](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L908-L919)) |
| `start() -> result` | once dispatched | event `nodeStarted(success, message, ts)`; a failed start auto-stops the half-up node |
| `stop() -> result` | once dispatched | event `nodeStopped(success, message, ts)`. Since 0.4.0 it leaves RLN up: the RLN backend lives as long as the node context ([cpp L1176-L1190](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L1176-L1190)) |
| `getNodeInfo(id)` | sync | ids: `Version`, `Metrics`, `Multiaddrs`, `ENR`, `PeerId`, `IsRunning` (`"true"`/`"false"`). 0.4.0 renamed `MyMultiaddresses`/`MyENR`/`MyPeerId` ([query-node.md L54-L64](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/query-node.md#L54-L64)), and since 0.4.2 the library no longer takes the old names: they fail `"Invalid node info id: …"` ([waku_state_info.nim L13-L26](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/waku/factory/waku_state_info.nim#L13-L26), [debug_api.nim L21-L25](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/library/logos_delivery_api/debug_api.nim#L21-L25)); `getAvailableNodeInfoIDs()` lists what a node offers. Fails `"Context not initialized"` before any `createNode` |
| `getConnectionStatus()` | sync | `Disconnected` / `PartiallyConnected` / `Connected`; event only fires on transitions |

There is no destroy/re-create: switching network means unloading the module (process
restart). Since 0.4.2 the host's unload releases the node, and stops an `rln_module` it started
(waiting at most 1.5 s), while events and calls still work; before, that ran from the destructor
at process exit ([plugin.h L611-L616](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L611-L616),
[cpp L367-L384](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L367-L384),
[rln_bridge.cpp L233-L234](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/rln_bridge.cpp#L233-L234)). `delivery_demo` documents the shared-node model explicitly
([README L115-L119](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/README.md#L115-L119)):
the event log shows all modules' traffic, and `unsubscribe` / `channelClose` affect topics other
modules opened.

### Publish / subscribe / receive (Messaging API, the stable layer)

Signatures from the generated contract (`nix build github:logos-co/logos-delivery-module/acfe1027050fd5eb9e6283daec77ba41634a5473#lidl`):

```
method send(contentTopic: tstr, payload: bstr) -> result        ; value = "0x…" message hash
method subscribe(contentTopic: tstr) -> result
method unsubscribe(contentTopic: tstr) -> result
event  messageReceived(messageHash: tstr, contentTopic: tstr, payload: bstr, source: tstr, timestamp: int)
event  messagePropagated(messageHash: tstr, timestamp: int)
event  messageSent(messageHash: tstr, timestamp: int)
event  messageError(messageHash: tstr, kind: tstr, error: tstr, timestamp: int)
```

- **Breaking in 0.4.0.** `send` returns the `0x` hex message hash, and every outcome event of
  that message carries it; there is no `requestId` any more. A send the node refuses (not
  connected, rate-limited, queue full) returns an error, emits no event and is **not retried**.
  `messageQueued` is gone. An accepted send reports `messagePropagated` and then `messageSent`
  (validated, terminal success) or `messageError` with `kind` `NotPropagated` (no peer took it)
  or `NotStored` (no store node confirmed it)
  ([plugin.h L165-L183](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L165-L183),
  [L452-L470](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L452-L470)).
  `send` base64-wraps the bytes into `{contentTopic, payload, ephemeral:false}`
  ([cpp L1208-L1239](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L1208-L1239)).
- Under RLN the library judges each send against the last `get_epoch_quota` it read, and once it
  has a `rate_limit` it does not send past it, so a send over budget is refused synchronously
  rather than queued ([rln.md L123-L127](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L123-L127)).
- `subscribe` fails until the node is started (chat queues topics until then:
  [delivery.rs L291-L303](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/delivery.rs#L291-L303)).
- `messageReceived.payload` is raw bytes; `source` is `"live"` or `"history"` (Store backfill at
  startup / after a gap, on by default). Upstream dedupe is in-memory for minutes only: **dedupe
  by `messageHash` yourself** ([plugin.h L472-L485](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L472-L485)).
- `messageReceived.timestamp` is the message's own timestamp; all other events carry local
  emission time; both int64 ns since epoch ([api_reference.rst L23-L29](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/api_reference.rst#L23-L29)).
- A relay (`Core`) node sees the whole shard: chat observes `messageReceived` for topics it never
  subscribed to and filters by its topic prefix ([inbound.rs L195-L210](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/inbound.rs#L195-L210)). **Always filter on `contentTopic`.**
- Content topic format: LIP-23 `/{app}/{version}/{name}/{encoding}`; chat uses
  `/logos-chat/1/<delivery_address>/proto` ([delivery.rs L27-L34](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/delivery.rs#L27-L34)).
  Max message size on both fleets: 150 KiB.

### Reliable channels, Store, metrics, RLN surface

- `channelCreate(channelId, contentTopic, senderId)` / `channelExists(channelId)` (`"true"`/`"false"`)
  / `channelSend(channelId, payload: bstr)` → requestId / `channelClose(channelId)`. Events
  `channelMessageReceived(channelId, senderId, payload, ts)`, `channelMessageSent(channelId,
  requestId, ts)`, `channelMessageError(channelId, requestId, error, ts)`. Channels kept their
  `requestId`. SDS state persists; re-create with the same id restores it
  ([plugin.h L237-L287](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L237-L287)).
  Both peers must `channelCreate` the same `channelId`.
- `storeQuery(jsonQuery, peerAddr, timeoutMs)`: kernel API, explicitly unstable; query keys
  `requestId, includeData, paginationForward` (required) + `contentTopics, timeStart/End (ns),
  messageHashes, paginationCursor, paginationLimit` ([plugin.h L199-L233](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L199-L233)).
- **Native Mix.** `anonymityLevel` `"Required"` routes application `send()` through Mix with no
  direct-send fallback; `"Preferred"` falls back to direct when Mix is unusable. Mix proves on a
  registry of its own: since 0.4.0 the preset supplies `mix-rln-registry-id`,
  `mix-rln-identifier-hex` and `mix-rln-metadata-topic`, and the module writes them into the
  config of a node that turns Mix on. All Mix peers must use compatible scopes, epochs and proof
  encoding. `getLocalMixPeerRecord() -> result` (this node's Mix record) and
  `addMixPeer(recordJson: tstr) -> result` (install another participant's), both failing
  `"Context not initialized"` before `createNode`
  ([cpp L1684-L1695](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L1684-L1695)); the README says they need a created
  node with Mix enabled (**unverified** at runtime). The Mix exit must offer Lightpush and connect
  to Relay ([README L136-L174](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/README.md#L136-L174)).
  In the generated contract `getLocalMixPeerRecord` carries `getNodeInfo`'s description and
  `getNodeInfo` has none, so ignore those two descriptions.
- `collectOpenMetricsText() -> tstr` (Prometheus text for the `openmetrics` module); `getAvailableConfigs()`.
- `rlnState()` → `{state: Disabled|Initializing|Ready|Failed, message}` plus, once a preset enables
  RLN, `registryId`, `rlnIdentifier`, `epochSizeSec`; with a Mix registry `mixRegistryId`,
  `mixRlnIdentifier`, `mixEpochSizeSec`, `mixMaxEpochGap`; and `mode`, `rateLimit`, `mixRateLimit`
  (the rates **asked**, not granted). Event `rlnStateChanged(state, message, ts)`. `Failed` is
  final for that node ([plugin.h L395-L436](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L395-L436)).
  Whether the node *holds* a membership is `rln_module.get_membership_state` with that registry
  and identifier. `rlnRespond(reqId, resultJson)`, `rlnBridgeEnable()` and the four
  `dispatchRln*RequestEvent`s are plumbing; the in-process bridge answers them through the
  co-loaded `rln_module` ([plugin.h L355-L393](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L355-L393)).

### Configuration & presets

`createNode` JSON passes through verbatim to logos-delivery (`parseLogosDeliveryConf`).
App-developer shape ([plugin.h L80-L151](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L80-L151)):

```json
{ "mode": "Core", "preset": "logos.test",
  "messagingOverrides": { "logLevel": "INFO", "anonymityLevel": "None", "nat": "extip:1.2.3.4" } }
```

- Top level may only hold `entryLayer, mode, preset, kernelConf, messagingOverrides,
  channelsOverrides` (case-insensitive). **Any other top-level key flips to the legacy flat
  parser**, whose fixed port defaults collide between instances; in the layered shape unpinned
  listening ports are OS-assigned ([cpp L588-L602](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L588-L602),
  [run-node.md L287-L290](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/run-node.md#L287-L290)).
- `entryLayer`: `kernel` | `messaging` | `channels` (default). Kernel-only nodes reject
  `send`/`subscribe`/`channel*`.
- `mode`: `Core` (relay) | `Edge` (light node). It also picks the RLN rates (below).
- `messagingOverrides` keys seen in sources: `logLevel`, `anonymityLevel` (`None` | `Preferred` |
  `Required`), `mix` (bool), `nat` (`any` default | `none` | `upnp` | `pmp` | `extip:<IP>`),
  `tcp-port`, `discv5-udp-port`, `quic-port`, `entry-node` (array of multiaddrs, for local
  peering), `cluster-id`, `backfillEnabled` (true), `backfillRequestTimeoutSeconds` (10),
  `pluginKadDiscovery`, `kad-bootstrap-node`, `localStoragePath`, `rln-relay` (bool).
- **The anonymity default is `Preferred` on `logos.test` and `logos.dev`**, not `None`: the library
  defaults an unset level to `presetAnonymityLevel(preset)`, which is `Preferred` on the two
  presets that run Mix and `None` elsewhere or with `mix: false`
  ([messaging_conf.nim L96-L102](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/api/conf/messaging_conf.nim#L96-L102),
  [logos_delivery_conf.nim L27-L47](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/api/conf/logos_delivery_conf.nim#L27-L47),
  the library revision delivery 0.4.2 locks; the module mirrors it in
  [cpp L659-L694](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L659-L694)).
  The module's own `createNode` doc still says `"None"` is the default. A node above `None` mounts
  Mix (on `logos.test` it also takes a Mix RLN membership) and reports `Disconnected` until a Mix
  exit is ready.

| preset | cluster | RLN | notes ([networks.md L26-L50](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/networks.md#L26-L50), [rln.md L50-L58](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L50-L58)) |
|---|---|---|---|
| `logos.test` | 2 | **on**: relay registry `logos:testnet:e7224061…8071c834` (rates 100–600, 600 s epochs) and Mix registry `logos:testnet:2756ac22…c23ea185` (rates 20–100, 10 s epochs, gap 3), testnet zone on LEZ v0.4.1; proofs attached, **validation off** | stable testnet fleet; default in chat |
| `logos.dev` | 3 | off, relay and Mix alike (Mix routing still on, no hop rate-limited) | bleeding-edge fleet, may break |
| `twn`, `status.prod`, `status.staging`, `""` | – | off | accepted preset names |

Both fleets: auto-sharding (8 shards), Mix routing, P2P reliability, discv5 and Kademlia
discovery on. RLN is not a caller setting: it comes from the preset table in
[rln_presets.cpp L48-L80](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/rln_presets.cpp#L48-L80).
`LOGOS_DELIVERY_RLN_PRESETS=<json file>` replaces entries by exact preset name (variant spellings
such as `logostest` fail `createNode`, although networks.md says the library itself accepts them).
An entry has `enabled`, `registry-id`, `epoch-size-sec`, and optional `max-epoch-gap`,
`enable-validation` (default `true`), `manage-backend` (default `true`; `false` leaves starting and
stopping `rln_module` to the host), `rln-identifier`, `rate-limit`, `mix-registry-id`,
`mix-rate-limit`, `mix-metadata-topic`, `mix-rln-identifier`, and per-mode `modes: {edge, core}`
rate overrides. A bad file, an unknown key type or a missing required field fails `createNode`
([rln.md L129-L321](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L129-L321)).
The relay RLN identifier is application-wide `sha256("rln/logos-delivery/v0.0.1")` = `5e269b6a…b977`;
Mix uses `mix-rln-spam-protection/v1` zero-padded to 32 bytes.

**Two memberships.** Relay RLN and Mix RLN are independent. The preset decides which exist; the
config can only drop one: relay with `rln-relay: false` (or the library's on-chain backend
keys), Mix with anything that leaves Mix off (`anonymityLevel: "None"`, or `mix: false`)
([rln.md L36-L48](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L36-L48)).
Default rates asked: relay 600 per 600 s epoch for Core and Edge, Mix 100 (Core) or 20 (Edge) per
10 s ([rln.md L177-L195](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L177-L195)).
An allocator may grant less; a rate outside the registry's bounds is refused when `rln_module`
registers, while `rlnState` stays `Ready`.

**Bring-up.** `createNode` installs the library's RLN plugin, then on its own thread calls
`rln_module.start` once, naming every registry the node takes a membership on with its epoch and
rate ([cpp L1627-L1660](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L1627-L1660)).
If that fails, `rlnState` goes `Failed` with `rln_module`'s error. The library's membership check
at startup does not block `start`: a node without an `active`/`grace_period` membership starts,
subscribes and relays, and only its sends fail. **With Mix on, wait for `rlnState` `Ready` before
the first `start()`**: the library starts the Mix proof plugin with the node, and a plugin that
cannot reach the backend fails the start
([rln.md L84-L117](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L84-L117)).

**`rln_module` is required** (`"dependencies": ["rln_module"]`,
[metadata.json L14-L15](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/metadata.json#L14-L15)).
Loading `delivery_module` fails when `rln_module`, `rln_lez_module` or
`membership_allocation_client_module` is not installed, on every preset including `logos.dev`;
a node whose preset has RLN off loads the RLN chain but never starts it
([rln.md L100-L104](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L100-L104)).
The `rln_lez_module` must be 6.3.0 or later to resolve `logos:testnet` on its own.

**Changed registries.** `logos.test` moved off the LEZ v0.3.1 zone. A membership registered on
either earlier registry (`fd322d32…7775b971` or `841312e9…2c20c893`) does not carry over, nor
does the wallet home `rln_lez_module` kept for that zone: `get_membership_state` reports
`unknown` and sends fail until the node holds a membership in the new relay registry (and, for
Mix, the new Mix registry) ([rln.md L75-L82](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/rln.md#L75-L82)).

**Plugin-hosted discovery, the default since 0.4.2.** Outside Windows, `createNode` sets
`plugin-kad-discovery: true` unless the config sets the key itself, so Kademlia runs on
`libp2p_module` wherever the preset turns it on, which `logos.test` and `logos.dev` both do
([cpp L855-L888](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L855-L888),
[run-node.md L353-L372](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/run-node.md#L353-L372),
[#173](https://github.com/logos-co/logos-modules-release/pull/173)). The flag only picks the host; the
preset, `enableKadDiscovery` or `kadBootstrapNodes` turns Kademlia on
([messaging_conf.nim L44-L55](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/api/conf/messaging_conf.nim#L44-L55)).
`libp2p_module` is still only an optional dependency, but a node that runs Kademlia on it fails
`start` and is stopped when it is not installed and loaded. Install it next to delivery, or set
`pluginKadDiscovery: false` in `messagingOverrides` (or `kernelConf`) to keep Kademlia in-process,
as delivery 0.4.1 did. On Windows, which has no `libp2p_module` build, it stays in-process.
Delivery hands every DHT bootstrap peer to libp2p with `mountKad` and `mountServiceDiscovery`
on and, since 0.4.0, **`mountGossipsub: false`** unless `LIBP2P_MODULE_CONFIG` sets
`mountGossipsub` or a gossipsub limit ([discovery_config.h L155-L161](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/discovery_config.h#L155-L161)).
Delivery 0.4.2 builds against libp2p v1.1.1
([flake.nix L23](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/flake.nix#L23)),
whose `start` returns once it listens and bootstraps Kademlia in the background; delivery's
architecture.md still describes libp2p dialing the set inside a 10 s `start`, which was 1.1.0's
behaviour ([architecture.md L52-L71](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/architecture.md#L52-L71)).
`LD_DISCO_TRACE=<file>` traces the plugin boundary. The RLN stack does not use `libp2p_module`.

### Persistence

Node state defaults to `<instance persistence path>/data` (injected as `localStoragePath` unless
the config names one) ([cpp L879-L882](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L879-L882)).
Reliable-channel state persists there. Run multiple local instances with separate session dirs
(`--user-dir` for the standalone app, `--config-dir` for logoscore/logosctl).

## How a node gets an RLN membership

What a fresh `logos.test` node does, with the default `manage-backend: true`:

1. `createNode` starts `rln_module` with both registries (relay at rate 600, Mix at 100 for a Core
   node with Mix on). `rln_module` hands the registry id's reference (`testnet`) to
   `rln_lez_module.use_network`, which binds its wallet to the built-in network: sequencer
   `https://testnet.lez.logos.co/`, registries `devnet-0.4-relay` and `devnet-0.4-mix`
   ([networks.json](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/networks.json),
   [README L38-L67](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/README.md#L38-L67)).
2. **Allocator first.** For a registry with no `allocator` key, `rln_module` runs one `discover`
   through `membership_allocation_client_module` with auth type `peer-any` (any libp2p peer, once
   per peer and registry), using the six `logos.test` Kademlia bootstrap nodes built into
   [allocator-networks.json](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/allocator-networks.json),
   and sends a `request` only if an allocator is listed. A grant settles `active` through the
   registry read-back, with no funds and no secret leaving the node. A miss is probed again every
   60 s while the node waits for funds, and once more 60 s in before paying
   ([rln_module.lidl L505-L581](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl#L505-L581)).
3. **Otherwise it pays.** The funded fallback registers from `rln_lez_module`'s own payer:
   `rln_lez_module.wallet_status()` → `{payer, payer_public_key, state, network, …}`
   ([lidl L166-L189](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/rln_lez_module.lidl#L166-L189)).
   Delivery's run-node.md says to send that account at least 200 000 000 native LEZ testnet and
   expect the membership 1–3 min later; it prices a rate-100 registration at 1 000 000, and the
   price at the preset's rates is not stated (read `get_registry_bounds` → `price_per_unit`)
   ([run-node.md L128-L170](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/run-node.md#L128-L170)).
   Since 0.20.3 `rln_module` pays only while the registry holds fewer than four live memberships
   in its keystore, funded ones in flight included; `RLN_MAX_FUNDED_PER_REGISTRY` (0–1024) changes
   that, and 0 turns paying off ([register.rs L429-L452](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/register.rs#L429-L452),
   [L560-L573](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/register.rs#L560-L573)).
4. **Watch it.** `rln_module.get_membership_state(registryId, rlnIdentifier)` reports `unknown`
   with a `provisioning` object (`step`: `delegating` | `waiting_for_wallet` |
   `awaiting_funding` | `registering` | `done` | `refused`, plus `fallback_reason` and, since
   0.20.1, `fallback_code` (`not_found` | `unavailable` | `timeout` | `credential_used` | `refused`)
   when the allocator did not deliver, and `payer`/`payer_public_key`/`required`/`price`/
   `fee_reserve`/`balance` on `awaiting_funding`), then `active` once the node can send
   ([rln_module.lidl L226-L243](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl#L226-L243)).

Whether any allocator advertises on the `logos.test` DHT today is **unverified**: no pinned
source names a running one and delivery's e2e suite does not exercise one. Anyone can run one since
2026-12-08 ([below](#membership_allocation_module)). A host that wants
another allocator, or none, sets `manage-backend: false` and starts `rln_module` itself with an
`allocator` block (`null` = funded registration only); `RLN_ALLOCATOR_NETWORKS` replaces the
built-in bootstrap table for another network. Since 0.20.3 only `delivery_module`, `rln_module` and
the host anchor may call `start` and `stop`, so that call must come from the host, not from another
module ([lib.rs L643-L655](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/lib.rs#L643-L655)). No auth-vector producer module is in the catalog,
and `peer-any` needs none.

**What 0.20.2 changed.** The catalog went from 0.20.0 to 0.20.2; 0.20.1 (`f12e591`, 2026-12-07) was
never published on its own ([#165](https://github.com/logos-co/logos-modules-release/pull/165)). Read from
the source and its commit messages, not run:

- A pass asks the allocator for every registry before it waits for funds on any, so a relay
  registration waiting for funds no longer holds up the Mix one
  ([0.20.2's ensure.rs L299-L335](https://github.com/logos-co/logos-rln-module/blob/e26e189f7df4c5839c7575087d1b131c46f7df5c/rust-lib/src/ensure.rs#L299-L335)).
  0.20.3 replaced this pass with a machine per registry (below).
- A record marked failed that turns out `active` or `grace_period` on chain is adopted before
  asking the allocator or paying, and a retry reuses a never-active commitment, so an allocator
  that already registered it answers granted
  ([L1118-L1175](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/ensure.rs#L1118-L1175),
  [register.rs L511-L529](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/register.rs#L511-L529)).
- An allocator request may take 510 s (was 340 s). An unconfirmed allocation stays pending for the
  poller, and a timeout counts as a miss (`fallback_code` `timeout`) that the 60 s retry asks again
  ([provider.rs L254](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/provider.rs#L254),
  [ensure.rs L569-L604](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/ensure.rs#L569-L604)). Transient failures (a sequencer send
  error, an unreadable `get_registry_bounds`) are retried instead of ending in `refused`, and a
  funded registration whose send reply is ambiguous stays pending for the poller instead of
  failing.

**What 0.20.3 changed.** Audit and reliability fixes, published 2026-12-15
([#177](https://github.com/logos-co/logos-modules-release/pull/177)). Read from the source and its
commit messages, not run:

- `start` and `stop` check the caller, as above. Anyone else gets a `permanent` error, `caller '…'
  is not allowed to call start` ([lib.rs L88-L118](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/lib.rs#L88-L118)).
- `epoch_size_sec` must be an integer from 1 to 86 400 and `max_epoch_gap` from 1 to 128, at the top
  level and per registry. A bad value fails `start`; before, a bad `max_epoch_gap` or per-registry
  value fell back to the default. `start` also refuses a new `epoch_size_sec` for a registry whose
  live membership has already proved at another size
  ([lib.rs L297-L314](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/lib.rs#L297-L314),
  [keystore-format.md L96-L106](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/docs/keystore-format.md#L96-L106)).
- Each registry is provisioned by its own state machine. Asking the allocator, waiting for
  confirmation and waiting for funds on one registry no longer holds up another
  ([ensure.rs L958-L1056](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/ensure.rs#L958-L1056)). An unreadable
  `get_registry_bounds` is retried after 1 s, backing off to 30 s
  ([L790-L851](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/ensure.rs#L790-L851)); one that cannot succeed fails before a
  credential is minted ([register.rs L575-L592](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/register.rs#L575-L592)). An
  allocator reply that is unconfirmed now expires 300 s after it arrives, not up to 810 s after the
  request ([register.rs L264-L272](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/register.rs#L264-L272)).
  `get_membership_state` reads the registry before it hides an allocator failure behind a running
  pass, so a grant that lands late reads `active`
  ([membership_api.rs L60-L80](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/membership_api.rs#L60-L80)).
- A cap on paying ([step 3](#how-a-node-gets-an-rln-membership)). `register_membership` and
  `ensure_membership` still answer any caller, so the cap is what bounds another module's spending;
  upstream defers limiting paid registration to 0.5
  ([commit](https://github.com/logos-co/logos-rln-module/commit/14d4b3283395ff88a569f1f66c24e2beb7c5467a)).
- The first unlock of a new keystore directory sets its password, and every later unlock checks it,
  even with no credentials stored. Before, any password re-keyed a store that held none
  ([lidl L129-L139](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl#L129-L139)).
- New `release_message_id(registry_id, rln_identifier_hex, epoch, message_id) -> result` hands back
  a `message_id` that `generate_proof` reserved and the caller did not use (a cancelled send), so the
  next proof in the same epoch can take it. Current epoch only; released ids are kept in memory, so
  a restart never reissues one ([lidl L416-L428](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl#L416-L428)).
  `generate_proof` replies also carry `reservation: {registry_id, rln_identifier, membership_hash,
  epoch, message_id}`, which the contract does not describe
  ([proof_api.rs L135-L144](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/proof_api.rs#L135-L144)).

## chat_module and chat_ui

chat_module 0.4.1 (`164f510`, 2026-12-10) is 0.4.0's code rebuilt against delivery v0.4.1, plus a
Store doc-test ([#125](https://github.com/logos-co/logos-chat-module/pull/125)).

Contract: [`rust-lib/chat_module.lidl`](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/chat_module.lidl).

| flow | call(s) |
|---|---|
| init | `init(config: ChatConfig{ ?delivery_preset (default "logos.test"), ?log_level }) -> result`. Returns before the network is up; readiness = event `delivery_state_changed` reaching `"online"`. Subscribe to events **before** `init`. Re-`init` while initialised is a no-op, except after a delivery that failed before its node started, which it bootstraps again; `shutdown()` first to reconfigure. Fails when the host assigned no persistence path or the contact registry is unreachable ([lidl L106-L156](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/chat_module.lidl#L106-L156)) |
| identity | `get_address() -> tstr` (stable across restarts; share out-of-band), `get_display_name(address)`, `set_display_name(name)` (public, ≤ 64 bytes, kept in the account's log for good). `get/set_installation_name` were removed |
| create conversation | `create_conversation(peer_address) -> result` (convo_id); `create_group_conversation(name, desc)` (GroupV3); `add_group_members(convo_id, [peer_address])`: one commit, applied about two minutes later, and dropped whole if another member's commit wins the epoch |
| send | `send_message(convo_id, content: tstr) -> result`: success = handed to delivery, not delivered. `message_delivered` follows once another member received it (GroupV3 only) |
| read | `list_conversations() -> [Conversation]` (`protocol`, `peer`, `preview`, `history_only`), `get_messages(convo_id) -> [Message]` (newest 500 after a restart; `delivered`), `list_group_members` (`pending`), `get_debug_data`, `status() -> Status` |
| local mgmt | `set_conversation_nickname`, `delete_conversation`, `get_log_path`, `health` |

Events ([lidl L257-L294](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/chat_module.lidl#L257-L294)):
`message_received(convo_id, content, timestamp_ms, sender)`, `message_sent(convo_id, content,
timestamp_ms, message_id)`, `message_delivered(convo_id, message_id)`,
`conversation_created(convo_id, is_outgoing, peer_label, kind, name, desc)`,
`conversation_updated(convo_id)`, `members_changed(convo_id)`, `conversation_deleted(convo_id)`,
`delivery_state_changed(delivery_state: initialising|online|offline|error|stopped, detail,
delivery_adopted)`, `display_name_changed(address, display_name)`.

How chat drives delivery ([actions.rs L385-L510](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L385-L510)):
`createNode({"mode":"Core","preset":<p>,"messagingOverrides":{"logLevel":"ERROR"}})`, or the
JSON object in the file `LOGOS_CHAT_DELIVERY_CONFIG_PATH` names. If refused, it probes
`getNodeInfo("Version")`; an answer means a node exists, which it **adopts** unless this process
created it (`delivery_adopted=true`, keeps that node's preset), then `start()`. Since 0.4.0 it
reports `online` on delivery's `nodeStarted(success=true)`, not on `start()` acceptance
([L1003-L1018](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L1003-L1018)),
and `offline` while delivery reports `Disconnected`. It never stops the node. It subscribes
`messageReceived`, `nodeStarted`, `messagePropagated`, `messageError` and
`connectionStateChanged` before starting
([L210-L240](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L210-L240)).
Sends go out with `send_async`; the returned message hash is matched against
`messagePropagated`/`messageError` to report each send
([delivery.rs L247-L289](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/delivery.rs#L247-L289)).
Missed messages are fetched by hash with `getNodeInfo("StoreNodes")` and then `storeQuery`
([L305-L360](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/delivery.rs#L305-L360));
`StoreNodes` is not among the info ids delivery documents (**unverified**).

**No Mix setting.** `ChatConfig` has only `delivery_preset` and `log_level`, and chat_ui exposes
neither an anonymity level nor a config file. Chat's built-in config sets no `anonymityLevel`,
so on `logos.test` and `logos.dev` the library default `Preferred` applies: chat's node mounts
Mix (on `logos.test` with a Mix membership too) and routes sends through Mix when a path is
usable, falling back to direct otherwise. Only a `LOGOS_CHAT_DELIVERY_CONFIG_PATH` file can choose `Required` or `None`.

**Account, keys and registry.** The first `init` creates an account and stores its key seed in
`chat.db` (SQLCipher, WAL) in the instance persistence path. The database key is derived from the
path itself, so the file, account key included, is **obfuscated, not encrypted**: whoever can read
the instance directory can run as the account
([persistence.rs L1-L22](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/persistence.rs#L1-L22),
[actions.rs L105-L108](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L105-L108)).
Every `init` reads the account's log from the contact registry and publishes an update endorsing
a new installation key and revoking the earlier ones; a registry it cannot read or write fails
`init` ([L301-L346](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L301-L346)).
The registry is `https://devnet.chat-kc.logos.co` unless `LOGOS_CHAT_CONTACT_REGISTRY_URL` names
another ([L31-L43](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L31-L43)).
The contract says the log has room for about 2,380 inits, fewer for each display name set, and
that `init` fails once it is full; that limit is enforced outside this repo (**unverified**).
libchat's identity and MLS state stay **in memory** (`LIBCHAT_PERSISTENCE_ENABLED = false`,
[module.rs L44-L52](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/module.rs#L44-L52)),
so a conversation from an earlier session reads back as history only (`history_only`): it can be
labelled or deleted, but not sent into or invited to until a member invites this installation
back.

`chat_ui` calls only `chat_module`: `init` with preset `logos.test`, or the one in
`LOGOS_CHAT_DELIVERY_PRESET` ([ChatBackend.cpp L28-L40](https://github.com/logos-co/logos-chat-ui/blob/0399b0d26ccc4f1d383df9b721284a30ca007c02/src/ChatBackend.cpp#L28-L40),
[L259-L276](https://github.com/logos-co/logos-chat-ui/blob/0399b0d26ccc4f1d383df9b721284a30ca007c02/src/ChatBackend.cpp#L259-L276)).
Its `delivery_module` dependency appears to exist only so the host installs and loads it.
Since 0.4.1 its backend runs as the core module `chat_ui_backend`
([metadata.json L10](https://github.com/logos-co/logos-chat-ui/blob/0399b0d26ccc4f1d383df9b721284a30ca007c02/metadata.json#L10),
[#84](https://github.com/logos-co/logos-chat-ui/pull/84)) instead of in `ui-host`, so it needs Basecamp 0.4.0 or later, and only its own
view and `intents_module` may call it. The view also lays out down to a phone's width.

## delivery_demo

Reference C++ consumer; read it before writing a delivery client. `onContextReady` wires events,
then *reads* node and RLN state, because the node may already exist
([DeliveryDemoBackend.cpp L23-L41](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/src/DeliveryDemoBackend.cpp#L23-L41));
event handlers with queued hops ([L43-L188](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/src/DeliveryDemoBackend.cpp#L43-L188));
`createNode` + `start` ([L310-L381](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/src/DeliveryDemoBackend.cpp#L310-L381));
`send` with raw `QByteArray`, returning the message hash ([L459-L472](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/src/DeliveryDemoBackend.cpp#L459-L472)).
It polls `rln_module.get_epoch_quota` (2 s) and `get_membership_state` (10 s, and on
`membership_state_changed`) using the scope read back from `delivery_module.rlnState()`
([L190-L308](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/src/DeliveryDemoBackend.cpp#L190-L308)),
which is why it lists `rln_module` as a dependency of its own. Its createNode always sends the
`anonymityLevel` picked in the UI. Its README matches delivery 0.4.x, except that it says a node
without an active membership "fails at `start`"
([README L90-L96](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/README.md#L90-L96));
delivery's rln.md says such a node starts and only its sends fail. It also points at an "RLN
membership UI" that is not in the catalog, and still says the demo is pinned to delivery v0.4.0
([README L9](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/README.md#L9)), where its flake pins
v0.4.1. Since 0.4.1 its backend runs as the core module `delivery_demo_backend`
([metadata.json L10](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/metadata.json#L10),
[#47](https://github.com/logos-co/logos-delivery-demo/pull/47)), so it needs Basecamp 0.4.0 or later.

## libp2p_module

Standalone nim-libp2p node, one per host, created with defaults at load. Config via env
`LIBP2P_MODULE_CONFIG` (inline JSON or path) or `createNode(configJson)` before `start`; schema
in [metadata.json L18-L58](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/metadata.json#L18-L58)
(`addrs`, `bootstrapNodes`, `transport` tcp|quic, `privKey`, `mountGossipsub`, `mountKad`,
`mountServiceDiscovery`, NAT/relay flags, gossipsub queue/size limits). API groups
([plugin.h L180-L255](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/src/plugin.h#L180-L255)):
peers (`connectPeer`, `connectedPeers`, `pingPeer`), streams, a JSON custom-protocol bridge
(`mountProtocol`, `protocolRequest{peerId,proto,requestB64,…}` → `{responseB64}`,
`protocolAcceptStream` polling: [README L148-L194](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/README.md#L148-L194)),
gossipsub (`gossipsubPublish(topic, data)`, `gossipsubSubscribe`, `gossipsubNextMessage(topic,
timeoutMs)` polling), kad DHT, service discovery (`disco*`), peerstore. **Since 1.1.1** `start`
returns once the node listens and the Kademlia bootstrap continues in the background; call
`kadWaitBootstrap(timeoutMs)` to wait for it (a timeout fails the call and leaves the bootstrap
running; `timeoutMs` ≤ 0 means the default 10 s)
([README L132-L137](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/README.md#L132-L137)).
Push events `gossipsubMessage {topic,data}` and `protocolStream {streamId,proto,peerId}` are
emitted but still **not declared in the LIDL**, so typed clients get no `on_*` accessor (use
generic `on(name)`). `delivery_module` with `pluginKadDiscovery` (its default outside Windows since
0.4.2) configures and shares this same node, with gossipsub off unless `LIBP2P_MODULE_CONFIG` turns it on. `accounts_ui` (platform
stack) also depends on this module.

## RLN modules

### rln_module

Contract ([rln_module.lidl](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl)):
every call is scoped by `(registry_id CAIP-10, rln_identifier_hex)`. Two reply dialects: `result`
methods (`start`, `stop`, `generate_proof[_prehashed]`, `validate_proof[_prehashed]`,
`get_epoch_quota`, `release_message_id`, `get_registry_parameters`) vs `tstr` JSON methods with in-band
`{"error":{class,kind,message}}`; switch on `class` ∈ `not_ready|transient|budget_exhausted|permanent`
([lidl L14-L41](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/rln_module.lidl#L14-L41)).
Key methods: `start(config_json{epoch_size_sec REQUIRED, max_epoch_gap?, rate_limit?, provision?,
allocator?, registries?})` (idempotent; each call sets only the registries it names; since 0.20.3
only `delivery_module`, `rln_module` and the host anchor may call it or `stop`),
`register_membership(registry_id, rln_identifier_hex, options_json)`,
`ensure_membership(registry_id, options_json)` (registry-wide provisioning for a `ui_qml` caller),
`get_membership_state`, `get_epoch_quota(…, timestamp) → {epoch_index, rate_limit, remaining}`,
`generate_proof`, `validate_proof`, and the `_prehashed` variants that take
`hash_to_field_le(signal)` instead of the payload, `release_message_id` (since 0.20.3, for a
reserved `message_id` a send did not use; [above](#how-a-node-gets-an-rln-membership)); event
`membership_state_changed(registry_id, rln_identifier, membership_hash, state, previous)`. Its
README's spec table calls the registration method `register`; the contract's name is
`register_membership`.
The keystore lives in the instance persistence path (`rln_sealed.json`, `rln_allocations.json`,
`rln_cache.json`), auto-unlocked via `rln_autounlock.secret` by default
(`LOGOS_RLN_DISABLE_AUTO_UNLOCK=1` opts out, making the operator supply the password); one process
per keystore; move it, never copy it, or the allocation counters fork and the identity secret can
leak ([README L143-L199](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/README.md#L143-L199)).
`validate_proof` answers from a locally refreshed valid-root window; a cold window answers
`not_ready` rather than a false reject.

### rln_lez_module

`wallet_status() → {payer, payer_public_key, ready, state: pending|ready|failed, network, detail}`
(fund that `payer`), `use_network(reference)`, `get_native_balance`, `register_member`,
`get_membership`, `get_registry_bounds` (rate range and `price_per_unit`), `check_registry`
(`ok|not_deployed|wrong_generation|…`), `get_fee_state`, root and Merkle-proof reads
([rln_lez_module.lidl](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/rln_lez_module.lidl)).
The wallet is its own, in-process (LEZ `core_ffi`), in `<instance persistence path>/wallet-home`
unless `LEE_WALLET_HOME_DIR` names one; `LEZ_RLN_SEQUENCER`, `LEZ_RLN_NETWORK`, `LEZ_RLN_PAYER` and
`LEZ_RLN_PAYER_KEY` configure it. A home is tied to the network it was bound to and to the LEZ
release that wrote it: a mismatch fails bring-up and is not retried
([README L38-L67](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/README.md#L38-L67)).
Its README still describes `claim_tokens`/`get_token_balance`, which the contract does not
declare.

6.3.2 adds checks from the same audit. Its contract says "since 6.3.1" for them, but 6.3.1
(`18d66a6`) has none; read from the source, not run
([lidl L71-L81](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/rln_lez_module.lidl#L71-L81)):

- `register_member` answers only `rln_module`, `membership_allocation_module` and the host anchor
  (`unauthorized_caller` otherwise), and pays only from the module's own payer: a non-empty
  `payer_account_id` that is another account gets `unauthorized_payer`. `use_network` answers only
  `rln_module` and the host anchor ([lib.rs L465-L501](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/src/lib.rs#L465-L501)).
- Chain-facing methods check that the config account is the config PDA its registration program
  derives, and, for a registry in the network table, that its registration program, Merkle program
  and tree id match the table. A home bound from the table refuses configs the table does not list.
  `check_registry` reports these as `unexpected_layout` and `network_conflict`
  ([lidl L229-L242](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/rln_lez_module.lidl#L229-L242)).
- `LEZ_RLN_ALLOWED_PROGRAMS` (comma-separated registration program ids, each optionally
  `:<merkle program id>`) restricts the programs further; set but empty or malformed, it refuses
  everything ([lib.rs L319-L393](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/src/lib.rs#L319-L393)). `LEZ_RLN_MAX_SESSION_REGISTRATIONS`
  caps the registrations one process submits; unset, there is no cap
  ([L503-L541](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/src/lib.rs#L503-L541)).
- A home bound from the table whose sequencer the table has since moved is rewritten to the new
  address at bring-up instead of failing; a home whose network left the table fails at once
  ([wallet.rs L698-L733](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/src/wallet.rs#L698-L733)).

### membership_allocation_client_module

`request(args_json)`, `discover(args_json)`, `peer_id()`. It asks allocators advertising a
(registry, auth type) pair through libp2p service discovery, then any configured
`allocatorPeerId`/`allocatorMultiaddr`. The auth payload is given raw or produced by an
`authProvider` module implementing the `auth_vector` producer contract. It runs its own linked
nim-libp2p node (the revision libp2p_module v1.1.1 builds from): listens on 127.0.0.1 only, runs
service discovery as a client, publishes no record, never calls `libp2p_module` and ignores
`LIBP2P_MODULE_CONFIG`. Its key is `allocation_node.key` (0600) in the module's persistence
directory, which gives a stable peer id; treat it as a secret
([README L9-L45](https://github.com/logos-co/logos-membership-allocation-client-module/blob/a03a55c0cf3a23824f6b067ed16d500ea9711889/README.md#L9-L45)).
Since 0.3.4 a request whose reply fails to arrive after it was written is `unconfirmed` (`reason`
`timeout` or `read_failed`), since the membership may still land, and the client waits 350 s for an
allocator's answer ([lib.rs L32-L43](https://github.com/logos-co/logos-membership-allocation-client-module/blob/a03a55c0cf3a23824f6b067ed16d500ea9711889/rust-lib/src/lib.rs#L32-L43),
[client lib.rs L7](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/client/src/lib.rs#L7)).
Since 0.3.5 its calls to an `authProvider` carry its own name, where 0.3.4 announced `core`, which a
callee reads as the host ([lib.rs L104-L107](https://github.com/logos-co/logos-membership-allocation-client-module/blob/a03a55c0cf3a23824f6b067ed16d500ea9711889/rust-lib/src/lib.rs#L104-L107),
[logos-rust-sdk README L188-L191](https://github.com/logos-co/logos-rust-sdk/blob/102f86779b010f5bc2e845cf91bb3583e87dcc0c/README.md#L188-L191)).
The allocator side is the next module.

### membership_allocation_module

The allocator, in the catalog since 2026-12-08 (0.1.0; 0.1.3 since 2026-12-15). A host that runs it registers RLN
memberships on chain for nodes that ask, and pays for them. Its one method is `serve(args_json)`:

- **What it does.** It mounts `/logos/paymaster/rln-membership/1.0.0` on the host's shared
  `libp2p_module` node, advertises the (registry, auth type) pairs it serves, checks each request and
  registers the commitment through `rln_lez_module.register_member`, one registration at a time
  ([README](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/README.md#L9-L20)). Since 0.1.1 it reads up to 32 requests at once, so a repeat
  or a refusal is answered while a registration runs
  ([engine.rs L385-L432](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L385-L432),
  [L697-L701](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L697-L701)). Since 0.1.3 at most `maxQueueDepth`
  requests (default 4) wait to register; one more is answered `not_submitted` at once and its
  credential is not spent ([engine.rs L643-L649](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L643-L649),
  [L687-L695](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L687-L695)).
- **Before `serve`.** Create and start the `libp2p_module` node yourself, with Kademlia and service
  discovery mounted and the `logos.test` bootstrap nodes set. A node without discovery serves
  unadvertised and says so in `advertiseError`. The upstream walkthrough is
  [logos-docs#659](https://github.com/logos-co/logos-docs/issues/659) (open, not run here).
- **Arguments.** `config` (the default registry's account, required), `registries` (more of them, each
  with an optional `maxRateLimit`), `maxRateLimit` (default 100), `authVerifiers`,
  `consumedNullifiersPath`, `confirmBudgetSec` (default 150), `maxQueueDepth` (default 4, 1–32, since
  0.1.3), `advertise`, `advertiseAddrs`. The reply is `{mounted, registries, advertised, …}` or `{error}`
  ([lib.rs L8-L34](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/lib.rs#L8-L34), [engine.rs L263-L272](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L263-L272)). A requested rate is cut to the registry's cap;
  with no rate requested it is 100 or the cap, whichever is lower
  ([server.rs L167-L179](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/server.rs#L167-L179)). The `logos.test` relay preset asks
  for 600, so serve that registry with `maxRateLimit: 600` or nodes get less than they asked for.
- **Who may ask.** It verifies twelve auth types itself (`eth`, `lez`, `logos`, `keycard` and `peer`
  schemes with `allowlist`, `any`, `attestation` or `pow-claim`), or hands a type to a verifier module.
  **With no `authVerifiers` it is open to everyone.** Delivery nodes ask with `peer-any`, which grants one
  membership per peer id and registry. Peer ids are free, so `peer-any` limits nothing in practice.
- **Who pays.** Always `rln_lez_module`'s own payer, the account `wallet_status` reports
  ([server.rs L281-L301](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/server.rs#L281-L301)). On a host that also runs Delivery, that is
  the same wallet Delivery's own funded registration spends from. Since `rln_lez_module` 6.3.2 no
  other payer can be named.
- **State.** Spent credentials are kept in memory unless `consumedNullifiersPath` names a file, so without
  one a restart lets every peer claim again
  ([nullifiers.rs](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/nullifiers.rs#L9-L20)). `serve` is not remembered across
  restarts. Since 0.1.1 a spent credential is tied to the commitment it paid for: asking again for the
  same commitment is answered granted once it is on chain, and for another one refused
  (`credential_used`) ([server.rs L185-L190](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/server.rs#L185-L190),
  [engine.rs L606-L636](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L606-L636)). A registration whose
  outcome is unknown keeps the credential spent. Since 0.1.2 a sequencer rejection that comes back
  within 15 s is retried twice (after 3 s and 6 s), and releases the credential when the chain shows
  the commitment absent; a slower one is not sent again but polled until `confirmBudgetSec` runs out
  ([server.rs L293-L397](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/server.rs#L293-L397)).
- **Not gated.** Neither the module nor its engine checks who calls `serve`, and a later call replaces the
  registries, caps and auth rules of the first
  ([engine.rs L244-L351](https://github.com/logos-co/logos-membership-allocation-crates/blob/ff72bebfc42d7217a8208ceb7e0d6e753dfb3e30/crates/service/src/engine.rs#L244-L351)). Any module on the host can therefore
  turn an allowlisted allocator into an open one. Run it on a host of its own, with only the funds you
  mean to give away. Since 0.1.3 its calls carry its own name, which `rln_lez_module` 6.3.2 accepts
  for `register_member`; 0.1.2 announced `core`, as the client did
  ([lib.rs L78-L83](https://github.com/logos-co/logos-membership-allocation-module/blob/0865ba56520e56b6139c3dd82632d243bbad9d06/rust-lib/src/lib.rs#L78-L83)). The new checks in `rln_module` and
  `rln_lez_module` admit the host anchor, and a module that announces `core` is read as the host
  ([logos-rust-sdk README L188-L191](https://github.com/logos-co/logos-rust-sdk/blob/102f86779b010f5bc2e845cf91bb3583e87dcc0c/README.md#L188-L191)), so they stop a module that gives its own
  name, not one that claims the host's. Upstream defers narrowing host access to 0.5
  ([commit](https://github.com/logos-co/logos-rln-lez-module/commit/591375a25be4b3a9742a6623cddd1f6c76621aa5)).
  Read from the source, not run.

### Superseded: liblogos_rln_module + liblogos_lez_rln_module

Both are still in the catalog (logos-rln-modules `d9f8b3d`, published 2026-10-14), but the release repo
dropped their source on 2026-12-03
([#156](https://github.com/logos-co/logos-modules-release/pull/156)), so expect no new versions. Nothing in
this release uses them: no module depends on `liblogos_rln_module`, and only
`liblogos_rln_module` depends on `liblogos_lez_rln_module` (registry `requiredBy`). Delivery 0.4.x
calls `rln_module` by name, so the old pair does nothing for a delivery node. Their built-in
`testnet` is the LEZ v0.3 zone (deployment `testnet-v03-z3`,
[networks.json L20-L32](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-lez-rln-module/rust-lib/networks.json#L20-L32)),
whose registries `logos.test` no longer uses, so memberships made through them have nothing to
migrate to. The contract surface is the same as `rln_module`'s minus `ensure_membership` and the
`_prehashed` proof methods. Uninstall them unless something outside this catalog calls them.

## Using delivery_module from another module

1. **Declare the dependency.** `metadata.json`: `"dependencies": ["delivery_module"]`, or
   `[{ "name": "delivery_module", "version": ">=0.4.0" }]` as chat does. Pin `>=0.4.0` if you read
   `send`'s value or the send-outcome events, whose shapes changed. The host must also have
   `rln_module`, `rln_lez_module` and `membership_allocation_client_module` installed, or
   `delivery_module` does not load; you need not list them unless you call `rln_module` yourself
   (delivery_demo does). Optional dependencies that are *installed* are loaded with their dependent
   (measured on Basecamp 0.3.2 / logosctl 0.3.0: after `package install libp2p_module`,
   `module load delivery_module` printed "Dependencies loaded: libp2p_module",
   [#6](https://github.com/corpetty/logos-module-atlas/issues/6)); uninstalled ones are skipped.
   Since 0.4.2 that matters: outside Windows a `logos.test` or `logos.dev` node fails `start`
   without `libp2p_module` unless its config sets `pluginKadDiscovery: false`
   ([above](#configuration--presets)). Basecamp's install dialog offers optional dependencies,
   transitive ones included, ticked by default; `logosctl package install` does not install them
   ([platform.md](platform.md)).
2. **Get the contract.** The builder resolves a declared dependency's contract only from a flake
   input with the **same name** (`delivery_module = { url = "github:logos-co/logos-delivery-module/v0.4.2"; inputs.logos-module-builder.follows = …; }`,
   plus `rln_module.follows = "delivery_module/rln_module";` if you call RLN:
   [demo flake L13-L27](https://github.com/logos-co/logos-delivery-demo/blob/1c5099f2c80198127898950af9324e948d357dd4/flake.nix#L13-L27)),
   or map it via `flakeInputs = { delivery_module = <input>; }` (chat). The `v0.4.0` tag moved
   from `1e1fb56` to `acfe102`, so a lock on it taken before 2026-12-01 holds the withdrawn build;
   `v0.4.1` (`087f04a`) and `v0.4.2` (`c35b100`) have the December code. Pin the commit. Keep emitter and consumer on the same `logos-module-builder` (binary event payload
   wire form). A cdylib module can instead pin a contract file with
   `"dependency_overrides": { "<dep>": { "file": "…lidl" } }` (as `rln_module` does for its two
   dependencies). Exact contract: `nix build github:logos-co/logos-delivery-module/<commit>#lidl`.
3. **Subscribe first.** Register `messageReceived`, `connectionStateChanged`, `nodeStarted`
   (and `messagePropagated`/`messageSent`/`messageError` if you track sends) before calling
   `createNode`/`start`; transition events are not replayed.
   - C++: `LogosModules m(api); m.delivery_module.on("messageReceived", [](const QVariantList& d){ /* d[0]=hash d[1]=topic d[2]=QByteArray payload d[3]=source d[4]=ts */ });`
   - Rust (generated client): `modules().delivery_module.on_message_received()` → `EventSubscription`;
     decode with `DeliveryModuleClient::decode_message_received(&evt)` (`message_hash`,
     `content_topic`, `payload`, `source`); `on_message_propagated()`, `on_message_error()` for
     sends. Calls: `create_node_async`, `start_async`, `subscribe_async`,
     `send_async(&topic, &bytes, cb)` (value = message hash), `get_node_info_async`. The client's
     `Ok` only means the call arrived; unwrap the `{success,value,error}` envelope yourself
     ([delivery.rs L36-L60](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/delivery.rs#L36-L60)).
   - Nim (`logos-nim-sdk`): not covered by any source read here (unverified); generate from the same LIDL.
4. **Adopt-or-create the node.** `createNode(layered cfg)`; on failure probe
   `getNodeInfo("Version")` (or `"IsRunning"`): success means the node exists and someone else's
   preset wins. On `logos.test` or `logos.dev` with Mix on (the default), wait for `rlnState`
   `Ready` (or `rlnStateChanged`) before `start()`, or set `anonymityLevel: "None"` to leave Mix off.
   If you cannot count on `libp2p_module` being installed, set `pluginKadDiscovery: false` too.
   Then wait for `nodeStarted(success=true)` or read `getNodeInfo("IsRunning")`/`getConnectionStatus()`.
   Do not call `stop()` on a node you share.
5. **Subscribe your topics after start**, publish with `send(topic, bytes)`, and keep a map
   `messageHash → your message` for `messagePropagated`/`messageSent`/`messageError`. An error
   result from `send` means the node refused it outright: retry it yourself, since delivery won't.
6. **Receive defensively:** filter `contentTopic` by your prefix, dedupe on `messageHash` (bounded
   LRU like chat's 10 000), expect `source:"history"` replays after restarts.
7. **Threading:** events arrive on the SDK dispatch thread and calls are `DirectConnection`;
   never make a synchronous delivery call from inside an event handler. Hop to your own thread
   (`QMetaObject::invokeMethod(…, Qt::QueuedConnection)` in C++, a channel/worker in Rust), and
   prefer async calls for `send` (chat: sync `send` blocks the dispatch thread).
8. **Budget:** on `logos.test` every module on the node shares one relay membership. The preset
   asks 600 messages per 600 s epoch, an allocator may grant less, and `get_membership_state`'s
   `rate_limit` says what was granted. A chatty module starves chat and vice versa, and sends over
   the limit are refused, not queued.

## Gotchas & open questions

- `createNode` is first-caller-wins for the whole host; `chat_module` defaults to `logos.test`,
  so whatever loads first decides the network for Muster too. `Status.delivery_adopted` /
  `delivery_adopted` events tell you chat joined someone else's node.
- **One version number, two builds.** `delivery_module` 0.4.0 was published 2026-10-14 from
  `1e1fb56`, withdrawn (delivery #167; the catalog fell back to its 0.3.3 release), and
  republished 2026-12-01 from `acfe102` with a different `send`/event API, a required RLN chain
  and new registries. 0.4.1 (`087f04a`, 2026-12-10) and 0.4.2 (`c35b100`, 2026-12-14) carry the
  December code under higher numbers, so a host that installed the October build has a newer version
  to upgrade to. `getAvailableNodeInfoIDs` listing `MyPeerId` instead of `PeerId` points to
  the October build.
- **Version ranges do not catch the API break.** A consumer built against 0.3.x that declares
  `delivery_module >=0.3.0` (as the catalog's earlier chat_module and chat_ui versions do) accepts
  0.4.x, and breaks if it reads `send`'s value or subscribes to `messageQueued` or the old
  `requestId`-keyed outcome events. chat_module 0.4.1 and chat_ui 0.4.1 lock delivery v0.4.1, whose
  contract 0.4.2 keeps, so the current set matches.
- **The RLN chain is required everywhere.** A host with only delivery and chat installed fails to
  load `delivery_module` since 0.4.0, even on `logos.dev`. delivery's run-node.md still says a
  `logos.dev` node needs no RLN modules (L339-L340), still installs delivery 0.3.3 with the old
  pair for the Docker and prebuilt paths (L13-L17, L93-L99), and says the catalog does not carry
  `rln_module` yet (L216-L223); chat's README calls `rln_module` optional. All stale.
- **Every `logos.test` membership from before this release is void** (new relay and Mix
  registries on the LEZ v0.4.1 zone; the old wallet home does not carry over). A node that was
  sending starts but cannot send until an allocator grants it a membership or it funds a new payer.
- **RLN validation is off on `logos.test`** (`enableValidation = false`, so the module injects
  `rln-disable-validation`): nodes attach proofs but do not check incoming ones. The rate limit
  binds only senders that run this stack unmodified; relays do not drop over-limit or proof-less
  traffic on RLN grounds (inferred from the preset, unverified at runtime).
- **An RLN epoch size cannot change under a live membership** (since `rln_module` 0.20.3). A
  `LOGOS_DELIVERY_RLN_PRESETS` file that gives a registry another `epoch-size-sec` once the node's
  membership there has made a proof makes `rln_module.start` fail, and `rlnState` goes `Failed`.
  Wait for that membership to expire, or move the keystore aside
  ([keystore-format.md L96-L106](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/docs/keystore-format.md#L96-L106)). Read from the source, not run.
- **Chat may lose a start race to RLN (unverified).** Chat creates a node with Mix on (library
  default `Preferred`) and calls `start()` right after `createNode`, without waiting for
  `rlnState` `Ready`, which rln.md says a Mix node needs. If `start` fails, chat goes `error`
  until a second `init` retries.
- **Chat and delivery_demo need `libp2p_module` since delivery 0.4.2.** Neither sets
  `pluginKadDiscovery`, so outside Windows their `logos.test` or `logos.dev` node runs Kademlia on
  `libp2p_module`, and without it `start` fails (chat then reports `error`). Neither lists
  `libp2p_module`; only delivery's optional dependency brings it in. Read from the source, not run.
- Chat has no RLN handling: `rlnState` `Failed`, a missing membership or a refused over-budget
  send surfaces only as a send that never reports delivered (unverified).
- Chat's account key and history are only obfuscated on disk, `init` hard-depends on a devnet
  HTTPS service (`devnet.chat-kc.logos.co`), and the per-account installation log caps the
  number of restarts (about 2,380, unverified).
- Config keys at top level silently switch to the flat parser (port collisions between
  instances).
- **No Windows.** `libp2p_module`, `rln_lez_module` and `membership_allocation_client_module` have
  no Windows build, so neither delivery, chat nor the RLN chain can run there, although
  `delivery_module` (since 0.4.1), `chat_module`, `chat_ui`, `delivery_demo`, `rln_module` and
  `membership_allocation_module` publish Windows packages.
- `delivery_module` with `pluginKadDiscovery`, its default outside Windows since 0.4.2, turns
  gossipsub off on the shared libp2p node unless
  `LIBP2P_MODULE_CONFIG` sets `mountGossipsub`, so a module that relies on libp2p gossipsub on the
  same host must set it there.
- `libp2p_module` gossipsub events serialise the payload as a JSON string; a non-UTF-8 payload
  appears to throw in `dump()` and be dropped before it is queued or emitted
  ([callbacks.cpp L175-L196](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/src/callbacks.cpp#L175-L196)),
  unverified; base64 your data.
- Open: no host-owned delivery lifecycle yet (chat TODO,
  [actions.rs L440-L444](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L440-L444));
  whether `start()` on an already-started node is harmless is unverified (chat calls it when
  adopting).

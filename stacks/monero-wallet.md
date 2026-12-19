# Monero wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`, 2026-12-11), catalog index 2026-12-19 (2026-12-19T10:20Z); monero_node_module 0.2.1 (`559c917`), monero_wallet_backend 0.2.1 (`96916f1`), monero_wallet_cli 0.2.1 (`2552c9a`), monero_wallet_core_module 0.2.2 (`77e558a`), monero_wallet_ui 0.2.1 (`f7ed5df`), monerod_module 0.2.2 (`5646de2`), monerod_ui 0.2.1 (`f7db5f7`).

Seven catalog packages, none bundled in Basecamp 0.4.2, all signed with Logos's current key:
`monero_wallet_core_module` and `monerod_module` at `0.2.2` (2026-12-18), the other five at `0.2.1`
(2026-12-14). 0.2.0, unsigned, was 2026-11-28; 0.1.1 was 2026-10-07.

What 0.2.2 changed from 0.2.1: only the bundled Monero, v0.18.5.4 → v0.18.5.5, in the core and
`monerod_module` (logos-monero-nix [#6](https://github.com/logos-co/logos-monero-nix/pull/6); the
version bump is in each `metadata.json`, nothing else). Monero's
[v0.18.5.5](https://github.com/monero-project/monero/releases/tag/v0.18.5.5) is a bug-fix release:
daemon peer handling, a race when sending over TLS, and a wallet fix for some offline-signed
transactions. The ranges stay `~0.2.1`, so the 0.2.1 wallet app, backend and node module load it.

What 0.2.1 changed from 0.2.0:

- **Both apps run their backend as a core module** (`"backend": "module"`):
  `monero_wallet_ui_backend` and `monerod_ui_backend`, which only the app's own view and
  `intents_module` may call. They ask for and answer intents only through `intents_module`; the
  views answer none (§6). `monero_wallet_backend`'s custodian and approver now default to
  `monero_wallet_ui_backend`, and the view `monero_wallet_ui` is refused like any other caller (§4).
- **Two new wallet intents:** `monero.wallet.send` fills the Send tab for the person to review,
  and `monero.wallet.review_send` puts a send another module prepared on the wallet's review
  sheet (§6).
- **Sends record who prepared them.** `send_status` and `list_sends` report `requester`, and
  `cancel_send` is now the requester's or an approver's, not any named module's.
- **Forgetting a wallet:** the backend's `forget_wallet(name)` (custodian) deletes a closed
  wallet's files through the core's new `deleteWallet(name)` (ungated, §4).
- Ranges: the wallet app takes the backend and core at `~0.2.1`, and the backend the core at
  `~0.2.1`; every other range stays `~0.2.0`. The CLI and `monerod_module` change only their
  version number, so the release could be signed; the node module also reads `monerod_module`'s
  replies as builder 0.4.0's generated client returns them, and refreshes crates for RustSec
  advisories. The two apps, the backend and the node module build with logos-module-builder 0.4.0
  (`c1572d8`), the core and the CLI with `a99b32a`, `monerod_module` with `de169fd`.

What 0.2.0 changed from 0.1.1:

- **"Use Tor for"** (`all`, `identifying` or `none`, per network) now decides where wallet2
  connects, over the Tor that comes with Logos (`tor_module`, Arti in-process, a new
  required dependency of the node module; see [platform.md](platform.md)). A fresh install
  defaults to `identifying`: catch up from a direct node, then everything else, sends included,
  over an onion node. Tor routes never fall back to direct (§4).
- The public defaults are now a TLS direct node plus an onion node from a second operator on
  each network, and mainnet's seeded node is re-picked by health among three operators (§7).
- **Your own node**, at an address (`own`) or in Logos (local mode), and **Sending payments**:
  through a public onion node, or through your node. `monerod_module` gained `txProxy` (on by
  default on mainnet): the node sends its own transactions to Tor peers only.
- New gates: the node module takes `set_tor_use` / `set_local_sends` only from the backend and
  `set_wallet_open` only from the core; the backend's custodian list adds the same two setters.
- Bundled Monero v0.18.5.3 → v0.18.5.4. Every `metadata.json` range became `~0.2.0`.

Unchanged since 0.1.1: keys stay in wallet2 inside the core (no Monero module uses
`signer_manager_module` or `keystore_module`), the send state machine, and the ungated paths
listed in §4. The source is the commits in `registry.json`:

| catalog name | repo @ pinned commit |
|---|---|
| `monero_wallet_core_module` | [logos-monero-wallet-core-module@77e558a](https://github.com/logos-co/logos-monero-wallet-core-module/tree/77e558aa2fd4bf34c86038e8a1983c755a46714d) |
| `monero_wallet_backend` | [logos-monero-wallet-backend@96916f1](https://github.com/logos-co/logos-monero-wallet-backend/tree/96916f1210685eb53d90bc380dffe19ff4bfa17f) |
| `monero_node_module` | [logos-monero-node-module@559c917](https://github.com/logos-co/logos-monero-node-module/tree/559c917b58e7021dfcccab671d81e02fe41f8548) |
| `monerod_module` | [logos-monerod-module@5646de2](https://github.com/logos-co/logos-monerod-module/tree/5646de2609d5d179aa9de0f9f12870bc16189d04) |
| `monerod_ui` | [logos-monerod-ui@f7db5f7](https://github.com/logos-co/logos-monerod-ui/tree/f7db5f72ea287e6a2cd916e875fa2c849c43e08f) |
| `monero_wallet_ui` | [logos-monero-wallet-ui@f7ed5df](https://github.com/logos-co/logos-monero-wallet-ui/tree/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2) |
| `monero_wallet_cli` | [logos-monero-wallet-cli@2552c9a](https://github.com/logos-co/logos-monero-wallet-cli/tree/2552c9a6be53c80f75917844ab701ff76f2badeb) |
| (dependency, platform stack) | `tor_module` [logos-tor-module@eeee075](https://github.com/logos-co/logos-tor-module/tree/eeee0752ca82e05fad8eb914454e98ac84fd9964) |
| (build input) | [logos-monero-nix@52b59bc](https://github.com/logos-co/logos-monero-nix/tree/52b59bc343ac3e2fbf55020254a762fc9fc343e6) (pinned by both monerod_module and the wallet core) |

## 1. Design in one paragraph

`monero_wallet_core_module` (C++) wraps monero_c, the C ABI of Monero's own `wallet2_api.h`
(Monero v0.18.5.5 with monero_c `v0.18.5.3-RC1`'s patches, built from source by
logos-monero-nix, LGPL-3.0, dynamically linked), and is the only process that holds a wallet
password, seed or key. It holds **exactly one open wallet per instance**; every long wallet2 call
(open/create/restore/close/rescan/build/commit/change password) is a **ticket** (`startJob` →
`jobStatus` → `jobResult` → `ackJob`) served by one worker thread, while reads answer directly
([README L8-L19](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/README.md#L8-L19)).
`monero_wallet_backend` (Rust) is the coordinator every surface is meant to use: wallet registry,
sync/balance poller turned into events, history normalisation, and a **build → review →
broadcast** send state machine, behind a role gate (custodian / approver)
([README](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/README.md#L3-L55)).
`monero_node_module` (Rust) owns each network's node record and its "Use Tor for" setting, and
answers `effective_node`: where wallet2 should dial and through which SOCKS port. It never runs a
node and never sends anything in the clear on a Tor route. The wallet core moves wallet2 between
the routes it is given (catch-up node → onion node), and only ever toward Tor. `monerod_module`
runs monerod in-process via `libmonerod_c`. Two surfaces sit on the backend: `monero_wallet_ui`
(GUI; its backend, the core module `monero_wallet_ui_backend`, holds both roles by default) and
`monero_wallet_cli` (headless relay for `logosctl`). The review step governs **broadcast, not
signing**: the engine signs when it builds the preview.

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `monero_wallet_core_module` | core / universal (C++) | wallet2 engine, tickets, reads, seed/view-key reveal, `deleteWallet`; follows the node module's route; sends through a public node when told | **Yes**: password (transiently), keys in wallet2, wallet files | `monero_node_module ~0.2.0` |
| `monero_wallet_backend` | core / cdylib (Rust) | registry, roles gate, poller → events, send state machine (records each send's requester), `forget_wallet`; relays "Use Tor for" and "Sending payments" for the active network | No (passwords pass through as call args, not stored) | `monero_wallet_core_module ~0.2.1`, `monero_node_module ~0.2.0` |
| `monero_node_module` | core / cdylib (Rust) | per-network node record, "Use Tor for", mainnet public-node pick, own-node routing, "Sending payments", monerod JSON-RPC client | No (but stores daemon RPC username/password in plaintext) | `tor_module ~0.2.0`; optional `monerod_module ~0.2.0` |
| `monerod_module` | core / universal (C++) | in-process monerod, per-network config, start/stop/status/log; `txProxy` sends the node's own transactions to Tor peers only | No | none (calls `tor_module` by name, undeclared) |
| `monero_wallet_ui` | ui_qml, `"backend": "module"` | the wallet GUI and its Node sheet; its backend `monero_wallet_ui_backend` is the default custodian + approver, answers `monero.wallet.unlock`, `monero.accounts.manage`, `monero.wallet.send`, `monero.wallet.review_send` and asks for `monero.node.configure`, `tor.manage`, all through `intents_module` | No (password is a SLOT arg; seed a SLOT return) | backend `~0.2.1`, core `~0.2.1`, node `~0.2.0` (its backend calls only `monero_wallet_backend` and `intents_module`); `interface_dependencies` `intents` |
| `monerod_ui` | ui_qml, `"backend": "module"` | local node manager, `txProxy` switch, Restart; provides `monero.node.configure` (handoff), answered only by its backend `monerod_ui_backend` through `intents_module` | No | `monerod_module ~0.2.0`; `interface_dependencies` `intents` |
| `monero_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; needs both roles enrolled; does not change "Use Tor for" | No (passwords via `@file`, scrubbed after use) | `monero_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. The derived `.lidl` of the three Rust modules
prints `depends []` even though `metadata.json` declares dependencies. Every dependency entry is an
object `{"name", "version"}`, and Basecamp refuses to load a module against an installed dependency
outside its range. `~0.2.0` admits `0.2.x` only, so the seven packages move together: a 0.1.x
module will not load beside a 0.2.0 dependency, and neither will a module of yours that still
declares `~0.1.0` on any of them. `~0.2.1` admits 0.2.1 and later 0.2.x, so the wallet app 0.2.1
will not load beside a 0.2.0 backend or core, nor the backend 0.2.1 beside a 0.2.0 core.
`tor_module` is catalog-only (not bundled in Basecamp 0.4.2) and comes in as the node module's
dependency. `intents_module`, which the apps' backends ask and answer through, is bundled in
Basecamp 0.4.2 (0.1.0); the `intents` interface dependency only binds its contract at build time.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["monero_wallet_ui (ui_qml)<br/>backend: monero_wallet_ui_backend"] -->|lp calls| BE["monero_wallet_backend<br/>roles, registry, send SM"]
  CLI["monero_wallet_cli (core)"] -->|lp calls| BE
  X["third-party module<br/>(e.g. muster_module)"] -->|intended path| BE
  X -.->|ungated bypass| CORE
  X -.->|"intents via intents_module: unlock, send, review_send"| WUI
  BE --> CORE["monero_wallet_core_module<br/>wallet2 via monero_c<br/>KEYS + PASSWORD"]
  BE --> NODE["monero_node_module<br/>node record + Use Tor for"]
  CORE -->|"effective_node: at open, every 60 s on Tor, at each commit<br/>set_wallet_open"| NODE
  NODE -->|"status(): SOCKS port, ready?"| TOR["tor_module (platform)<br/>Arti, SOCKS on loopback"]
  NODE -.->|"optional dep: rpcEndpoint/status/getConfig, 1.5 s budget"| MD["monerod_module<br/>libmonerod_c in-process"]
  MD -.->|"status(), status_changed (undeclared)"| TOR
  DUI["monerod_ui (ui_qml)<br/>backend: monerod_ui_backend"] --> MD
  WUI -.->|"intent via intents_module: monero.node.configure"| DUI
  WUI -.->|"intent via intents_module: tor.manage"| TUI["tor_ui"]
  CORE ==>|"identifying: catch-up, direct"| DIRECT[("public node, direct (TLS)")]
  CORE ==>|"all, or identifying once caught up: wallet2 via SOCKS"| TOR
  TOR ==> ONION[("onion node")]
  CORE ==>|"local mode: http://127.0.0.1:18081/38081/28081"| MD
  MD ==>|"--tx-proxy: its own transactions to Tor peers"| TOR
  NODE ==>|"health/get_info, on the route's node"| DIRECT
```

The wallet's own chain traffic is wallet2 → daemon directly, or wallet2 → `tor_module`'s SOCKS
port → onion node; the node module only supplies the endpoint and SOCKS port (and does its own
health/RPC calls on the same route). It reads the SOCKS port from `tor_module.status()`, which also
starts an idle Tor. The Monero modules use the SOCKS port, not `tor_module`'s per-module HTTP
request API, because wallet2's connections are not plain HTTP requests made over IPC.

## 4. Trust boundaries

**Who holds secrets.** Password: typed into `monero_wallet_ui` (or a CLI `@file`), passed as a
string argument view → the app's backend `monero_wallet_ui_backend` → `monero_wallet_backend` →
core, used by wallet2, never stored or cached
([core impl.h L20-22](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/monero_wallet_core_impl.h#L20-L22)).
Seed/view key leave only via `revealSeed(password)` / `revealViewKey(password)`, which re-verify
the password against the `.keys` file
([wallet_runtime.cpp L1070-1085](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L1070-L1085)).
No method returns the spend key. Wallet files are chmod 0600
([L720-724](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L720-L724))
in a 0700 dir ([impl.cpp L51-55](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/monero_wallet_core_impl.cpp#L51-L55)).
0.2.x does not move signing anywhere: no Monero module depends on or calls `signer_manager_module`
or `keystore_module` at these commits (the keystore appears only in comments, as the model the
backend's gate mirrors), and the UI README explains
why a separate signer surface has nothing to approve once a wallet is unlocked
([README L7-19](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L7-L19)).
The daemon RPC password lives in plaintext in the node module's `monero_nodes.json`;
`monero_node_module.get_node_config` returns it unredacted to any caller. Only the backend's
`node_config` redacts it to `hasPassword`
([backend glue.rs L778-798](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L778-L798)).

**Caller identity.** The backend reads the host-pushed caller (`logos_rust_sdk::current_caller()`:
`Unknown | HostAnchor | Module{name} | Derived{parent,leaf} | Operator{name}`) and only a plain
`Module(name)` can hold a role or request a send; the host anchor (shell, `logoscore`/`logosctl`
CLI tokens) is always refused
([glue.rs L192-200](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L192-L200),
[gate.rs L130-172](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L130-L172)).
`caller_identity()` reports what you authenticated as. The node module now checks its caller on
three methods (below). The core, monerod and CLI modules check none.

**Backend role gate** ([gate.rs L8-23, L130-172](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L8-L172)):

| gate | methods | default holders |
|---|---|---|
| custodian | `open_wallet`, `create_wallet`, `restore_from_seed`, `restore_from_keys`, `change_password`, `reveal_seed`, `reveal_view_key`, `set_active_network`, `forget_wallet`, `set_node_config`, `set_tor_use`, `set_local_sends` | `["monero_wallet_ui_backend"]` |
| approver | `confirm_send` | `["monero_wallet_ui_backend"]` |
| either role | `close_wallet` | — |
| any named module | `prepare_send` (the caller is recorded as the send's `requester`) | — |
| the send's requester, or an approver | `cancel_send` | — |
| ungated | `configure`, `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `balances`, `receive_info`, `create_subaddress`, `set_subaddress_label`, `history`, `address_valid`, `node_health`, `node_config`, `local_node`, `tor_use`, `send_status`, `list_sends`, `format_xmr`, `parse_xmr` | — |

Refusals are the opaque `{"ok":false,"error":"not authorized"}`. The three node setters are also
refused while the core reports any state but `no_wallet` / `failed`
([L229-234](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L229-L234)).
The defaults name the app's backend, not its view: since 0.2.1 the GUI calls through
`monero_wallet_ui_backend`, and `monero_wallet_ui` itself is refused like any other caller. A
`roles.json` saved under 0.2.0 that names `monero_wallet_ui` is read at load as naming
`monero_wallet_ui_backend`, and the module logs the file's path; `configure` does no such renaming
([gate.rs L95-118](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/gate.rs#L95-L118)).

**Node module gate (new in 0.2.0)**
([gate.rs](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/gate.rs#L1-L52),
[glue.rs L162-169, L255-283](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/glue.rs#L162-L283)):
`set_tor_use` and `set_local_sends` admit only the caller `monero_wallet_backend`; `set_wallet_open`
only `monero_wallet_core_module`. A `callers.json` in the node module's instance dir
(`{"modules":[...], "allowHost": true}`, meant for tests) admits more; an absent or unreadable file
means the defaults. Every other node method is still ungated, including `set_node_config`,
`remove_node_config` and `init_defaults`.

**`configure` is ungated**: "any caller can name itself custodian. Protecting it is deferred,
not refuted" ([glue.rs L22-30](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L22-L30)).
It is TOTAL (a role not named is held by nobody) and in-memory only; persistent roles come from
`roles.json` in the backend's instance dir, read once at load (absent → defaults; unreadable →
both roles empty) ([L503-514](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L503-L514)).

**Receipts.** Core tickets return `{jobId:"jN", receipt:<32 hex>}`; the receipt gates only
`jobStatus/jobResult/ackJob/cancelJob` of that ticket, so a job id seen on the event plane is
useless alone ([wallet_runtime.cpp L332-392](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L332-L392)).
It does **not** gate wallet operations: `commit_transaction` takes only `txHandle`, which is
sequential (`tx1`, `tx2`, …) and not bound to the creating ticket
([L805, L817-863](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L805-L863)).
The backend hides core receipts and exposes its own `bN` job ids and `sN` send ids, both readable
by anyone.

**Inter-module access.** Basecamp's `--access-policy` is still **off by default** (0.4.0 restricts
only `package_manager` and `package_downloader`): any loaded module may call any other. An app's
backend running as a core module is the exception: only its own view and `intents_module` may
call `monero_wallet_ui_backend` or `monerod_ui_backend`. With `enforce`, a module may call only
what its `metadata.json` declares
([Basecamp README L439-500](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L500)),
and every request and delivery through `intents_module` is refused, so the apps' intents (§6)
need the default policy
([intents doc L353](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L353)).
`monerod_module` calls `tor_module` by name without declaring it, so under `enforce` that call
should be refused and `txProxy` falls back to `127.0.0.1:9250` (inferred, not run). Whether the
derived allow-list admits the node module's *optional* `monerod_module` is unverified.

**Network privacy: "Use Tor for".** One setting per network, stored by the node module, chosen in
the wallet's Node sheet ([node README L22-72](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/README.md#L22-L72),
[core README L33-72](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/README.md#L33-L72),
[plan() L378-411](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L378-L411)):

| `torUse` | wallet2 dials | who learns what |
|---|---|---|
| `all` | the onion node (`onionUrl`) through the SOCKS port, from the open | No node learns your IP. Your ISP sees Tor, not Monero. Slowest; stops while Tor is down |
| `identifying` (fresh-install default) | the direct node (`url`, untrusted) until wallet2 is synchronized, then the onion node over Tor for refresh, decoys (`get_outs`) and sends | The catch-up node sees your IP, that you open a Monero wallet, when, and the block you start from. It never sees decoy requests or broadcasts: the onion node does, without your IP, and the defaults put the two halves on two operators |
| `none` | the direct node; Tor is never started for the wallet | The node sees your IP with your sends and the outputs they spend |

Whatever the mode, a node on your own network (loopback, private and link-local addresses,
`.local`, `.lan`, `.home.arpa`) is dialled directly, an onion `url` only over Tor (refused in
`none`), and local mode is always direct. A node you run at an address (`own: true`) is routed by
its address alone: your network direct, an onion over Tor, anywhere else over Tor unless
`reachThroughTor` is off; "Use Tor for" does not apply to it.

*Fail-closed, as read in the code.* Every Tor route has `proxyRequired: true`. The node module's
own calls on a Tor route build their client only through a SOCKS port that is ready, and error out
otherwise ([socks() L413-427](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L413-L427),
[proxy.rs L59-85](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/proxy.rs#L59-L85)).
While the built-in Tor is joining, `effective_node` answers `proxy: "tor"`, `torReady: false`, and
the core opens wallet2 offline with a proxy address that never connects (route `waiting_for_tor`)
until Tor is ready. Once on Tor, a stopped Tor or a closed SOCKS port leaves wallet2 disconnected;
nothing switches it back to direct ([tick/moveToTor L480-562](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L480-L562)).
`create_transaction` and `commit_transaction` fail with an error starting `waiting_for_tor:` while
the route is `catch_up` or `waiting_for_tor`. In `identifying`, a catch-up node that delivers no new
block for 90 s is dropped (its socket shut) and the catch-up continues over Tor. What is *not*
covered: the `identifying` catch-up is deliberately direct on every open, and on mainnet the
node module's health pick may probe the other operators' direct nodes from your IP when the stored
one fails (§7).

*Limits on what Tor gives you here* (from reading, not tested):
- `tor_module`'s SOCKS port takes no authentication, and "streams without credentials can share
  circuits with each other" ([tor README L84-110](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/README.md#L84-L110)).
  Neither wallet2 nor the node module sends SOCKS credentials (`normalize_proxy` refuses a `user@`),
  nor does monerod's `--tx-proxy`. So the wallet, the node module's checks, monerod's own
  transactions and any other program using the port can share circuits; the per-module circuit
  isolation `tor_module` gives its IPC callers does not apply.
- Direct TLS nodes are not authenticated: the node module accepts any certificate on an `https://`
  node ([proxy_cfg](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L101-L107)),
  and wallet2 connects with its default SSL `autodetect`, which does not verify either (Monero's
  `WalletImpl::doInit` ignores the core's `use_ssl=false`;
  [wallet.cpp L2579-2582](https://github.com/monero-project/monero/blob/618450bc6b3c9fc87f82156c9b6153f6af00b814/src/wallet/api/wallet.cpp#L2579-L2582),
  [wallet2.h L1076-1081](https://github.com/monero-project/monero/blob/618450bc6b3c9fc87f82156c9b6153f6af00b814/src/wallet/wallet2.h#L1076-L1081);
  monero_c's patches not checked). TLS hides the traffic from passive observers, not from a
  man in the middle.

*Sending payments with your own node* ([node README L125-149](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/README.md#L125-L149),
[core README L89-122](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/README.md#L89-L122)).
With your own node (local mode or `own`), `localSends` decides the broadcast: `servers` sends it to
the network's default onion node (on mainnet plowsof's) over Tor; `node` sends it through your node,
which relays it from your IP, or to Tor peers only when it is the node in Logos running with
`txProxy`. The default is `node` while the node in Logos has `txProxy` on, else `servers`. With
`servers` the core rebinds wallet2 to the onion node for the commit alone and then back; it never
falls back to your node, and fails `waiting_for_tor:` while Tor is not ready. Building the
transaction (decoys) still uses your node. `txProxy` holds a payment in the node's pool, never in
the clear, until a Tor peer connects; the wallet just sees it pending
([monerod README L40-132](https://github.com/logos-co/logos-monerod-module/blob/5646de2609d5d179aa9de0f9f12870bc16189d04/README.md#L40-L132)).
`txProxy` is mainnet-only: monerod knows no Tor seed peers for stagenet or testnet.

**What a malicious (or buggy) loaded module can do today** (default policy, or enforce + it
declares the module it calls):
- Via the **core directly**, while any wallet is open: `startJob("create_transaction", …)` then
  `startJob("commit_transaction", {txHandle})`: spend with no password and no approver; or commit
  the `txHandle` of a preview the user is still reviewing; `close_wallet`; `rescan`. And, for any
  wallet not open, `deleteWallet(name)`: its files are gone for good, with no password asked
  ([wallet_runtime.cpp L1105-1141](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L1105-L1141)).
- Via the backend: `configure` itself into approver/custodian (and evict the app's backend), then
  `set_tor_use("none")`, `set_local_sends` or `forget_wallet`, and, as approver, cancel anyone's
  send; occupy the single send slot;
  read full history, balances, all subaddresses (a privacy leak for a privacy coin); mint
  subaddresses / relabel them.
- Via the node module, while no wallet is open on that network: `set_node_config` (no gate, so it
  bypasses the backend's custodian check) to point the next open at an attacker's node, and route
  it directly whatever "Use Tor for" says by saving it as `own: true, reachThroughTor: false` or at
  a LAN address; read the stored RPC password. `remove_node_config` is neither gated nor locked:
  with a wallet open it makes the next commit fail ("cannot tell where to send").
- Via `monerod_module.configure("mainnet", {"txProxy": false})` (ungated): the node's own
  transactions go out from your IP after its next start, including payments already waiting.
- Via `monero_wallet_cli` once enrolled: it is a confused deputy. It relays custodian/approver
  calls for **whoever calls it** (no caller check; [glue.rs L182-280](https://github.com/logos-co/logos-monero-wallet-cli/blob/2552c9a6be53c80f75917844ab701ff76f2badeb/rust-lib/src/glue.rs#L182-L280)).
- Guess the wallet password through `revealSeed`; no attempt limit was found (unverified beyond
  reading `verifyPassword`).

So the role gate and the node module's caller checks separate the honest surfaces; they are not a
boundary against co-loaded code.

## 5. Flows (backend API unless noted)

All backend methods return a **JSON string** `{ "ok": true, … }` / `{ "ok": false, "error" }`
(`address_valid` returns a bool). Amounts are **decimal strings of atomic units** (1 XMR = 1e12);
`format_xmr` / `parse_xmr` are exact and `parse_xmr` refuses >12 decimals
([model.rs L33-59](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/model.rs#L33-L59)).
Full signatures: [glue.rs trait L21-126](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L21-L126).

**Networks.** `list_networks()` → `{networks:["mainnet","stagenet","testnet","regtest"], active}`.
The backend's active network **defaults to `stagenet`**
([L177](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L177));
`set_active_network(n)` is custodian-only and refused while a wallet is open or a send is in flight.

**Choosing "Use Tor for".** `tor_use()` → `{ok, network, torUse, torUseChosen, existing, sends?}`
for the active network; `set_tor_use(mode)` (custodian) stores `all|identifying|none`, refused while
a wallet is open ("Close your open accounts to change this.")
([L838-859](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L838-L859)).
`torUseChosen: false` means nobody has chosen yet: the GUI then asks "Connect to <network>" on
its Wallets screen, with **Use recommended** (one tap) or **Customise…** (the Network sheet), and
holds Add wallet until then, once per network
([UI README L219-226](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L219-L226)).
The backend itself does not wait for the choice; an unchosen network routes as `identifying` (fresh)
or as it did before 0.2.0 (`existing: true`, §7).

**Create / restore** (custodian; all start a job and return `{ok, jobId:"bN"}`):
- `create_wallet(name, password, label)`: on the active network; language fixed to English.
- `restore_from_seed('{"name","password","seed":"<25 words>","restoreHeight":<number>,"seedOffset"?,"label"?}')`
- `restore_from_keys('{"name","password","address","viewKey","spendKey"?,"restoreHeight":<number>,"label"?}')`: omit/empty `spendKey` ⇒ view-only.
- `restoreHeight` must be a JSON **number** (`as_u64`; anything else becomes 0 = scan from genesis,
  hours; over Tor in `all`, longer) ([L604-629](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L604-L629)).
- Names may not contain `/` or `..`; create/restore fail if the name exists. A created/restored
  wallet is left **open**.

**Open / close.** `open_wallet(name, password)` (custodian) → job. The registry refuses a wallet
known to belong to another network; the core then checks wallet2's nettype after decrypting
([wallet_runtime.cpp L655-662](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L655-L662)).
The core asks `effective_node` first and picks its route from the answer
([L610-618](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L610-L618)),
then reports `set_wallet_open(network, true)` to the node module, which locks "Use Tor for" and
`localSends` on every network and that network's node record until the close.
Refused with "a wallet is already open; close it first" if any wallet is open.
`close_wallet()` (either role) → job; stores, closes, drops pending transactions, unlocks.
`job_status("bN")` → `{ok, jobId, kind, state: queued|running|done|failed, result?, error?}`;
open-like results are `{name, network, address, watchOnly}`.
`list_wallets()` → `{wallets:[{name, network, label, viewOnly, restoreHeight, address}]}` (files
never opened show `network:""`).

**Forget (new in 0.2.1).** `forget_wallet(name)` (custodian) removes a wallet for good: the core's
`deleteWallet` deletes `<name>`, `<name>.address.txt`, then `<name>.keys`, and the registry entry
goes. Refused while that wallet is open, opening or closing, or a lifecycle job names it. It
answers `{ok, jobId}`, already settled: `job_status` says `done` (kind `forget`, `result: {name,
removed}`) or `failed`. Only the seed or the keys reach the money again
([glue.rs L638-675](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L638-L675),
[core impl.h L114-119](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/monero_wallet_core_impl.h#L114-L119)).

**Sync & status.** wallet2 auto-refreshes every 2 s after open. `wallet_status()` → core status
`{state: no_wallet|opening|syncing|ready|closing|failed, wallet, network, address, connected,
synchronized, walletHeight, daemonHeight?, watchOnly, lastError, libraryVersion, torUse, route:
direct|catch_up|waiting_for_tor|tor, onTor, waitingForTor, sendsVia?, sendHost?}` + `syncPercent`,
`activeNetwork`, `meta` ([statusLocked/status L933-970](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L933-L970)).
`connected` and `daemonHeight` now come from a probe thread every 3 s: `connected` is "this process
holds a socket to the node", which on a Tor route is the SOCKS port, not the onion node
([probeMain L448-475](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L448-L475));
`daemonHeight` is absent until read. While a build holds the wallet (~15 s) it answers `busy:true`
with no `synchronized`/`walletHeight`. Rescan exists only as the core ticket `rescan`; the backend
does not expose it.

**Balances.** `balances(account_index)` → `{ok, balance, unlocked, balanceXmr, unlockedXmr}`, or
`{ok:false, busy:true}` during a build. With **no wallet open it answers `"0"`**, so gate on
`wallet_status().state` first ([L722-736](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L722-L736)).

**Subaddresses.** `receive_info(account)` → `{ok, address, subaddresses:[{index, address, label}]}`;
`create_subaddress(account, label)` → `{ok, index, address}` (stored immediately);
`set_subaddress_label(account, index, label)` → `{ok, index, label}`. No method creates a new
*account*; the GUI only ever uses account 0.

**Send** ([prepare/confirm/cancel L861-951](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L861-L951),
[state machine model.rs L203-314](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/model.rs#L203-L314)):
1. `prepare_send('{"address":"…","amountXmr":"0.5"}')` or `"amount":"500000000000"` (strings;
   `amountXmr` wins), optional `"priority"` (number 0-3) and `"accountIndex"` (number) →
   `{ok, requestId:"sN"}`; the caller is recorded as the send's `requester`. Address validated
   against the current network. **One non-terminal send
   at a time, globally** ("a send is already in flight (sN: state)"). While the core reports
   `waitingForTor` it answers `{ok:false, code:"waiting_for_tor", error}` instead.
2. Core builds (`create_transaction` → `MONERO_Wallet_createTransaction`, refresh paused, ~15 s) and
   **signs**. `send_status(sN)` → `{ok, requestId, requester, state, preview?, txids?, error?}` where
   `preview = {destination, amount, amountXmr, fee, feeXmr, total, totalXmr, txCount, txids}`
   (txids are known before broadcast).
3. `confirm_send(sN)` (approver, state must be `previewed`) → `committing` → `sent` (`txids`) |
   `failed` | `unknown` ("may or may not have reached the network — check Activity"). The core asks
   `effective_node` again at the commit: with `send` in the answer it broadcasts through that public
   node, and its result adds `via: node|public` and `sendHost`
   ([doCommit/commitThrough L817-904](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L817-L904)).
   An error starting `public node <host:port>:` or `waiting_for_tor:` means nothing was sent.
4. `cancel_send(sN)` while `preparing`/`previewed`, by the send's requester or an approver (since
   0.2.1; anyone else gets `not authorized`); a `previewed` send older than **120 s** becomes
   `failed: "preview expired"`. Records are never pruned (`list_sends` →
   `{ok, sends:[{requestId, requester, state}]}` grows).
States: `preparing | previewed | committing | sent | failed | cancelled | unknown`.

**History.** `history()` → `{ok, rows:[…]}` newest first (pending/height-0 on top). Row:
`txid, direction ("in"|"out"), amount, amountXmr, fee, feeXmr, height, confirmations, timestamp,
pending, failed, unlockTime, account, paymentId, description, subaddrIndex, coinbase, destinations`.
`subaddrIndex` is a **comma-joined string** (e.g. `"3"` or `"1,4"`); `destinations` is filled only
for outgoing transfers ([model.rs L167-201](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/model.rs#L167-L201),
[core L1026-1064](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L1026-L1064)).

**Secrets.** `reveal_seed(password)` → `{ok, seed}` (fails "this wallet has no seed" for key
restores); `reveal_view_key(password)` → `{ok, viewKey, address}`; `change_password(old, new)` → job.
All custodian.

**View-only wallets.** `restore_from_keys` without `spendKey`. `create_transaction` refuses "view-only
wallet cannot spend". There is no export-outputs / import-key-images / unsigned-tx API, so no
cold-signing workflow.

**Where the wallet connects.** Node record per network (`monero_node_module.set_node_config(network,
json)`, or backend `set_node_config(json)` for the active network, custodian, refused while a
wallet is open): `{url, onionUrl?, username?, password?, proxy?, timeoutSecs?(8), trusted?, mode?:
"remote"|"local", own?, reachThroughTor?(true), source?}`; a full replace, so omit `mode` ⇒ remote
([node.rs L57-96, L283-318](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L57-L318)).
`proxy` is which Tor: empty or `tor` for `tor_module`, else your own `socks5h://host:port`.
`source: "default"` asks for the module's own seeded/picked node and ignores the address fields.
`proxyRequired` is read only to migrate an old record. `effective_node(network)` → `{url, proxy?,
proxyRequired, trusted, torUse, route, torReady?, catchUp?: {url}, localSends?, send?: {url, proxy}}`
([L543-596](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L543-L596)).
In local mode it returns monerod_module's `http://127.0.0.1:<rpcBindPort>`, trusted, unproxied,
and **never falls back to remote**; absent monerod_module fails within 1.5 s; refused on regtest.
The node must be **started before** the wallet opens (`monerod_ui`, or `monerod_module.start(network)`);
wallet2 binds its daemon at init. With your own node, `set_local_sends(via)` (custodian, refused
while a wallet is open) picks `servers` or `node` (§4). `local_node()` says whether local mode can
be offered; `node_health()` → `{reachable, height, targetHeight, synced, restricted, rttMs, mode,
route, torUse, torUseChosen, url?, catchUp?, tor?, local?, operator?, pick?, sends?}`. A Tor route is
not dialled for health while Tor is not ready, and a health poll alone does not start Tor until the
network's choice is made or a wallet has asked for Tor
([remote_health L735-772](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L735-L772)).

## 6. Using this stack from a third-party module

Assumes a core module (e.g. Nim `muster_module` using `lp_*`) plus a `ui_qml` front end whose
backend runs as a core module (`"backend": "module"`), so that it can ask the wallet app's intents
through `intents_module`.

**Call target and encoding.** Call `monero_wallet_backend`, not the core.
`lp_client_create("monero_wallet_backend", "<your_module>", nil, nil)`; `lp_invoke(client, "<method>",
argsJson, timeoutMs, …)` with `argsJson` a JSON **array** of positional args. Most backend methods
take/return `tstr`, so a JSON document arrives **double-encoded**: unwrap the JSON string, then parse
it. Example args: `prepare_send` → `["{\"address\":\"5…\",\"amountXmr\":\"0.01\"}"]`;
`create_subaddress` → `[0, "muster:req-42"]`. Core methods returning `result` apparently arrive as a
`{success, value, error}` envelope (inferred: the backend's `unwrap_result` accepts that or `{ok, result}`,
[glue.rs L214-224](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L214-L224)).
Do not call from your context-ready hook: the backend and CLI both note that calls made there
arrive before the token handshake settles and are rejected; defer to a timer/first use.
Verify identity once with `caller_identity()` → must show `kind:"module"`, else `prepare_send`
is refused.

**Unlocking without touching the password (recommended).** Ask through `intents_module` from your
app's backend, on the person's click: `request("monero.wallet.unlock", '{"wallet":"<registry
name>"}')`, then `result` or the `settled` event. The wallet app's backend shows its password sheet
and answers `ok` only when *that* wallet ends up open (at once if it already is); `data` is `{}`.
A wrong password leaves the sheet up to try again. Another wallet open, a different wallet opened
and other failed opens reach you as `failed`, a dismissed sheet as `cancelled` (`intents_module`
passes on only `cancelled`, `bad_request` and `failed`); one still on screen when `intents_module`
gives up on it (10 minutes) is closed unanswered; no wallet app installed ⇒ `unavailable`
([UI README L93-110](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L93-L110),
[backend L791-816](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/src/monero_wallet_ui_backend.cpp#L791-L816),
[unlock_book.cpp L3-22](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/src/unlock_book.cpp#L3-L22)).
Declare `"uses": [{"intent": "monero.wallet.unlock"}]` (objects, not strings) in your app's
`metadata.json`. Get wallet names from `list_wallets()`. `monero.accounts.manage` (handoff) just
brings wallet management up. Since 0.2.1 the wallet app answers only through `intents_module`: a
view's `logos.request`, on Basecamp's QML path, gets no answer from it (read from the source, not
run). A request a core module
makes on its own has no click behind it, so unless that module ships with Basecamp it is never
opened and expires after 30 minutes as `cancelled`
([intents doc L327-353](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L353)).

**Unlocking yourself (custodian).** Requires enrolment (§4) and passes the password as a plain
string arg your UI → your module → backend → core, across process boundaries for out-of-process
modules; never log call args (Basecamp captures module stdout/stderr into `logs/`). Custodian also
grants `reveal_seed`, node reconfiguration and "Use Tor for", far more than a payments feature needs.

**(a) Addresses.** Check `wallet_status()` (`state` ∈ `ready|syncing`, `network` is what you
expect, `watchOnly`). Then `receive_info(0)` for the primary/subaddresses, or
`create_subaddress(0, label)` → `{index, address}` to mint one per payment request (ungated).
`receive_info` now gives up after 750 ms behind a build and answers an empty `address` and list;
`create_subaddress` still waits for the wallet lock, up to ~15 s behind a build
([core L984-1012](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L984-L1012)).

**(b) Build and send.** `prepare_send` → wait for `previewed` (poll `send_status` every ~0.7 s or
subscribe `send_status_changed`) → somebody with the approver role calls `confirm_send`. Expect
`code:"waiting_for_tor"` from `prepare_send` after every open in `identifying` until the catch-up
ends, and whenever Tor is not ready; watch `wallet_status().waitingForTor` rather than retrying
blindly.

**Having the person review your send (new in 0.2.1).** Right after `prepare_send`, ask the wallet
app for `monero.wallet.review_send` with `{requestId}` through `intents_module`, from the same module
that called `prepare_send`, on the person's click. The wallet app reads the backend's `requester`
for that send and refuses it unless the module asking is the one that prepared it. Its review
sheet shows the preview and "Prepared by <module>"; the person confirms or cancels there, and you
never call `confirm_send`. It answers `ok` with `{requestId, txids}` once broadcast, `cancelled` when
the person cancels or dismisses it (or closes the wallet first), and `failed` otherwise, which
includes a broadcast that may or may not have gone out: on `failed`, read `send_status(requestId)`
and, if it is `unknown` or gone, `history()` before preparing again; never retry on `failed` alone.
It is refused (as `failed`) while no wallet is open, another send is on the sheet, or the send is no
longer `preparing`/`previewed`; `cancel_send` it on any refusal, or it holds the backend's one send
for 120 s. Declare `"uses": [{"intent": "monero.wallet.review_send"}]`
([UI README L61-84](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L61-L84),
[takeReview/answerReview L874-927](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/src/monero_wallet_ui_backend.cpp#L874-L927),
[reviewSend L683-704](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/src/monero_wallet_ui_backend.cpp#L683-L704)).
`monero.wallet.send` with `{address, amount}` (both strings; `amount` in XMR, at most 12 places)
instead fills the wallet's Send tab, saying which app filled it, for the person to review and send
there. It is a hand-off answered on arrival (`failed` for a view-only wallet or a send already on
screen); it tells you nothing about the payment ([UI README L49-59](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L49-L59)).

Without one of these, a send another module prepares sits unseen in the default configuration: the
wallet app tracks only the sends it prepared or was handed. Such a send blocks every other send
(including the user's) and expires after 120 s. Other options:
1. Enrol yourself as approver and **draw the review yourself** (destination, amountXmr, feeXmr,
   totalXmr), calling `confirm_send` only on the user's click. Restate the app's backend so it keeps
   its roles:
   `configure('{"approvers":["monero_wallet_ui_backend","<you>"],"custodians":["monero_wallet_ui_backend"]}')`
   (in-memory only; use `roles.json` to persist). Then you can also confirm the GUI's previews.
2. Headless: enrol `monero_wallet_cli`; an operator runs `logosctl call monero_wallet_cli confirm sN`
   (it also emits `prompt` events for previews built by other modules,
   [CLI README L58-62](https://github.com/logos-co/logos-monero-wallet-cli/blob/2552c9a6be53c80f75917844ab701ff76f2badeb/README.md#L58-L62)).
Handle `unknown` as "possibly broadcast" (re-read `history`, never auto-retry), and expect
"a send is already in flight" when the user is mid-send.

**(c) Incoming payments.** No per-transaction event. Poll `history()` and match `direction:"in"`,
`account`, and `subaddrIndex` (string) against the subaddress you issued; use `confirmations` /
`pending` / `unlockTime` for settlement and `balances().unlocked` for spendability. Use
`balance_changed` (account 0 only) or `sync_progress` as a cheap trigger. Whether unconfirmed
(mempool) incoming transfers appear in `history` is unverified.

**Events** (backend, snake_case; `lp_subscribe` delivers a JSON array of args):
`wallet_state_changed(payload)` (wallet_status shape), `sync_progress(payload)`
`{walletHeight, daemonHeight, percent, synchronized}`, `balance_changed(payload)` `{balance,
unlocked}` (account 0), `send_status_changed(request_id, state)`, `job_finished(job_id, state)`.
They come from a 1 s reactor; status/sync/balance on every 3rd tick
([L341-523](https://github.com/logos-co/logos-monero-wallet-backend/blob/96916f1210685eb53d90bc380dffe19ff4bfa17f/rust-lib/src/glue.rs#L341-L523)).
Core events are camelCase (`walletStateChanged`, `jobFinished`). Keep a polling backstop: UI
plugins report subscriptions refused when armed before the registry handshake settles.

**Timeouts.** lp default deadline 20 s. Core reads wait ≤750 ms then answer busy/empty
([L92-95](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L92-L95));
build ≈15 s; open against a remote node ≈2.6 s, plus up to 14 s on mainnet's seeded node while
the node module checks it; first scan minutes (hours over Tor); node RPC timeout 8 s direct, at
least 15 s over Tor; `tor_module.status()` budget 1 s, asked every 2 s until ready and every 30 s
after; catch-up give-up 90 s; the core re-asks `effective_node` every 60 s on Tor; local-node
lookups 1.5 s; preview TTL 120 s; the backend fails a job after ~5 s of an unreachable engine (a
commit becomes `unknown`).

**metadata.json.** Core module: `"dependencies": [{"name": "monero_wallet_backend", "version": "~0.2.1"}]`
(pulls core, node and `tor_module`; see [guides/calling-official-modules.md](../guides/calling-official-modules.md)).
`~0.2.1` because 0.2.1 is the release that records the requester `cancel_send` and
`monero.wallet.review_send` check. `~0.1.0` no longer loads beside a 0.2.x backend (§2). Add
`monero_wallet_core_module` / `monero_node_module` only if you call them directly (required under
`--access-policy enforce`). The backend does **not** pull `monero_wallet_ui`; without it the default
roles name an absent module (`monero_wallet_ui_backend`), nobody can open a wallet or approve until
`configure`, and nobody is asked to choose "Use Tor for" (the default applies). Your app
(`"backend": "module"`): `"uses": [{"intent": "monero.wallet.unlock"}, {"intent":
"monero.wallet.review_send"}]` as needed; the wallet app binds `intents_module`'s contract with
`"interface_dependencies": [{"name": "intents", "file": "contracts/intents.lidl", "input":
"logos-intents-module"}]`.

**Shared session.** One open wallet per device instance, shared with the GUI: the user closing or
switching wallets ends your session, and you see what they opened (check `wallet` and `network`).
While any wallet is open, "Use Tor for" and `localSends` are locked on every network.

## 7. Configuration & persistence

- **Networks:** wallet side `mainnet|stagenet|testnet|regtest` (regtest uses mainnet address
  rules); monerod_module `mainnet|stagenet|testnet` only. Backend active network persisted in
  `settings.json` (`{"activeNetwork"}`), default stagenet.
- **Default nodes** (`url` direct over TLS, `onionUrl` over Tor; seeded per-field-if-absent by
  `init_defaults`, which the backend triggers when the node registry is `unconfigured`): mainnet
  `https://xmr-node.cakewallet.com:18081` + plowsof's onion `:18089`; stagenet and testnet
  `https://node.sethforprivacy.com:38089` / `:28089` + plowsof's onions; regtest
  `http://127.0.0.1:18081` (trusted, no onion)
  ([node.rs L979-997](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/node.rs#L979-L997)).
  Records seeded on 0.1.x's plain-http `*.monerodevs.org` defaults move to these on load; a node
  you set is left alone.
- **Mainnet pick** ([README L74-108](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/README.md#L74-L108),
  [pick.rs](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/pick.rs#L20-L30)):
  a seeded mainnet record moves among Cake Wallet, Seth For Privacy and plowsof by health, checked
  in `effective_node` (≤14 s), only for the half about to be dialled. The stored node is asked
  alone and kept while it passes; only when it fails are the other two asked (directly, from your
  IP, for the direct half; all three at once over Tor for the onion half). The two halves are
  always kept on different operators. Records you set, and local mode, are never probed or moved.
  Stagenet, testnet and regtest have one listed pair and are not picked.
- **"Use Tor for" store:** `monero_tor.json` beside `monero_nodes.json`,
  `{networks: {<network>: {torUse, torUseChosen, existing, localSends?}}}`. A fresh install is
  `identifying`, not chosen. A 0.1.x install keeps its routing on first load: a saved proxy (or
  `proxyRequired`) becomes `all` with that proxy as your own Tor, none becomes `none`, both
  `existing: true` and not chosen, so the GUI asks again.
- **Which Tor:** empty / `tor` = `tor_module`'s SOCKS port as its `status()` reports it
  (`127.0.0.1:9250` unless taken or changed; the user can turn it off in the Tor app); else your own
  `socks5h://host:port` (`socks5://` is stored as `socks5h://`), which is used as is and never
  starts `tor_module`. The core hands wallet2 the proxy as `host:port`.
- **Trusted daemon:** set only on a direct route when the config says `trusted` **and** the URL is
  loopback; never on a catch-up, Tor or public-send route.
- **Auth:** node module supports none or HTTP Basic; monerod `--rpc-login` (Digest) errors.
- **monerod_module config** (`configure(network, {…})` merges; unknown keys and wrong types
  refused; applies on the next `start()`): `dataDir` (`<instance>/chain`), `rpcBindPort`
  18081/38081/28081, `p2pBindPort` 18080/38080/28080, `pruneBlockchain` (true on mainnet, ~60 GB vs
  ~250 GB), `outPeers/inPeers/limitRateUp/limitRateDown` (-1 = monerod default), `noIgd` true
  (still passed as `--no-igd`; Monero removed UPnP in v0.18.5.0, so it should do nothing,
  inferred), `offline` false, `logLevel` 0, `proxy` (all P2P through a SOCKS proxy), `txProxy`
  (true on mainnet, refused elsewhere: `--tx-proxy=tor,<Tor's SOCKS port>,10`, passed even while
  Tor is down, at `127.0.0.1:9250` when `tor_module` gives no port; the node restarts itself when
  Tor's port moves). RPC always binds `127.0.0.1`; `--no-zmq --check-updates=disabled`; one node
  at a time ([monerod_settings.cpp L54-132](https://github.com/logos-co/logos-monerod-module/blob/5646de2609d5d179aa9de0f9f12870bc16189d04/src/monerod_settings.cpp#L54-L132)).
  `status()` adds `tipAgeSecs` (monerod's `synchronized` stays true with zero peers) and
  `txProxy`, `txProxySocks`, `txProxyPeers`, `txProxyWaiting`, `txProxyReason`, `txProxyRestart`.
- **Files** (each under that module's instance persistence path, inside Basecamp's
  `module_data/`, `~/.local/share/Logos/LogosBasecamp[Dev]/module_data/…` on Linux; exact subpath
  unverified): core `wallets/<name>`, `<name>.keys`, `<name>.address.txt`; backend `wallets.json`
  (registry, never secrets), `settings.json`, optional `roles.json`; node `monero_nodes.json`
  (includes RPC password), `monero_tor.json`, optional `callers.json`; monerod `monerod.json`,
  `chain/`, `monerod-<network>.log`, `unload.log`.
- **Build:** logos-monero-nix builds Monero v0.18.5.5 (`618450bc`) with monero_c `v0.18.5.3-RC1`'s 21
  patches replayed with `git am -3` (monero_c has no 5.4 or 5.5 tag) once into
  `libmonero_wallet2_api_c` (wallet) and `libmonerod_c` (daemon, C ABI in
  [shim/monerod_c.h](https://github.com/logos-co/logos-monero-nix/blob/52b59bc343ac3e2fbf55020254a762fc9fc343e6/shim/monerod_c.h#L31-L46))
  ([monero-src.nix L1-21](https://github.com/logos-co/logos-monero-nix/blob/52b59bc343ac3e2fbf55020254a762fc9fc343e6/nix/monero-src.nix#L1-L21));
  consensus code is asserted vanilla
  ([README L1-33](https://github.com/logos-co/logos-monero-nix/blob/52b59bc343ac3e2fbf55020254a762fc9fc343e6/README.md#L1-L33)).
  The core's `libraryVersion` still reads `0.18.5.3-RC1`: it names the monero_c patch set, not the
  Monero version. v0.18.5.4 added the root KSK-2024 DNSSEC trust anchor, needed for the daemon's DNS
  checkpoint lookups.
- **Platforms:** every package ships darwin-arm64, linux-amd64, linux-arm64 and windows-x86_64
  (unchanged from 0.1.1); no Intel macOS package, although logos-monero-nix builds that target.

## 8. Gotchas and open questions

- **Installs on Basecamp 0.4.2 from 0.2.1.** 0.4.2 installs a package under a Logos name only if a
  Logos key signed it, dependencies included
  ([#643](https://github.com/logos-co/logos-basecamp/pull/643),
  [installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). The 0.2.0
  releases, and `tor_module` 0.2.0 that the node module requires, are unsigned, so 0.4.2 would not
  install the stack until 2026-12-14. The signed 0.2.1 releases of all seven and of `tor_module`/`tor_ui`, queued
  on 2026-12-10 ([#169](https://github.com/logos-co/logos-modules-release/pull/169)), are in the
  2026-12-15 index, and every dependency they resolve to is signed, so 0.4.2 installs the stack from
  the catalog. Neither app calls `Qt.openUrlExternally` or loads native code through a qmldir, so
  0.4.2's other app limits change nothing here. Read from the index and source, **not run**; see
  [platform.md](platform.md).
- **Upgrade the apps together.** The wallet app 0.2.1 asks for `monero.node.configure` and
  `tor.manage` only through `intents_module`, and `monerod_ui` 0.2.1 and `tor_ui` 0.2.1 answer only
  there. `monerod_ui` 0.2.0 and `tor_ui` 0.2.0 answered only on Basecamp's QML path, so they don't
  answer the 0.2.1 wallet app, and an app that asks any of the 0.2.1 apps from its view gets no
  answer ([UI README L132-133](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L132-L133),
  [monerod_ui README L53-57](https://github.com/logos-co/logos-monerod-ui/blob/f7db5f72ea287e6a2cd916e875fa2c849c43e08f/README.md#L53-L57)). The ranges don't tie them: neither app
  depends on the other or on `tor_ui`. Also inferred, not run: a wallet app 0.2.0, whose `~0.2.0`
  range admits backend 0.2.1, calls as `monero_wallet_ui`, which backend 0.2.1 refuses for every
  custodian and approver call.
- **Role gate is not a security boundary** against co-loaded modules (§4): the core is ungated
  (since 0.2.1 that includes `deleteWallet`), `configure` is ungated, `set_node_config` on the node
  module is ungated, `txHandle`s are sequential and receipt-free. Treat "a module that can reach
  `monero_wallet_core_module` while a wallet is open can spend it" as the threat model until
  upstream closes this.
- **A third-party send reaches the person only through `monero.wallet.review_send`**, asked by
  the module that prepared it (§6). Otherwise a prepared-but-unapproved send sits unseen and blocks
  every other send for up to 120 s. Since 0.2.1 only its requester or an approver can `cancel_send`
  it.
- The approver can still confirm **any** previewed send: `confirm_send` doesn't check the requester.
  Since 0.2.1 `send_status` and `list_sends` say who requested each send.
- **Sends wait for Tor.** In `identifying`, every open starts with a direct catch-up, and
  `prepare_send` answers `waiting_for_tor` until it ends; in `all`, until Tor is ready. With your
  own node and `servers`, the backend's pre-check passes (the route is direct), so a send can be
  built, previewed and confirmed and only then fail `waiting_for_tor:` at the commit when Tor is not
  ready; nothing is broadcast, and the send must be prepared again (from reading).
- With `servers`, the payment reaches your node only through the network. wallet2 marks it failed
  and frees its inputs if your node has not seen it 500 s after the send
  ([core README L120-122](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/README.md#L120-L122)).
- With `node` and `txProxy`, a payment the node cannot get to a Tor peer stays in its pool,
  reported as sent and shown pending, for up to 3 days; turning `txProxy` off sends it over the
  clearnet from your IP at the node's next start.
- Wallet2 binds its daemon at init: configure and reach the node **before** opening; node and
  "Use Tor for" changes are refused while a wallet is open; a wallet opened against a dead endpoint
  stays disconnected (the core doctest notes this).
- From reading (untested): on Tor, the core re-binds only when the node module hands back a
  different onion URL, not a different SOCKS port, so moving `tor_module`'s SOCKS port leaves an
  open wallet disconnected until it is reopened
  ([tick L480-510](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L480-L510)).
  `monerod_module` does follow a moved port.
- From reading (untested): the core calls `MONERO_Wallet_init` with an empty daemon username and
  password ([L668](https://github.com/logos-co/logos-monero-wallet-core-module/blob/77e558aa2fd4bf34c86038e8a1983c755a46714d/src/wallet_runtime.cpp#L668)),
  although `effective_node` now returns the stored login and the Node sheet offers one for your own
  node at an address. A node that requires a login answers the node module's checks but probably
  not wallet2.
- A 0.1.1 record whose saved proxy was `http://` or `https://` (accepted then) is no longer a valid
  "own Tor" (`socks5h://` only), so that network refuses to open until the proxy is changed
  (inferred from `normalize_proxy`).
- From reading: an unlock requested through `monero.wallet.unlock` opens the password sheet even
  while the network's "Connect to" question has not been answered (its Open button is not gated by
  that check, [QML L174, L2019-2028](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/qml/MoneroWalletView.qml#L174-L2028)),
  so the wallet opens under the default route.
- Upstream wording lags the code: `monero_wallet_cli`'s README still shows enrolling it with
  `configure` naming `monero_wallet_ui`
  ([CLI README L28-29](https://github.com/logos-co/logos-monero-wallet-cli/blob/2552c9a6be53c80f75917844ab701ff76f2badeb/README.md#L28-L29)). Against backend 0.2.1 that
  evicts the app's backend, as `configure` is total and, unlike `roles.json`, not renamed. Name
  `monero_wallet_ui_backend`, or run the hint the CLI prints, which restates the holders in force.
- `balances` = `"0"` with no wallet open; `""`/`busy` during builds. Never read busy as zero.
- `restoreHeight` must be a number; numbers in `priority`/`accountIndex`, strings for amounts.
- Default network is **stagenet**; mainnet requires a custodian `set_active_network("mainnet")`.
- `balance_changed` covers account 0 only; no account creation API; no sweep-all, multisig,
  tx proofs, integrated addresses or address book (per CLI README). Core accepts a `paymentId` on
  `create_transaction` but the backend's `prepare_send` does not forward it.
- `logosctl` daemon publishes every method reply on the module's channel: a `reveal_seed` reply is
  the seed; watch `monero_wallet_cli` only with `--event prompt`
  ([CLI README L99-101](https://github.com/logos-co/logos-monero-wallet-cli/blob/2552c9a6be53c80f75917844ab701ff76f2badeb/README.md#L99-L101)).
- The "no secret in a `.rep` PROP" rule for `monero_wallet_ui` is agreed but **not enforced** yet
  ([README L28-33](https://github.com/logos-co/logos-monero-wallet-ui/blob/f7ed5dfb219c4d66b713c3497c8b4cc1e24b63d2/README.md#L28-L33)).
- Core doc comments under-document `history()` (it also returns `coinbase`, `description`,
  `subaddrIndex`, `destinations`, `account`) and `subaddresses()` (also `label`).
- `monerod_module.rpcEndpoint(network)` returns the configured loopback URL whether or not the
  node is running that network; `node_health` / `local_node` tell you if it actually answers.
- Open: mempool visibility of incoming transfers in `history`; whether the `originModule` string
  passed to `lp_client_create` is checked against the caller's token (identity is host-pushed per
  token per logos-cpp-sdk `logos_caller.h`, but this was not traced end to end); the exact
  `module_data/` subpath per module instance; whether monero_c's wallet patches change wallet2's
  SSL autodetect.

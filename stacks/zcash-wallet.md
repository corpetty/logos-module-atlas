# Zcash wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`, 2026-12-11), catalog index 2026-12-19T10:20Z; zakurad_module 0.1.0 (`f7ca14c`), zakurad_ui 0.1.0 (`5d0d018`), zcash_node_module 0.2.2 (`bff0c4b`), zcash_wallet_backend 0.2.2 (`510e9c3`), zcash_wallet_cli 0.2.2 (`415de8a`), zcash_wallet_core_module 0.2.2 (`e35a68b`), zcash_wallet_ui 0.2.2 (`be28f14`), zebrad_module 0.2.2 (`f3a086d`), zebrad_ui 0.2.2 (`4b0dbbf`).

Nine catalog packages, none bundled in Basecamp 0.4.2. Seven were first published to the default
catalog on 2026-11-28 as unsigned `0.2.0` releases (logos-modules-release `89362e3`, tags
`<name>-v0.2.0`), the first version of any of them in a catalog. On 2026-12-14 all seven were
re-released as `0.2.1`, signed with Logos's current key (queued on 2026-12-10 in
[#169](https://github.com/logos-co/logos-modules-release/pull/169); logos-modules-release
`6908336`, tags `<name>-v0.2.1`). On 2026-12-18 the seven moved to `0.2.2`, and a second local
node, `zakurad_module` (Zakura), and its app `zakurad_ui` joined them at `0.1.0`, all signed with
the same key ([#181](https://github.com/logos-co/logos-modules-release/pull/181);
logos-modules-release `5c1d8e5`, tags `<name>-v0.2.2` and `<name>-v0.1.0`). Every pinned commit
was also its repository's HEAD on 2026-12-19. Written 2026-12-02 from the 0.2.0 source, brought up
to 0.2.1 on 2026-12-15 and to 0.2.2, with Zakura, on 2026-12-19 (what changed is below the
table), from the source at these commits:

| catalog name | repo @ pinned commit |
|---|---|
| `zcash_wallet_core_module` | [logos-zcash-wallet-core-module@e35a68b][core] |
| `zcash_wallet_backend` | [logos-zcash-wallet-backend@510e9c3][be] |
| `zcash_node_module` | [logos-zcash-node-module@bff0c4b][node] |
| `zebrad_module` | [logos-zebrad-module@f3a086d][zd] |
| `zebrad_ui` | [logos-zebrad-ui@4b0dbbf][zui] |
| `zakurad_module` | [logos-zakurad-module@f7ca14c][zk] |
| `zakurad_ui` | [logos-zakurad-ui@5d0d018][kui] |
| `zcash_wallet_ui` | [logos-zcash-wallet-ui@be28f14][ui] |
| `zcash_wallet_cli` | [logos-zcash-wallet-cli@415de8a][cli] |
| (build input) | [logos-zebra-nix@2fc3595][zebra-nix], pinned by zebrad_module's `flake.lock`; Zebra 8.0.0 per [zebrad_module #12][zd-12] |
| (build input) | [logos-zakura-nix@c01c80b][zakura-nix], pinned by zakurad_module's `flake.lock`; Zakura 1.10.0 from `zakura-core/zakura` ([zakura-src.nix L5-13][zakura-src]) |

**History.** The repositories were created on 2026-10-08 and reached the default catalog about
seven weeks later. Until then [gaps.md](../gaps.md) listed Zcash as not in the release (unreleased
repos at 0.1.0, no tags). The atlas first saw the packages on 2026-11-29, before Basecamp 0.4.0
shipped on 2026-12-01.

**What 0.2.1 changed.** The core, the node module, the CLI and `zebrad_module` change only their
version number, so the release could be signed. Both apps now run their backend as a core module
(`"backend": "module"`, which needs Basecamp 0.4.0 or later): `zcash_wallet_ui_backend` and
`zebrad_ui_backend`. They ask for and answer intents only through `intents_module`, no longer on
Basecamp's QML intent path, and fit a phone's width. The wallet backend admits the app's backend instead of its view (§4), so the wallet app
0.2.1 needs backend `~0.2.1`. The two apps build with logos-module-builder 0.4.0 (`c1572d8`); the
other five keep their builders (`3a64943`, 0.3.3, for the backend, node module and CLI; `76f0a7e`
for the core and `zebrad_module`). All seven lock logos-cpp-sdk `3bf5365`.

**What 0.2.2 changed.** NU8 and a second node. NU8 activates at mainnet block 3,685,000 and
testnet 4,726,000 ([network.rs L134-143][c-nu8]). `zcash_protocol` 0.11 has no NU8, so past that
block a 0.2.1 core would sign with NU7's branch ID and refuse every server reporting NU8's. No
`zcash_client_backend`/`zcash_client_sqlite` release builds on 0.12 yet, so the core now takes the
whole librustzcash cohort from one commit of its main branch, `3479db4` ([core #28][c-28]). Send
expiries and the migration guard stay below whichever of NU7 and NU8 comes next, and fees follow
the height's ZIP 317 marginal fee, 1,000 zatoshis per action since ZIP 2009 (§5). The node module
knows NU8's branch too ([#20][n-20]). `zebrad_module` moves to Zebra 8.0.0 (0.2.1 had 7.1.0, from
logos-zebra-nix `fce5335`), whose in-process node builds block templates on regtest only
([#13][zd-13]). The Zakura node is new: the core and the node module take `zakurad_module ~0.1.0`
as a second optional dependency, the node module and the backend add `set_local_node_module` and
`set_pruned_fallback`, the CLI relays both, and the wallet app offers Zebra or Zakura and a switch
for reading pruned history from public servers (§6). A new wallet is refused on a sync server
still catching up (§5). No builder changes: `zakurad_module` builds with `76f0a7e`, as the core and
`zebrad_module` do, and `zakurad_ui` with 0.4.0 (`c1572d8`), as the other two apps do. All nine
lock logos-cpp-sdk `3bf5365`.

## 1. Design in one paragraph

`zcash_wallet_core_module` (Rust) is a light client built on librustzcash, taken from one commit
of its main branch for NU8 (`zcash_protocol` 0.12). It is the only module that holds key
material: a 24-word phrase and a random database key, each sealed at rest with age's scrypt
recipient under the wallet password, and a SQLCipher wallet database and block cache
([README L3-22][c-readme-top]). It **answers only `zcash_wallet_backend`**: every method but
`version()` checks the host-attested caller name ([gate.rs][c-gate], [glue.rs L91-110][c-glue-gate]). Compact blocks download
on a **fixed grid** of 1,000-block chunks from the tip down, so the requests do not show where the
wallet's notes are; network calls go through the Tor that comes with Logos (`tor_module`, over IPC),
the user's own SOCKS proxy, or directly, as the route table says ([README L23-62][c-readme-sync]).
`zcash_wallet_backend` (Rust) is the coordinator every surface uses: two roles (custodian, approver),
one send at a time through **prepare → preview → approve with the password**, and the route table it
takes from `zcash_node_module` and hands to the core on each open ([README][be-readme]).
`zcash_node_module` (Rust) owns the lightwalletd server lists, the proxy, the per-network "Use Tor
for" setting and server health, and **fails closed**: no proxy, no route ([README L3-11][n-readme-top]).
`zebrad_module` (C++) runs Zebra in-process and serves its lightwalletd service over Logos IPC, not
a port ([README L3-6][zd-readme-top]). `zakurad_module` (C++) does the same for Zakura, a Zcash node
forked from Zebra, with pruned or archive storage ([impl.h L17-18][zk-h]); the user picks which
node the wallet reads (§6). `zcash_wallet_ui` (through its backend, the core module
`zcash_wallet_ui_backend`) and `zcash_wallet_cli` sit on the backend; `zebrad_ui` and `zakurad_ui`
manage the nodes.
Approval governs **signing**: a preview is built without keys, and the phrase is decrypted only
when an approver passes the password ([send.rs L1-2][c-send-head]). The
stack does **not** use `signer_manager_module` or `keystore_module` (§4).

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `zcash_wallet_core_module` | core / cdylib (Rust) | librustzcash engine: jobs, sync, proposals, signing, ZIP 318 migration, reveal | **Yes**: sealed phrase and database key on disk; phrase decrypted per signing; password transiently | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0`, `zakurad_module ~0.1.0` |
| `zcash_wallet_backend` | core / cdylib (Rust) | roles gate, send state machine, job tracking, event relay, route hand-off | No (passwords pass through as call arguments, zeroized; never stored) | `zcash_wallet_core_module ~0.2.0`, `zcash_node_module ~0.2.0` |
| `zcash_node_module` | core / cdylib (Rust) | server presets and lists, proxy, Use Tor for, chain source, which local node, the pruned-history switch, route table, health polled every 60 s | No (no server credentials are supported) | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0`, `zakurad_module ~0.1.0` |
| `zebrad_module` | core / universal (C++) | Zebra 8.0.0 in-process via `libzebrad_c`; `grpc()` and `rpc()` over IPC; config, start, stop, status, log | No | none |
| `zakurad_module` | core / universal (C++) | Zakura 1.10.0 in-process via `libzakurad_c`, pruned (default) or archive; `grpc()` and `rpc()` over IPC; config, start, stop, offline `pruneState`, status, log | No | none |
| `zcash_wallet_ui` | ui_qml, `"backend": "module"` | the wallet app; its backend `zcash_wallet_ui_backend` is the default custodian and approver, answers `zcash.wallet.unlock` and `zcash.accounts.manage` (handoff), and asks for `zcash.node.configure`, `zcash.zakura.configure` and `tor.manage`, all through `intents_module` | No (passwords, phrase and keys are SLOT arguments and return values only) | `zcash_wallet_backend ~0.2.1`; `interface_dependencies` `intents` |
| `zebrad_ui` | ui_qml, `"backend": "module"` | the Zcash Zebra Node app; provides `zcash.node.configure` (handoff), answered only by its backend `zebrad_ui_backend` through `intents_module` | No | `zebrad_module ~0.2.0`; `interface_dependencies` `intents` |
| `zakurad_ui` | ui_qml, `"backend": "module"` | the Zcash Zakura Node app: storage mode, offline pruning, P2P stack, optional TCP listeners, log; provides `zcash.zakura.configure` (handoff), answered only by its backend `zakurad_ui_backend` through `intents_module` | No (the JSON-RPC cookie stays in the node's cache directory) | `zakurad_module ~0.1.0`; `interface_dependencies` `intents` |
| `zcash_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; needs roles to do anything gated | No (secrets via `@file`, scrubbed after the call) | `zcash_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. The derived `.lidl` of the four Rust modules
prints `depends []` even though `metadata.json` declares dependencies; read `metadata.json`
([core L12-22][c-meta], [node L12-18][n-meta]). Every range is `~0.2.0`, except the wallet app's
`zcash_wallet_backend ~0.2.1` and `zakurad_module ~0.1.0` (optional for the core and the node
module, required by `zakurad_ui`). Every package they name is at its latest release, signed:
`0.2.2` (`tor_module` too) or, for `zakurad_module`, `0.1.0`, so the ranges resolve. `tor_module`
is a [platform](platform.md) package from the same catalog. `optional_dependencies` are loaded with the module when installed and offered pre-ticked by
Basecamp's install dialog ([guides/calling-official-modules.md](../guides/calling-official-modules.md#optional-dependencies-at-install-and-load));
the registry's `requiredBy` does not list optional dependents, so `zebrad_module` shows only
`zebrad_ui` there, and `zakurad_module` only `zakurad_ui`.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["zcash_wallet_ui (ui_qml)<br/>backend zcash_wallet_ui_backend:<br/>custodian + approver"] -->|calls| BE["zcash_wallet_backend<br/>roles, send SM, jobs"]
  CLI["zcash_wallet_cli (core)"] -->|calls| BE
  X["third-party module"] -->|"prepare_send, reads"| BE
  BE -->|"start_job, reads<br/>(the only caller admitted)"| CORE["zcash_wallet_core_module<br/>librustzcash, SQLCipher<br/>SEALED PHRASE + DB KEY"]
  BE -->|"route_table, settings<br/>(only writer admitted)"| NODE["zcash_node_module<br/>servers, Use Tor for, health"]
  CORE ==>|"gRPC as HTTP/2 requests over IPC"| TOR["tor_module (platform)<br/>Arti in-process"]
  NODE ==>|"health checks over IPC"| TOR
  TOR ==> LWD[("public lightwalletd<br/>zec.rocks, Stardust, ...")]
  CORE ==>|"direct TLS: sync + tip in 'identifying',<br/>LAN servers, servers set to skip Tor"| LWD
  CORE -.->|"optional dep: grpc()"| ZD["zebrad_module<br/>Zebra in-process"]
  NODE -.->|"optional dep: status()"| ZD
  ZUI["zebrad_ui (ui_qml)"] --> ZD
  WUI -.->|"intent via intents_module: zcash.node.configure"| ZUI
  WUI -.->|"intent via intents_module: tor.manage"| TUI["tor_ui (platform)"]
  CORE -.->|"optional dep: grpc()"| ZK["zakurad_module<br/>Zakura in-process,<br/>pruned or archive"]
  NODE -.->|"optional dep: status()"| ZK
  KUI["zakurad_ui (ui_qml)"] --> ZK
  WUI -.->|"intent via intents_module: zcash.zakura.configure"| KUI
  ZD ==>|"P2P, no Tor"| PEERS[("Zcash peers")]
  ZK ==>|"P2P, no Tor"| PEERS
```

The backend fetches the route table from the node module and passes it inside each create, restore
and open job; the core does not call the node module ([backend glue.rs L217-220, L253-277][be-glue-routes]).
A local node is the pseudo-server `logos://zebrad_module` or `logos://zakurad_module`, reached
through that module's `grpc()` ([model.rs L132-138][be-model-local], [core glue.rs L294-352][c-glue-zebrad]).

## 4. Who holds keys, and what is gated

**Secrets.** The core keeps, per wallet, `wallet.json` (public metadata), `seed.age` and `dbkey.age`
(age scrypt, about 1 s of work per attempt), and the SQLCipher `wallet.db` and `cache.db`
([wallet.rs L32-36][c-wallet-files], [keys.rs L1-5, L68-81][c-keys], [storage.rs L17-29][c-storage]).
Opening a wallet unseals the database key, and the phrase only when a database migration needs the
seed. The phrase is unsealed for `sign_and_send`, `sign_migration` and `reveal_seed`, and dropped
right after ([engine.rs L588-647][c-engine-sign]). Changing the password rewrites the two `.age`
files; the database is not re-keyed. `reveal_seed(password)` returns the phrase; `export_viewing_key(password)`
returns the account's Unified Full Viewing Key. No method returns a spending key
([engine.rs L758-777][c-engine-reveal]). The backend caches no password and zeroizes the strings it
relays ([backend glue.rs L1-5][be-glue-head]).

**No signer manager, no keystore.** No module of this stack depends on `signer_manager_module` or
`keystore_module`, and no source file calls them. The UI vendors the account kit but uses only its
`PhraseGrid` ([UI README L26-31][ui-readme-home]). Unlike the [EVM](evm-wallet.md) and Bitcoin
wallets, which sign through the signer manager (see [key-custody.md](key-custody.md)), the Zcash
core derives its spending key from its own phrase (BIP 39, empty passphrase, 24 words only) at each
signing ([keys.rs L35-58][c-keys-phrase], [send.rs L345-387][c-send-sign]). Consequences:

- The Zcash wallet has its own recovery phrase and its own password, separate from the Logos
  keystore. Its accounts do not appear in the signer manager's roster or the Signer app.
- No hardware signer: Keycard, Keycard Shell and other signer-manager signers cannot sign Zcash.
- The approval factor is the **wallet password**, not an approval flow in a signer UI. The
  approver role decides who may submit a password; the password decides whether the core signs.
  Approval signs the stored proposal, never a rebuilt one ([engine.rs L1009-1016][c-engine-signcmd]).
- Who can trigger a send: **any named module** can request one (`prepare_send`); only a module
  holding the **approver** role **and** passing the right password can sign it. By default only
  the wallet app's backend, `zcash_wallet_ui_backend`, holds the role, and the app gets the
  password from the user each time.

**Caller identity.** The core, the node module and the backend read the host-pushed caller
(`logos_rust_sdk::current_caller()`). The backend admits only a plain `Module(name)` to a role or to
`prepare_send`; the host anchor (`logosctl`) and `Derived`/`Operator` callers are refused
([gate.rs L22-43, L211-214][be-gate-caller]). `caller_identity()` reports what you authenticated as.

**Three gates, not one.**

| module | who may call | how |
|---|---|---|
| `zcash_wallet_core_module` | `zcash_wallet_backend` only (every method but `version()`, reads included) | `callers.json` in its persistence directory can widen it, for tests; an unreadable file admits nobody ([gate.rs L1-48][c-gate]) |
| `zcash_node_module` | reads open; `route_table` to the backend and core; every setter to the backend only | `callers.json` can add callers; an unreadable file leaves the defaults ([gate.rs L1-56][n-gate], [glue.rs L115-186][n-glue-gates]) |
| `zcash_wallet_backend` | role gate below | `roles.json` |
| `zebrad_module` | **anyone**, host anchor included: `configure`, `start`, `stop`, `grpc`, `rpc` | 0.2.0 removed the last check, on `grpc()`; "configure, start and stop were never gated" ([commit ab43ad3][zd-open], [README L113-115][zd-readme-ipc]) |
| `zakurad_module` | **anyone**, host anchor included: `configure`, `start`, `stop`, `pruneState`, `grpc`, `rpc` | no caller check anywhere in the module ([impl.cpp][zk-impl]); read from the source, not run |
| `zcash_wallet_cli` | anyone | no caller check; relays with its own identity |

**Backend roles** ([gate.rs L160-214][be-gate-lists], [README L7-33][be-readme-roles]):

| gate | methods | default holders |
|---|---|---|
| custodian | `configure`, `create_wallet`, `restore_wallet`, `open_wallet`, `change_password`, `reveal_seed`, `export_viewing_key`, `set_active_network`, `set_servers`, `apply_preset`, `set_proxy`, `clear_suspect`, `watch_servers`, `set_local_node`, `set_local_node_module`, `set_pruned_fallback`, `set_chain_source`, `set_own_server`, `set_local_sends`, `set_tor_use` | `["zcash_wallet_ui_backend"]` |
| approver | `approve_send`, `approve_migration` (both take the password) | `["zcash_wallet_ui_backend"]` |
| either role | `close_wallet`, `new_address`, `prepare_shielding`, `prepare_migration`, `pause_migration`, `resume_migration`, `cancel_migration` | |
| any named module | `prepare_send`; `cancel_send` of its own request (an approver may cancel any) | |
| ungated | `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `sync_status`, `balances`, `receive_info`, `address_valid`, `history`, `servers`, `server_health`, `local_node`, `tor_use`, `send_status`, `list_sends`, `migration_status` | |

Refusals are exactly `{"ok":false,"error":"not authorized"}`. **`configure` needs the custodian
role**, is total (a role not named is held by nobody) and is saved to `roles.json`, which is read at
load: absent means the defaults, unreadable means nobody ([gate.rs L96-149][be-gate-roles],
[glue.rs L523-541][be-glue-configure]). Since 0.2.1 the defaults name the app's backend, and the
app's view, `zcash_wallet_ui`, is refused like any other caller. A `roles.json` saved before that
names `zcash_wallet_ui`; it is read as naming `zcash_wallet_ui_backend`, and the module logs the
file's path, so an upgraded device keeps its roles. The Monero backend's `configure` is still
ungated (its [contract](../modules/monero_wallet_backend/monero_wallet_backend.lidl) says so).

**Which node, and pruned history (0.2.2).** Choosing the local node (`set_local_node_module`) and
letting public servers serve what a pruned node dropped (`set_pruned_fallback`) are custodian
calls in the backend and backend-only in the node module ([glue.rs L719-731][be-glue-node],
[node glue.rs L152-158][n-glue-node]). The switch is off by default, because those reads name the
wallet's transparent addresses ([store.rs L39-45][n-store-node]). Turned on, it widens who sees
what: with a pruned Zakura as the source, the public servers in the list, reached through the
proxy, are asked for the blocks below the node's oldest one, for transactions there, and for the
wallet's transparent addresses, every one of them, since a pruned Zakura keeps no
transparent-address index (§6). Keys do not move: neither node holds key material, and no secret
crosses anything new.

**Receipts and ids.** Core jobs return `{jobId, receipt}`; the receipt is compared in constant time
on every `job_status`/`job_result`/`ack_job`/`cancel_job` ([jobs.rs L84-86][c-jobs]). The backend
hides receipts and exposes its own `bN` job ids and `sN` send ids. Both are readable by anyone, and
a `bN` result can be read by any caller; no job result carries a secret (`reveal_seed` is a direct
call, not a job) ([model.rs L28-80][be-model-jobs]).

**Inter-module access.** Basecamp 0.4.2's `--access-policy` is still **off by default**: any loaded
module may call any other, except `package_manager` and `package_downloader`
([Basecamp README L439-452][bc-policy]). The core's and node module's own caller checks hold either
way. An app's backend running as a core module is the other exception: only its own view, `core`
and `intents_module` may call `zcash_wallet_ui_backend`, `zebrad_ui_backend` or `zakurad_ui_backend`
([platform.md](platform.md)), so another module can't drive the role holder's slots.

**What a malicious (or buggy) co-loaded module can do today:**
- Request sends. Its request takes the backend's **single** send slot, and the wallet app opens
  the review for it, marked `Requested by <module name>` (§10). A user who approves out of habit
  pays it.
- Read everything ungated: balances, the current addresses, full history with memos, and every
  send's preview and result through `send_status`/`list_sends`, whoever requested it. For a
  shielded wallet this is the main leak.
- Drive `zebrad_module`: stop or restart the node, change its `cacheDir`, or set
  `exposeLightwalletd` to any `host:port` (no address check in [configure L232-261][zd-configure]),
  which opens Zebra's unauthenticated lightwalletd port on the next start.
- Drive `zakurad_module` the same way: stop it, prune it (`pruneState`, while it is stopped),
  switch it between pruned and archive or change `txRetention`, or set `exposeIndexer` (Zakura's
  indexer gRPC, which its app says has no TLS and no authentication) or `exposeJsonRpc` to any
  address; `configure` checks neither address ([impl.cpp L231-275][zk-configure],
  [Main.qml L75-79][kui-ports]). Read from the source, not run.
- Use `zcash_wallet_cli` as a confused deputy once an operator enrolled it: it relays custodian
  calls for whoever calls it, so the caller can change servers, proxy, Use Tor for, the local
  node and the pruned-history switch without a password. Sends and secrets still need the password.
- It **cannot** call the core, change the node module's settings, or reassign roles, and it
  cannot sign without the password. The password check is one age scrypt decryption, so guessing
  costs about a second a try; no attempt limit was found.

## 5. Flows (backend API unless noted)

Every method returns a JSON string, `{ "ok": true, ... }` or `{ "ok": false, "error" }`. Amounts are
**zatoshis as JSON numbers** (1 ZEC = 10^8). The backend has no ZEC formatting method; the UI
formats. Full signatures: [glue.rs L20-129][be-glue-trait] and the [contract](../modules/zcash_wallet_backend/zcash_wallet_backend.lidl).

**Networks.** `list_networks()` → `{networks: ["mainnet","testnet"], active}`, plus `regtest` only
when a test harness puts `regtest.json` in the persistence directory. The active network **defaults
to `mainnet`** ([glue.rs L163-173][be-glue-default]); `set_active_network(n)` is custodian-only,
refused while a wallet is open ("close the wallet first"), and saved in `settings.json`.

**Node first.** While the node module's `torUseChosen` is false for the active network, the wallet
app shows "Set up Node" and holds Create, Restore and Open (and an unlock another app asked for)
until the user saves a Use Tor for choice ([UI README L34-42][ui-readme-node]). This gate is in the
UI only; the backend does not enforce it.

**Create** (custodian): `create_wallet(name, password)` → `{jobId:"bN"}`. The core asks a sync
server for the tree state at the 1,000-block grid line at least 100 blocks below the tip, so every
wallet created in that window asks for the same one, then generates a 24-word phrase, seals it and
opens the wallet ([engine.rs L461-486][c-engine-create]). Since 0.2.2 a server whose own estimate
of the network tip runs more than 1,000 blocks past its tip counts as still syncing and is skipped,
so a new wallet is never started below the real tip, and a pruned node's missing blocks are never
needed; with the local node as the only source, create fails with "your node is still syncing
(block … of about …)" ([fetch.rs L32-41, L208-216][c-fetch-syncing]). Names are letters, digits,
`-` and `_`, at most 64; an existing name fails.

**Restore** (custodian): `restore_wallet('{"name","password","phrase","birthdayHeight":<number>}')`
→ job. The phrase must be 24 English words; 12 and 18 are refused. The scan starts from the bundled
checkpoint at or below `birthdayHeight` (one every 10,000 blocks; mainnet entries agree across two
operators), so no server learns the birthday; below the first checkpoint it starts at Sapling
activation ([checkpoints.rs L66-75][c-checkpoints], [README L63-65][c-readme-restore]).

**Open / close.** `open_wallet(name, password)` (custodian) → job. The core first **closes any wallet
already open** without asking, unseals the database key, applies any `zcash_client_sqlite` migrations
the database lacks, and starts sync ([engine.rs L493-539][c-engine-open]). Routes are taken at open:
server and Tor changes apply at the next open. `close_wallet()` (either role) → job.
`job_status("bN")` → `{jobId, kind, state: queued|running|done|failed|cancelled, result?, error?}`;
open-like results are `{name, network, birthdayHeight, accountUuid}`. One account per wallet: the
core ignores its `account` arguments.

**Sync and status.** `wallet_status()` → `{open, name?, network?, accountUuid?, birthdayHeight?}`.
`sync_status()` → `{sync: {state, tip, birthday, fullyScanned, blocksFetched, blocksScanned,
outputsScanned, downloadsInFlight, detailsPending, etaSecs, blocksLeft, chunksCached, lastError,
crossCheck}}` ([driver.rs L122-142][c-progress]). The tip is polled every 30 s (5 s for the local
node or a LAN server).

**Balances.** `balances()` → `{ready, chainTip, fullyScanned, pools: {ironwood, sapling, orchard,
transparent}, shielded, orchardToMigrate, transparentAddresses, shieldingThreshold, total}`. Each
pool is `{spendable, pendingChange, pendingSpendability, total, uneconomic}`. `shielded` is Ironwood
plus Sapling; Orchard is spend-only after NU6.3 and reported as `orchardToMigrate`; transparent
funds are listed per address ([engine.rs L802-848][c-engine-balances]). With no wallet open it
answers `{ok:false, error:"no wallet is open"}`.

**Pools.**

| pool | a send spends it | notes |
|---|---|---|
| Ironwood (NU7) | first | change always goes to Ironwood; counted in `shielded` |
| Sapling | second | counted in `shielded` |
| Orchard | last | spend-only after NU6.3; reported as `orchardToMigrate` and moved by the ZIP 318 migration |
| transparent | **never** | received at the current transparent address; shield it first |

A proposal spends from one shielded pool; spending from several reveals amounts and needs
`allowMixedPools: true` (ZIP 315), else it fails `needs_mixed_pools: ...`
([send.rs L252-278][c-send-propose]).

**Receive.** `receive_info()` → `{unified, transparent}`: the current **shielded-only** Unified
Address, and the lowest unused transparent address, replaced once it is paid
([engine.rs L690-710, L850-865][c-engine-addresses]). `new_address()` (either role) → a new
diversified shielded address. `address_valid(text)` → `{valid, kind: unified|sapling|transparent|tex,
shielded, receivers?}` or `{valid:false, reason}`.

**Send** ([README L35-48][be-readme-sends], [glue.rs L790-867][be-glue-send], [send.rs L280-329][c-send-preview]):
1. `prepare_send('{"recipients":[{"address":"u1...","amount":100000,"memo":"..."}]}')` or
   `prepare_send('{"uri":"zcash:..."}')` (ZIP 321), optional `"allowMixedPools": true` →
   `{requestId:"sN"}`. Any named module. Memos go only to shielded recipients, at most 512 bytes.
   **One open send per backend**: anything `preparing|previewed|signing` blocks the next
   ("send sN is still open").
2. The core builds an unsigned proposal, waiting up to 30 s for blocks it already knows of to be
   scanned. `send_status(sN)` → `{requestId, state, requester, preview, result, error, ttlSecs}`.
   `preview = {recipients: [{address, amount, pool, uneconomic, memo}], fee, change, spentFrom, steps,
   targetHeight, expiryHeight, amountMadePublic, network, ttlSecs}`. Fees are ZIP 317's marginal fee
   at the target height, per action: 1,000 zatoshis since ZIP 2009 (mainnet block 3,590,000; 5,000
   before). A transparent recipient output worth no more than that is `uneconomic`: wallets leave
   it out of their balance ([send.rs L163-167][c-send-uneconomic]).
3. `approve_send(sN, password)` (approver), within **120 s** of the preview → `signing`. The core
   checks the Sapling parameters against `zcash_proofs`' hashes, proves, signs with an expiry of 40
   blocks before NU7 or 120 from it on, never past the block before the next upgrade (NU7 or NU8;
   refused within 3 blocks of either), and broadcasts each
   transaction on a fresh circuit, trying the broadcast servers in order. Within two minutes
   another server must know the transaction, or it is sent there too
   ([engine.rs L588-647][c-engine-sign], [send.rs L34-38, L209-225][c-send-expiry]).
4. → `sent` only if every transaction was accepted; else `failed` with per-transaction results;
   `unknown` if the core stopped answering mid-broadcast. A wrong password also ends the send as
   `failed` (from reading `settle_send`, [glue.rs L356-387][be-glue-settle]): prepare it again.
5. `cancel_send(sN)` by the requester or an approver while `preparing`/`previewed`.

States: `preparing | previewed | signing | sent | failed | expired | cancelled | unknown`.

**Shielding** (either role): `prepare_shielding(address)` shields everything at one transparent
address, never several in one transaction (ZIP 315); `""` proposes one transaction per address above
0.001 ZEC, and after the first each goes out 2 to 10 minutes apart on its own circuit. Reviewed and
approved through `send_status`/`approve_send` ([send.rs L115-161][c-send-shield]). The app shields one
address at a time. From reading, the `""` form has two rough edges: the scheduled transactions are
held only in memory until they go out, and the backend marks the request `failed` even when the
first transaction was accepted, because scheduled entries carry `accepted: null`
([engine.rs L601-617][c-engine-spaced], [glue.rs L367-375][be-glue-settle-sent]).

**Orchard → Ironwood (ZIP 318).** `prepare_migration("private")` → job whose result is
`{planId, preview}` with the schedule, fees, amounts made public, `crossesUpgrade` and
`upgradeHeight` (since 0.2.2; `crossesNu7` stays) and a `digest`.
`approve_migration(planId, digest, password)` signs **every transaction of the run at once**; the
core then proves and broadcasts them on schedule, every 30 s while synced, without asking again
unless a transfer expires or the run must be re-planned (`needsApproval`). A run that would still be
broadcasting when the next upgrade, NU7 or NU8, activates is refused, and the app's review names
that upgrade ([migration.rs L56-62][c-migration-next], [QML L3167-3178][ui-qml-upgrade]). `pause_migration`, `resume_migration`, `cancel_migration` (either
role); `migration_status()`. `prepare_migration("now")` instead files a send request that moves all
Orchard funds in one transaction, the whole amount public ([migration.rs L1-6, L124-152][c-migration],
[glue.rs L880-898][be-glue-migration]).

**History.** `history(page)` → `{page, pageSize: 25, rows}`, newest first. Row: `txid, kind
(received|sent|shielded|migration), height, pending, expired, expiryHeight, time, delta, fee, pools,
memos, sentToOthers, sentToSelf, shielded, from, to, toSelf, receivedNotes, amountMadePublic`
([history.rs L143-164][c-history]). A `received` row does not say which of the wallet's addresses
received it.

**Secrets** (custodian, all take the password): `reveal_seed` → `{phrase}`; `export_viewing_key` →
`{ufvk}`; `change_password(old, new)` → job.

**Not offered:** viewing-key import or watch-only wallets (restore takes a phrase only), unsigned
transaction or PCZT export, raw-transaction broadcast, more than one account, and a mempool reader
(no caller of a mempool stream was found, so incoming payments are expected to appear once mined;
unverified by running).

## 6. Servers, Tor and the local nodes

**Presets** ([node README L13-27][n-readme-presets], [servers.rs L84-103][n-servers]):

| preset | mainnet | testnet |
|---|---|---|
| `two-operators` (default) | `zec.rocks` and `us.zec.stardust.rest` enabled; `na`/`sa`/`eu`/`ap.zec.rocks`, `eu.zec.stardust.rest` and Cake Wallet's `zec-node.cakewallet.com` listed, off | `testnet.zec.rocks` and ZombieCash's `tl.ombie.cash` enabled; ZombieCash's onion service listed, off |
| `single` | `zec.rocks` | `testnet.zec.rocks` |
| `custom` | the user's list (`set_servers`) | the user's list |

A server is `https://host:port`, a v3 onion service `http://<onion>:port`, or a server on the
user's own network (loopback, private, CGNAT, link-local, or a `.local`/`.lan`/`.home.arpa`/`.internal`
name that resolves only to such addresses).

**Use Tor for**, per network ([node README L29-55][n-readme-toruse]):

| mode | direct | through Tor |
|---|---|---|
| `all` | LAN servers; https servers the user set to skip Tor | everything else |
| `identifying` (**default**) | `sync` and `tip`: compact blocks, tree states, subtree roots, tips | `details`, `taddr`, `broadcast`, `mempool`, health checks |
| `none` | every https server | nothing; onion services off; `tor_module` never asked |

A fresh install starts at `identifying` ([store.rs L271-280][n-store-toruse]), and the app preselects
it at the Node first step. So by default **blocks download directly**, not over Tor, which is
narrower than the core's catalog description ("sync over Tor"). The app states the cost: the sync
server and the internet provider see that this IP uses a Zcash wallet and when it is open, and the
sync server can tell roughly when the wallet was created, within about a day for a new wallet and
about nine days for a restored one ([QML L203-224][ui-qml-toruse]). With two operators enabled,
blocks come from the first, lookups go to the other over Tor, sends try the other first, and the
other checks the first's chain; with one operator, that operator sees both sides
([engine.rs L145-179][c-engine-split]). `set_tor_use` is refused while a wallet is open or opening.

**The fixed download grid** ([README L34-44][c-readme-grid], [cache.rs L16-21][c-grid]). Downloads and
tree states follow 1,000-block grid lines whatever the wallet holds. Chunks are fetched from the tip
down, 50 blocks a call, each chunk on its own circuit when it goes through Tor; a timed-out call is
retried on a fresh circuit, in halves. Tree states are fetched only at grid lines, and a scan that
starts mid-chunk advances the state through cached blocks. Each chunk must continue the tree state
below it. Transaction lookups go to a random server on a fresh circuit after a random 0-20 s delay,
plus up to 60 s more while sync goes direct ([enhance.rs L1-38][c-enhance]). What the grid hides is
which blocks matter to the wallet; it does not hide the IP when blocks download directly.

**Cross-check.** Every 2 minutes another operator's server compares the block at the lower of the
two tips with the chain the wallet reads (the local node's, or the sync server's); two mismatches in
a row set `lastError` ([README L45-48][c-readme-crosscheck]).

**Which Tor.** The proxy `tor` (default) is `tor_module` over IPC: each gRPC call is one HTTP/2
request it makes, with its own isolation key, and it does the TLS; no SOCKS port is involved
([core glue.rs L225-292][c-glue-tor]). The alternative is the user's own `socks5h://host:port`. The
node module polls Tor's state only while a watched network uses it
([node README L110-130][n-readme-tor]). See [platform.md](platform.md) for `tor_module` and `tor_ui`.

**Fail-closed.**
- The node module routes only servers that can be dialled as configured. With no proxy, only LAN
  servers have a route; otherwise `route_table` answers `no proxy is set`
  ([node.rs L296-337][n-route-table]).
- The backend refuses a route table that still needs a proxy with none set
  ([model.rs L140-170][be-model-routes]).
- The core refuses plain-http servers that are neither onion nor LAN, a `directFor` class other than
  `sync`/`tip`, an onion service marked direct, and a remote server that must go through Tor when
  the proxy is `direct` or does not parse, the pruned-history servers included
  ([engine.rs L82-143][c-engine-config]). A LAN name must
  resolve only to LAN addresses, a direct dial is https only, and an unreachable built-in Tor is an
  error, never a fallback to direct ([client.rs L185-249][c-connect]).
- With a local node as source, reads never fall back to public servers, with one exception: history
  a pruned Zakura dropped, once the user allows it (below).

**Where the chain comes from** ([node README L57-85][n-readme-source]): `public` (the list, as Use
Tor for says), `local` (a node in Logos over IPC, `set_local_node(true)`), or `own` (the user's
lightwalletd, `set_own_server({url, tor, label?})`). For `local` and `own`, `set_local_sends`
chooses `servers` (default: sends, the follow-up check, the cross-check and health checks all go
through Tor whatever Use Tor for says) or `node` (no public server is contacted; the node's peers
can tell this computer sent it). Since 0.2.2, picking Your own node in the app saves In Logos at
once, whether or not a node runs this network; until one does, the wallet waits for it
([UI README L46-48][ui-readme-inlogos]).

**Zebra or Zakura.** `set_local_node_module` picks the node `local` reads: `zebrad_module`,
`zakurad_module`, or `""` for Auto, the default. In Auto, the route table takes Zebra if the last
check found it running this network, else Zakura if it found that, else Zebra
([node.rs L339-353][n-active]). The check is `local_node`, which asks both modules at once and
reports both under `nodes`; a module found not loaded is asked again only after 30 s. It runs when
something reads `local_node`, as the app does while its Node sheet is open, so in Auto a node
started elsewhere is noticed there ([node.rs L1012-1021][n-auto]; inferred from the source, not
run). The core reaches the chosen node at `logos://zebrad_module` or `logos://zakurad_module`
([ipc.rs L14-30][c-ipc]). The app's Node sheet offers Provider: Auto, Zebra or Zakura, names the
node in its lines, and its Open button asks `zcash.node.configure` or `zcash.zakura.configure`
([QML L1151-1173][ui-qml-provider], [L855-860][ui-qml-manage]). Both nodes can run at once:
Zakura's default ports avoid Zebra's ([impl.h L17-18][zk-h], [impl.cpp L192-215][zk-defaults]).

**Pruned history.** A pruned Zakura keeps the latest `txRetention` blocks (10,000 by default, the
least allowed on mainnet and testnet) and answers older blocks and transactions with "… pruned
below retention window" ([impl.cpp L127-129][zk-retention],
[methods.rs L580-585, L817-821][zakura-pruned]). With checkpoint sync, Zakura's default, it also
keeps no transparent-address index and refuses those lookups ([error.rs L355-370][zakura-taddr]).
The node module copies `pruned` and `lowestRetainedHeight` from the node's status at that last
check into the route table. With `set_pruned_fallback(true)` (off by default) and sends through
`servers`, it also adds the usable public servers as `fallbackSync`, `fallbackDetails` and
`fallbackTaddr`, none of them direct: they go through the proxy, or are LAN servers
([node.rs L355-403][n-local-routes]). The core then fetches the chunks below the node's oldest
block from them, on the same grid; retries there any call the node refused as pruned; and looks up
the wallet's transparent addresses there ([driver.rs L361-393, L546-680][c-driver-pruned],
[L898-983][c-driver-enh]). Each lookup takes a fresh circuit to a random server but skips the
0-20 s delay, which applies only when the first server is not a local node. With the switch off,
those reads fail and `lastError` asks the user to allow the public servers for pruned history.
So on a pruned Zakura, a restored wallet older than the window, and any transparent payment,
needs the switch; Zebra and an archive Zakura keep everything (inferred from the source, not run).
The app shows the oldest block kept, the switch, and that those servers see the transparent
addresses looked up and the transactions fetched ([QML L1187-1214][ui-qml-pruned]).

**The local nodes.** Both run in-process: no subprocess, and no lightwalletd or RPC port by
default. Each reaches its peers without Tor and listens for them on every interface (on mainnet,
`[::]:8233` for Zebra and `[::]:8234` for Zakura) ([zebrad impl.cpp L198-200][zd-listen],
[impl.cpp L192-215][zk-defaults]). `grpc(path, bodyBase64)` forwards one lightwalletd call;
`rpc(method, paramsJson)` forwards one JSON-RPC call from an allowlist (including
`sendrawtransaction`, `getaddressutxos`, `getaddresstxids`, `getrawtransaction`; never `stop`)
([README L45-71][zd-readme-calls], [rpc.rs L25-70][zk-rpc]).
- **Zebra** ([zebrad README][zd-readme]), 8.0.0. A mainnet node keeps about 300 GB
  ([zebrad_ui README L13-26][zui-readme]). `exposeLightwalletd` and `exposeJsonRpc` are off by
  default; the lightwalletd port has no TLS and no authentication ([README L117-128][zd-readme-expose]).
- **Zakura** ([impl.cpp][zk-impl]), 1.10.0, a Zcash full node forked from Zebra
  ([Zakura README L21-23][zakura-readme]), built as `libzakurad_c` by logos-zakura-nix with its own
  in-memory CompactTxStreamer ([mod.rs L1][zakura-lwd]). Storage is `pruned` (default) or `archive`
  (300 GB or more, the app says: [Main.qml L412-417][kui-notice]). `pruneState(network, dryRun)`
  prunes the database offline and is refused unless the node is stopped
  ([impl.cpp L366-387][zk-prune], [lib.rs L594-603][zakura-prune]). `p2pStack` is `legacy` by
  default; `dual` and `zakura` add Zakura's own P2P listener (`0.0.0.0:8235` on mainnet).
  `exposeIndexer` (Zakura's indexer gRPC) and `exposeJsonRpc` are off by default; setting either
  turns on cookie authentication, but the app says only JSON-RPC needs the cookie: the indexer port
  has no TLS and no authentication ([impl.cpp L286-329][zk-toml], [Main.qml L75-79][kui-ports]).
  Read from the source, not run.

## 7. The contracts

| module | contract | notes |
|---|---|---|
| `zcash_wallet_core_module` | [lidl](../modules/zcash_wallet_core_module/zcash_wallet_core_module.lidl) | callable by the backend only; `start_job` kinds and params in its description |
| `zcash_wallet_backend` | [lidl](../modules/zcash_wallet_backend/zcash_wallet_backend.lidl) | the API to code against |
| `zcash_node_module` | [lidl](../modules/zcash_node_module/zcash_node_module.lidl) | reads callable by anyone; events `server_health_changed(network, payload)`, `routes_changed(network)` |
| `zebrad_module` | [lidl](../modules/zebrad_module/zebrad_module.lidl) | camelCase (`getConfig`, `logTail`, event `zebradStateChanged`) |
| `zakurad_module` | [lidl](../modules/zakurad_module/zakurad_module.lidl) | camelCase, as `zebrad_module` plus `pruneState(network, dryRun)`; event `zakuradStateChanged`; `status()` adds `storageMode`, `pruned`, `lowestRetainedHeight`, `diskUsageBytes`, `p2pStack` ([lib.rs L573-580][zakura-status]) |
| `zcash_wallet_cli` | [lidl](../modules/zcash_wallet_cli/zcash_wallet_cli.lidl) | mirrors the backend, but names `new_address` as `address_new`; event `job_settled` |
| `zcash_wallet_ui`, `zebrad_ui`, `zakurad_ui` | `.rep` in [interface.rep](../modules/zcash_wallet_ui/interface.rep), [interface.rep](../modules/zebrad_ui/interface.rep), [interface.rep](../modules/zakurad_ui/interface.rep) | UI-internal: between each view and its backend module, which only that view, `core` and `intents_module` may call; secrets cross as SLOT arguments and return values, never PROPs, and CI checks it ([UI .rep L1-2][ui-rep]); the Zakura app's carries no secret ([.rep L3][kui-rep]) |

Backend events (snake_case): `wallet_state_changed(payload)`, `sync_progress(payload)`,
`balance_changed(payload)`, `server_health_changed(payload)` (active network only),
`job_finished(job_id, state)`, `send_status_changed(request_id, state)`, `migration_changed(payload)`.
The backend relays the core's and node module's events and polls core jobs every 500 ms
([glue.rs L293-520][be-glue-reactor]).

## 8. Platforms

All nine packages ship `darwin-arm64`, `linux-amd64`, `linux-arm64` and `windows-x86_64`
(`registry.json`; the index's `variants/<platform>` hashes for `zakurad_module` and `zakurad_ui`
too). Windows builds of `zebrad_module` are cross builds and ship `zebrad_c.dll`
([zebrad README L8-10][zd-readme-platforms]). By the catalog's `size`, the core package is about
284 MB, `zebrad_module` about 291 MB and `zakurad_module` about 118 MB. The core ships
`sapling-spend.params` and `sapling-output.params` beside the plugin; sends fail without them
([metadata.json L19-22][c-meta-include]).

## 9. Boundaries with other stacks

- **[Key custody](key-custody.md):** this stack is outside it. Keys live in
  `zcash_wallet_core_module`, approval is the wallet password, and no signer-manager signer can sign
  Zcash (§4).
- **[Platform](platform.md):** `tor_module` carries the wallet's and node module's Tor traffic over
  IPC, and `tor_ui` provides the `tor.manage` intent the wallet app's backend asks for through
  `intents_module`. `tor_ui` 0.2.1 answers it only there, from its backend `tor_ui_backend`
  ([tor_ui README L54-L57][tui-readme-intents]). `tor_module` 0.2.2 also offers a SOCKS port on
  loopback for wallets whose connections are not HTTP; this stack does not use it, and neither
  node goes through Tor. `intents_module` and the access policy are Basecamp's (§4).
- **[Bitcoin wallet](bitcoin-wallet.md):** built to the same layout (core, backend, node module over
  Tor, in-process node, UI, CLI) and the Node sheet shares its wording
  ([QML L195-201][ui-qml-words]), but the Bitcoin core signs through `signer_manager_module`.
- **[Monero wallet](monero-wallet.md):** the closest relative; both keep keys in their own core and
  neither uses the signer manager. Differences at the pinned versions: the Zcash core admits only its
  backend (the Monero core has no caller check), the Zcash `configure` needs the custodian role, and
  Zcash asks for the password on every approval where Monero's password is a once-per-session unlock
  (per the Monero backend's contract).

## 10. Using this stack from another module

**Call target.** Call `zcash_wallet_backend`; the core refuses everyone else. Declare
`{"name": "zcash_wallet_backend", "version": "~0.2.0"}` in `dependencies`, which installs the core,
the node module and `tor_module` with it. Add `zebrad_module` or `zakurad_module` only if you call it. Per-language call
patterns: [guides/calling-official-modules.md](../guides/calling-official-modules.md). Every value is
a JSON string; in an untyped client a JSON document arrives encoded inside a JSON string. Check once
that `caller_identity()` shows you as a module, or `prepare_send` is refused.

**Requesting a payment (recommended).**
1. Make sure a wallet is open: from your core module, or your app's backend, ask `intents_module`
   for `zcash.wallet.unlock` with `{"wallet": "<name from list_wallets()>"}` (`request`, then
   `result` or the `settled` event; see [platform.md](platform.md)), and declare
   `"uses": [{"intent": "zcash.wallet.unlock"}]`. Since 0.2.1 the wallet app answers only through
   `intents_module`: a view's `logos.request` on Basecamp's QML intent path gets no answer and times
   out ([UI README L90-L113][ui-readme-intents]). With that wallet open it answers `ok` at once, and
   with another open, `failed`. Otherwise it shows its password sheet and answers `ok` once the open
   sent for it opens that wallet; `failed` if the open fails or opens another; `cancelled` if the
   person closes the sheet, a newer unlock replaces it or the app closes; `bad_request` if no wallet
   is named ([unlock_book.cpp L3-L58][ui-unlock-book]). A request still on screen when
   `intents_module` gives up on it (10 minutes) is dropped unanswered. Read from the source, not
   run.
2. From your core module, `prepare_send('{"recipients":[{"address":"...","amount":<zat>,"memo":"..."}]}')`.
3. The wallet app adopts any send another module requests while none is on screen, opens its review
   with `Requested by <your module name>`, and the user approves with the password
   ([UI backend L295-302][ui-cpp-adopt], [QML L333-337][ui-qml-sendid], [L2924-2930][ui-qml-review]). If the app is
   not loaded, it picks the open send up when it loads ([L725-733][ui-cpp-recover]); the preview
   still expires 120 s after it was built. Asking `zcash.accounts.manage` (handoff) through
   `intents_module` brings the app up; that it then shows the review is inferred from the code, not
   tested.
4. Follow `send_status_changed` or poll `send_status`. Treat `unknown` as possibly broadcast, never
   retry automatically, and expect "send sN is still open" while the user is mid-send.

**Approving yourself.** Possible only with the approver role (a custodian's `configure`, or
`roles.json`) **and** the user's wallet password. That means collecting the password in your own UI,
which defeats the stack's design. Headless use goes through `zcash_wallet_cli` with the password in
an `@file` ([CLI README L6-17][cli-readme]).

**Receiving.** `receive_info().unified` gives the shielded address; minting a fresh one per request
(`new_address`) needs a role. Match incoming payments by memo or amount in `history()`; rows do not
name the receiving address. A ZIP 321 URI is the request format the wallet reads.

**Atomic swaps and other script-level use.** What this API can and cannot do for, say, a BIP-199 HTLC
on transparent addresses:
- **Fund:** yes, as an ordinary user-approved send to the HTLC's P2SH (`t3...`) address. The core
  decodes recipients with `zcash_keys`' `Address`, whose transparent variant includes script-hash
  addresses (from reading; not exercised). The amount crosses from a shielded pool and becomes public.
- **Redeem, refund, or sign anything else:** no. There is no method to build a transaction with a
  custom script, sign a sighash, export a transparent key, or watch an outside address or UTXO.
  The swap module must hold its own HTLC key and build and sign the redeem or refund itself, for
  example with `zcash_primitives`, paying out to the wallet's `receive_info()` address.
- **Broadcast and watch:** not through the backend. With a local node running,
  `zebrad_module.rpc("sendrawtransaction", ...)`, `getaddressutxos`, `getaddresstxids` and
  `getrawtransaction` serve this and are ungated (Zebra reaches peers without Tor).
  `zakurad_module.rpc` allows the same methods, but a pruned Zakura refuses `getaddressutxos` and
  `getaddresstxids` ([error.rs L355-370][zakura-taddr]), so watching an address needs an archive
  Zakura or Zebra. Otherwise the module talks to a lightwalletd itself, for instance through
  `tor_module.request`.
- **Shielded swaps:** nothing here supports them.

[gaps.md](../gaps.md) tracks the ZEC swap work.

**Shared session.** One open wallet per core instance, shared with the app. Opening another wallet
closes the current one without asking; watch `wallet_state_changed` and check `name` and `network`.

## 11. Known gaps and gotchas

- **Installs on Basecamp 0.4.2 since the 2026-12-15 index.** 0.4.2 installs a package under a Logos
  name only if a Logos key signed it, dependencies included
  ([#643](https://github.com/logos-co/logos-basecamp/pull/643),
  [installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). Until
  2026-12-14 all seven were unsigned 0.2.0 releases, and so was `tor_module` 0.2.0, so none
  installed there. Their 0.2.1 and 0.2.2 releases, `zakurad_module` and `zakurad_ui` 0.1.0,
  `tor_module` 0.2.2 and `tor_ui` 0.2.1 are all signed with Logos's current key, and every range
  resolves to them, so each of the nine and everything it needs installs on 0.4.2. Read from the
  index and source, **not run**; see [platform.md](platform.md). None of the three apps calls
  `Qt.openUrlExternally` or loads native code through a qmldir (the wallet's only `qmldir` lists QML
  files), so 0.4.2's other app limits change nothing here.
- **NU8 needs 0.2.2.** Past NU8 (mainnet block 3,685,000) a 0.2.1 core would sign with NU7's branch
  ID and refuse servers reporting NU8's ([core #28][c-28]), and Zebra 8.0.0 is the release with NU8
  ([#13][zd-13]). Upgrade the core, the node module and `zebrad_module` before then. Zakura 1.10.0
  activates NU8 on both networks ([network_upgrade.rs L68-73][zakura-nu8]). The wallet app
  0.2.2 still asks for backend `~0.2.1`; against 0.2.1 its node choice and pruned-history switch say
  "The wallet backend is too old for this setting." ([UI backend L1128-1138][ui-cpp-settings]).
- **Upgrade the apps together.** The wallet app 0.2.1 needs backend 0.2.1: 0.2.0 admits only the
  view, so it refuses the app's backend as `not authorized` ([UI README L3-L7][ui-readme-top]). Its
  asks go only through `intents_module`, so Zebra node and Tor apps that answer only on Basecamp's
  QML path (`zebrad_ui` 0.2.0, `tor_ui` 0.2.0) don't answer it ([UI README L115-L124][ui-readme-asks]).
  `zebrad_ui` 0.2.1 answers `zcash.node.configure` only from its backend, so the wallet app 0.2.0,
  which asks from its view, gets no answer ([zebrad_ui README L58-L62][zui-readme-intents]). An app
  that asks for `zcash.wallet.unlock` from its view gets no answer either (§10). Read from the
  source, not run.
- **Default routing downloads blocks directly** (`identifying`), despite "sync over Tor" in the core's
  description (§6).
- **`zebrad_module` and `zakurad_module` are ungated**: any module can stop either node, move its
  data directory, prune Zakura, or expose an unauthenticated port (Zebra's lightwalletd, Zakura's
  indexer) on any address at the next start (§4).
- **A pruned Zakura without the switch reads no older history**: a restored wallet older than its
  window, and transparent payments, stay unread until the user allows the public servers for pruned
  history, and then those servers see the wallet's transparent addresses (§6). The Zakura app's own
  mainnet notice says history below the window "fall[s] back over Tor" when queried; in the wallet
  that holds only once the switch is on ([Main.qml L412-417][kui-notice]).
- **Ungated reads**: history with memos, addresses and every send preview are open to any loaded
  module.
- **`zcash_wallet_cli` is a confused deputy** once enrolled.
- **One send slot**: a third-party request blocks the user's own send until it settles or expires
  (120 s after preview).
- `open_wallet` closes whatever wallet is open; the app's unlock intent refuses instead.
- A wrong approval password fails the send; prepare it again.
- No watch-only wallets, viewing-key import, hardware signing, multiple accounts or raw-transaction
  API.
- Transparent funds cannot be sent directly; shield them first, one address per transaction.
- Sends need the bundled Sapling parameters; a mismatch is an error, not a panic
  ([send.rs L331-343][c-send-params]).
- Near NU7 or NU8, sends within 3 blocks of activation and migration runs that would cross it are
  refused.
- The registry's dependency graph omits the optional `zebrad_module` and `zakurad_module` edges (§2).
- In Auto, which node the wallet reads follows the last `local_node` check, which the app makes
  while its Node sheet is open (§6).
- Open: whether Basecamp resolves `optional_dependencies` from the catalog at install the same way
  for these packages (the guide covers the general case); whether incoming mempool transactions
  ever show before mining.

## 12. References

- Module cards: [zcash_wallet_core_module](../modules/zcash_wallet_core_module/README.md),
  [zcash_wallet_backend](../modules/zcash_wallet_backend/README.md),
  [zcash_node_module](../modules/zcash_node_module/README.md),
  [zebrad_module](../modules/zebrad_module/README.md), [zebrad_ui](../modules/zebrad_ui/README.md),
  [zakurad_module](../modules/zakurad_module/README.md), [zakurad_ui](../modules/zakurad_ui/README.md),
  [zcash_wallet_ui](../modules/zcash_wallet_ui/README.md),
  [zcash_wallet_cli](../modules/zcash_wallet_cli/README.md).
- READMEs at the pinned commits: [core][c-readme], [backend][be-readme], [node module][n-readme],
  [zebrad_module][zd-readme], [zebrad_ui][zui-readme], [wallet UI][ui-readme], [CLI][cli-readme].
  The two Zakura repositories' READMEs are one line each at 0.1.0; read their source:
  [zakurad_module][zk-impl], [zakurad_ui][kui-backend].
- [Basecamp 0.4.2 README, access policy][bc-policy].

[core]: https://github.com/logos-co/logos-zcash-wallet-core-module/tree/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf
[be]: https://github.com/logos-co/logos-zcash-wallet-backend/tree/510e9c325886ced4e531763ae7ddec07d917f5fd
[node]: https://github.com/logos-co/logos-zcash-node-module/tree/bff0c4b8377bd84f527db78b04fa265d0bcd0e15
[zd]: https://github.com/logos-co/logos-zebrad-module/tree/f3a086d709fa672429a5020e4649569d46f63df6
[zui]: https://github.com/logos-co/logos-zebrad-ui/tree/4b0dbbf4be465ba44548623c626d9ffc2ff501b9
[ui]: https://github.com/logos-co/logos-zcash-wallet-ui/tree/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e
[cli]: https://github.com/logos-co/logos-zcash-wallet-cli/tree/415de8a608bfd4efb1370be882f50f716ed467fe
[zk]: https://github.com/logos-co/logos-zakurad-module/tree/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9
[kui]: https://github.com/logos-co/logos-zakurad-ui/tree/5d0d018ce743a1cff8eb6a6d0a72ba0d4db8252e
[zebra-nix]: https://github.com/logos-co/logos-zebra-nix/tree/2fc359547e956c2cf55e46293a6b6296eb19c57b
[zakura-nix]: https://github.com/logos-co/logos-zakura-nix/tree/c01c80b7b14dbef543def209e4755246a58324de
[zakura-src]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/nix/zakura-src.nix#L5-L13
[zd-open]: https://github.com/logos-co/logos-zebrad-module/commit/ab43ad345ea9d89ceb08750f46621389262eb508
[zd-12]: https://github.com/logos-co/logos-zebrad-module/commit/50665e103bf30c81e645e1816f744cabd08cad11
[zd-13]: https://github.com/logos-co/logos-zebrad-module/commit/f3a086d709fa672429a5020e4649569d46f63df6
[c-28]: https://github.com/logos-co/logos-zcash-wallet-core-module/commit/7f556f0f88a768bfd3648b4d0251500d1544f900
[n-20]: https://github.com/logos-co/logos-zcash-node-module/commit/351636b55d7e544fe6a8efbcd03a04ab2c7dbdb8
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L452

[c-readme]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md
[c-readme-top]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L3-L22
[c-readme-sync]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L23-L62
[c-readme-grid]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L34-L44
[c-readme-crosscheck]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L45-L48
[c-readme-restore]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L63-L65
[c-meta]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/metadata.json#L12-L22
[c-meta-include]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/metadata.json#L19-L22
[c-nu8]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/network.rs#L134-L143
[c-ipc]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/net/ipc.rs#L14-L30
[c-gate]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/gate.rs#L1-L48
[c-glue-gate]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/glue.rs#L91-L110
[c-glue-tor]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/glue.rs#L225-L292
[c-glue-zebrad]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/glue.rs#L294-L352
[c-keys]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/keys.rs#L1-L81
[c-keys-phrase]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/keys.rs#L35-L58
[c-storage]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/storage.rs#L17-L29
[c-wallet-files]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/wallet.rs#L32-L36
[c-jobs]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/jobs.rs#L84-L86
[c-engine-config]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L82-L143
[c-engine-split]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L145-L179
[c-engine-create]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L461-L486
[c-engine-open]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L493-L539
[c-engine-sign]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L588-L647
[c-engine-addresses]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L690-L865
[c-engine-reveal]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L758-L777
[c-engine-balances]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L802-L848
[c-engine-spaced]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L601-L617
[c-engine-signcmd]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/engine.rs#L1009-L1016
[c-send-head]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L1-L2
[c-send-expiry]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L34-L225
[c-send-uneconomic]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L163-L167
[c-send-shield]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L115-L161
[c-send-propose]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L252-L278
[c-send-preview]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L280-L329
[c-send-params]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L331-L343
[c-send-sign]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/send.rs#L345-L387
[c-migration]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/migration.rs#L1-L152
[c-migration-next]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/migration.rs#L56-L62
[c-history]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/history.rs#L143-L164
[c-checkpoints]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/checkpoints.rs#L66-L75
[c-grid]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/cache.rs#L16-L21
[c-enhance]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/enhance.rs#L1-L38
[c-progress]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/driver.rs#L122-L142
[c-fetch-syncing]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/fetch.rs#L32-L216
[c-driver-pruned]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/driver.rs#L361-L680
[c-driver-enh]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/sync/driver.rs#L898-L983
[c-connect]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/rust-lib/src/net/client.rs#L185-L249

[be-readme]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md
[be-readme-roles]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md#L7-L33
[be-readme-sends]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/README.md#L35-L48
[be-gate-caller]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/gate.rs#L22-L214
[be-gate-roles]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/gate.rs#L96-L149
[be-gate-lists]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/gate.rs#L160-L214
[be-glue-head]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L1-L5
[be-glue-trait]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L20-L129
[be-glue-default]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L163-L173
[be-glue-routes]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L217-L277
[be-glue-reactor]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L293-L520
[be-glue-settle]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L356-L387
[be-glue-settle-sent]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L367-L375
[be-glue-configure]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L523-L541
[be-glue-send]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L790-L867
[be-glue-migration]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L880-L898
[be-glue-node]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/glue.rs#L719-L731
[be-model-jobs]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/model.rs#L28-L80
[be-model-local]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/model.rs#L132-L138
[be-model-routes]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/510e9c325886ced4e531763ae7ddec07d917f5fd/rust-lib/src/model.rs#L140-L170

[n-readme]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md
[n-readme-top]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L3-L11
[n-readme-presets]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L13-L27
[n-readme-toruse]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L29-L55
[n-readme-source]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L57-L85
[n-readme-tor]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L110-L130
[n-meta]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/metadata.json#L12-L18
[n-gate]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/gate.rs#L1-L56
[n-glue-gates]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/glue.rs#L115-L186
[n-glue-node]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/glue.rs#L152-L158
[n-servers]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/servers.rs#L84-L103
[n-route-table]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/node.rs#L296-L337
[n-active]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/node.rs#L339-L353
[n-local-routes]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/node.rs#L355-L403
[n-auto]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/node.rs#L1012-L1021
[n-store-toruse]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/store.rs#L271-L280
[n-store-node]: https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/rust-lib/src/store.rs#L39-L45

[zd-readme]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md
[zd-readme-top]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md#L3-L6
[zd-readme-platforms]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md#L8-L10
[zd-readme-calls]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md#L45-L71
[zd-readme-ipc]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md#L113-L115
[zd-readme-expose]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/README.md#L117-L128
[zd-configure]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/src/zebrad_module_impl.cpp#L232-L261
[zd-listen]: https://github.com/logos-co/logos-zebrad-module/blob/f3a086d709fa672429a5020e4649569d46f63df6/src/zebrad_module_impl.cpp#L198-L200
[zui-readme]: https://github.com/logos-co/logos-zebrad-ui/blob/4b0dbbf4be465ba44548623c626d9ffc2ff501b9/README.md#L13-L26
[zui-readme-intents]: https://github.com/logos-co/logos-zebrad-ui/blob/4b0dbbf4be465ba44548623c626d9ffc2ff501b9/README.md#L58-L62

[zk-h]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.h#L17-L18
[zk-impl]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp
[zk-retention]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp#L127-L129
[zk-defaults]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp#L192-L215
[zk-configure]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp#L231-L275
[zk-toml]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp#L286-L329
[zk-prune]: https://github.com/logos-co/logos-zakurad-module/blob/f7ca14c90ede6750d4d4a09e3586ffbdf455b6c9/src/zakurad_module_impl.cpp#L366-L387
[kui-backend]: https://github.com/logos-co/logos-zakurad-ui/blob/5d0d018ce743a1cff8eb6a6d0a72ba0d4db8252e/src/ZakuradBackend.cpp
[kui-rep]: https://github.com/logos-co/logos-zakurad-ui/blob/5d0d018ce743a1cff8eb6a6d0a72ba0d4db8252e/src/ZakuradBackend.rep#L3
[kui-ports]: https://github.com/logos-co/logos-zakurad-ui/blob/5d0d018ce743a1cff8eb6a6d0a72ba0d4db8252e/src/qml/Main.qml#L75-L79
[kui-notice]: https://github.com/logos-co/logos-zakurad-ui/blob/5d0d018ce743a1cff8eb6a6d0a72ba0d4db8252e/src/qml/Main.qml#L412-L417
[zakura-lwd]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/zakurad-c/src/lightwalletd/mod.rs#L1
[zakura-pruned]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/zakurad-c/src/lightwalletd/methods.rs#L580-L821
[zakura-prune]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/zakurad-c/src/lib.rs#L594-L603
[zakura-status]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/zakurad-c/src/lib.rs#L573-L580
[zk-rpc]: https://github.com/logos-co/logos-zakura-nix/blob/c01c80b7b14dbef543def209e4755246a58324de/zakurad-c/src/rpc.rs#L25-L70
[zakura-readme]: https://github.com/zakura-core/zakura/blob/01625f5a6801f764e83125d24d3645422e7009b1/README.md#L21-L23
[zakura-taddr]: https://github.com/zakura-core/zakura/blob/01625f5a6801f764e83125d24d3645422e7009b1/crates/zakura-state/src/error.rs#L355-L370
[zakura-nu8]: https://github.com/zakura-core/zakura/blob/01625f5a6801f764e83125d24d3645422e7009b1/crates/zakura-chain/src/parameters/network_upgrade.rs#L68-L73

[ui-readme]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md
[ui-readme-top]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L3-L7
[ui-readme-home]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L26-L31
[ui-readme-node]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L34-L42
[ui-readme-inlogos]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L46-L48
[ui-rep]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/zcash_wallet_ui.rep#L1-L2
[ui-readme-intents]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L90-L113
[ui-readme-asks]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/README.md#L115-L124
[ui-unlock-book]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/unlock_book.cpp#L3-L58
[ui-qml-toruse]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L203-L224
[ui-qml-words]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L195-L201
[ui-qml-sendid]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L333-L337
[ui-qml-manage]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L855-L860
[ui-qml-provider]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L1151-L1173
[ui-qml-pruned]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L1187-L1214
[ui-qml-review]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L2924-L2930
[ui-qml-upgrade]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/qml/ZcashWalletView.qml#L3167-L3178
[ui-cpp-adopt]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/zcash_wallet_ui_backend.cpp#L295-L302
[ui-cpp-recover]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/zcash_wallet_ui_backend.cpp#L725-L733
[ui-cpp-settings]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/be28f14d6c8bd0a94a44ebbe6c8dd294f97fb73e/src/zcash_wallet_ui_backend.cpp#L1128-L1138

[tui-readme-intents]: https://github.com/logos-co/logos-tor-ui/blob/16201030318ded491e2a1810103bcdaa1e65ae56/README.md#L54-L57

[cli-readme]: https://github.com/logos-co/logos-zcash-wallet-cli/blob/415de8a608bfd4efb1370be882f50f716ed467fe/README.md#L6-L17

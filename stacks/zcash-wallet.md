# Zcash wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`); zcash_node_module 0.2.0 (`0e0d6b7`), zcash_wallet_backend 0.2.0 (`d49db93`), zcash_wallet_cli 0.2.0 (`c211533`), zcash_wallet_core_module 0.2.0 (`75d8218`), zcash_wallet_ui 0.2.0 (`908ba4c`), zebrad_module 0.2.0 (`ab43ad3`), zebrad_ui 0.2.0 (`3b4f4e9`).

Seven catalog packages, all `0.2.0`, all published to the default catalog on 2026-11-28
(logos-modules-release `89362e3`, tags `<name>-v0.2.0`). None is bundled in Basecamp 0.4.2. This is
the first version of any of them in a catalog. Every pinned commit was also its repository's HEAD
on 2026-12-02. Written 2026-12-02 from the source at these commits:

| catalog name | repo @ pinned commit |
|---|---|
| `zcash_wallet_core_module` | [logos-zcash-wallet-core-module@75d8218][core] |
| `zcash_wallet_backend` | [logos-zcash-wallet-backend@d49db93][be] |
| `zcash_node_module` | [logos-zcash-node-module@0e0d6b7][node] |
| `zebrad_module` | [logos-zebrad-module@ab43ad3][zd] |
| `zebrad_ui` | [logos-zebrad-ui@3b4f4e9][zui] |
| `zcash_wallet_ui` | [logos-zcash-wallet-ui@908ba4c][ui] |
| `zcash_wallet_cli` | [logos-zcash-wallet-cli@c211533][cli] |
| (build input) | [logos-zebra-nix@fce5335][zebra-nix], pinned by zebrad_module's `flake.lock`; Zebra 7.1.0 per [zebrad_module #8][zd-8] |

**History.** The repositories were created on 2026-10-08 and reached the default catalog about
seven weeks later. Until then [gaps.md](../gaps.md) listed Zcash as not in the release (unreleased
repos at 0.1.0, no tags). The atlas first saw the packages on 2026-11-29, before Basecamp 0.4.0
shipped on 2026-12-01.

## 1. Design in one paragraph

`zcash_wallet_core_module` (Rust) is a light client built on librustzcash's NU7 release
(`zcash_client_backend` 0.25.0, `zcash_client_sqlite` 0.23.0). It is the only module that holds key
material: a 24-word phrase and a random database key, each sealed at rest with age's scrypt
recipient under the wallet password, and a SQLCipher wallet database and block cache
([README L3-20][c-readme-top]). It **answers only `zcash_wallet_backend`**: every method but
`version()` checks the host-attested caller name ([gate.rs][c-gate], [glue.rs L91-110][c-glue-gate]). Compact blocks download
on a **fixed grid** of 1,000-block chunks from the tip down, so the requests do not show where the
wallet's notes are; network calls go through the Tor that comes with Logos (`tor_module`, over IPC),
the user's own SOCKS proxy, or directly, as the route table says ([README L21-60][c-readme-sync]).
`zcash_wallet_backend` (Rust) is the coordinator every surface uses: two roles (custodian, approver),
one send at a time through **prepare → preview → approve with the password**, and the route table it
takes from `zcash_node_module` and hands to the core on each open ([README][be-readme]).
`zcash_node_module` (Rust) owns the lightwalletd server lists, the proxy, the per-network "Use Tor
for" setting and server health, and **fails closed**: no proxy, no route ([README L3-11][n-readme-top]).
`zebrad_module` (C++) runs Zebra in-process and serves its lightwalletd service over Logos IPC, not
a port ([README L3-6][zd-readme-top]). `zcash_wallet_ui` and `zcash_wallet_cli` sit on the backend;
`zebrad_ui` manages the node. Approval governs **signing**: a preview is built without keys, and the
phrase is decrypted only when an approver passes the password ([send.rs L1-2][c-send-head]). The
stack does **not** use `signer_manager_module` or `keystore_module` (§4).

## 2. Modules

| module | type / interface | role | holds key material? | depends on (metadata.json) |
|---|---|---|---|---|
| `zcash_wallet_core_module` | core / cdylib (Rust) | librustzcash engine: jobs, sync, proposals, signing, ZIP 318 migration, reveal | **Yes**: sealed phrase and database key on disk; phrase decrypted per signing; password transiently | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0` |
| `zcash_wallet_backend` | core / cdylib (Rust) | roles gate, send state machine, job tracking, event relay, route hand-off | No (passwords pass through as call arguments, zeroized; never stored) | `zcash_wallet_core_module ~0.2.0`, `zcash_node_module ~0.2.0` |
| `zcash_node_module` | core / cdylib (Rust) | server presets and lists, proxy, Use Tor for, chain source, route table, health polled every 60 s | No (no server credentials are supported) | `tor_module ~0.2.0`; optional `zebrad_module ~0.2.0` |
| `zebrad_module` | core / universal (C++) | Zebra in-process via `libzebrad_c`; `grpc()` and `rpc()` over IPC; config, start, stop, status, log | No | none |
| `zcash_wallet_ui` | ui_qml | the wallet app; default custodian and approver; provides `zcash.wallet.unlock`, `zcash.accounts.manage` (handoff); uses `zcash.node.configure`, `tor.manage` | No (passwords, phrase and keys are SLOT arguments and return values only) | `zcash_wallet_backend ~0.2.0` |
| `zebrad_ui` | ui_qml | the Zcash Zebra Node app; provides `zcash.node.configure` (handoff) | No | `zebrad_module ~0.2.0` |
| `zcash_wallet_cli` | core / cdylib (Rust) | headless relay of backend methods for `logosctl`; needs roles to do anything gated | No (secrets via `@file`, scrubbed after the call) | `zcash_wallet_backend ~0.2.0` |

Canonical contracts: `modules/<name>/<name>.lidl`. The derived `.lidl` of the four Rust modules
prints `depends []` even though `metadata.json` declares dependencies; read `metadata.json`
([core L12-21][c-meta], [node L12-17][n-meta]). Every range is `~0.2.0` and every package in it is
`0.2.0`, so the ranges resolve. `tor_module` is a [platform](platform.md) package from the same
catalog. `optional_dependencies` are loaded with the module when installed and offered pre-ticked by
Basecamp's install dialog ([guides/calling-official-modules.md](../guides/calling-official-modules.md#optional-dependencies-at-install-and-load));
the registry's `requiredBy` does not list optional dependents, so `zebrad_module` shows only
`zebrad_ui` there.

## 3. Dependencies and call direction

```mermaid
flowchart LR
  WUI["zcash_wallet_ui (ui_qml)<br/>custodian + approver"] -->|calls| BE["zcash_wallet_backend<br/>roles, send SM, jobs"]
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
  WUI -.->|"intent zcash.node.configure"| ZUI
  WUI -.->|"intent tor.manage"| TUI["tor_ui (platform)"]
  ZD ==>|"P2P, no Tor"| PEERS[("Zcash peers")]
```

The backend fetches the route table from the node module and passes it inside each create, restore
and open job; the core does not call the node module ([backend glue.rs L213-216, L249-273][be-glue-routes]).
The local node is the pseudo-server `logos://zebrad_module`, reached through `zebrad_module.grpc()`
([model.rs L132-133][be-model-local], [core glue.rs L293-329][c-glue-zebrad]).

## 4. Who holds keys, and what is gated

**Secrets.** The core keeps, per wallet, `wallet.json` (public metadata), `seed.age` and `dbkey.age`
(age scrypt, about 1 s of work per attempt), and the SQLCipher `wallet.db` and `cache.db`
([wallet.rs L32-36][c-wallet-files], [keys.rs L1-5, L68-81][c-keys], [storage.rs L17-29][c-storage]).
Opening a wallet unseals the database key, and the phrase only when a database migration needs the
seed. The phrase is unsealed for `sign_and_send`, `sign_migration` and `reveal_seed`, and dropped
right after ([engine.rs L559-618][c-engine-sign]). Changing the password rewrites the two `.age`
files; the database is not re-keyed. `reveal_seed(password)` returns the phrase; `export_viewing_key(password)`
returns the account's Unified Full Viewing Key. No method returns a spending key
([engine.rs L729-748][c-engine-reveal]). The backend caches no password and zeroizes the strings it
relays ([backend glue.rs L1-5][be-glue-head]).

**No signer manager, no keystore.** No module of this stack depends on `signer_manager_module` or
`keystore_module`, and no source file calls them. The UI vendors the account kit but uses only its
`PhraseGrid` ([UI README L23-28][ui-readme-home]). Unlike the [EVM](evm-wallet.md) and Bitcoin
wallets, which sign through the signer manager (see [key-custody.md](key-custody.md)), the Zcash
core derives its spending key from its own phrase (BIP 39, empty passphrase, 24 words only) at each
signing ([keys.rs L35-58][c-keys-phrase], [send.rs L340-382][c-send-sign]). Consequences:

- The Zcash wallet has its own recovery phrase and its own password, separate from the Logos
  keystore. Its accounts do not appear in the signer manager's roster or the Signer app.
- No hardware signer: Keycard, Keycard Shell and other signer-manager signers cannot sign Zcash.
- The approval factor is the **wallet password**, not an approval flow in a signer UI. The
  approver role decides who may submit a password; the password decides whether the core signs.
  Approval signs the stored proposal, never a rebuilt one ([engine.rs L979-986][c-engine-signcmd]).
- Who can trigger a send: **any named module** can request one (`prepare_send`); only a module
  holding the **approver** role **and** passing the right password can sign it. By default only
  `zcash_wallet_ui` holds the role, and it gets the password from the user each time.

**Caller identity.** The core, the node module and the backend read the host-pushed caller
(`logos_rust_sdk::current_caller()`). The backend admits only a plain `Module(name)` to a role or to
`prepare_send`; the host anchor (`logosctl`) and `Derived`/`Operator` callers are refused
([gate.rs L17-38, L177-180][be-gate-caller]). `caller_identity()` reports what you authenticated as.

**Three gates, not one.**

| module | who may call | how |
|---|---|---|
| `zcash_wallet_core_module` | `zcash_wallet_backend` only (every method but `version()`, reads included) | `callers.json` in its persistence directory can widen it, for tests; an unreadable file admits nobody ([gate.rs L1-48][c-gate]) |
| `zcash_node_module` | reads open; `route_table` to the backend and core; every setter to the backend only | `callers.json` can add callers; an unreadable file leaves the defaults ([gate.rs L1-56][n-gate], [glue.rs L109-172][n-glue-gates]) |
| `zcash_wallet_backend` | role gate below | `roles.json` |
| `zebrad_module` | **anyone**, host anchor included: `configure`, `start`, `stop`, `grpc`, `rpc` | 0.2.0 removed the last check, on `grpc()`; "configure, start and stop were never gated" ([commit ab43ad3][zd-open], [README L113-115][zd-readme-ipc]) |
| `zcash_wallet_cli` | anyone | no caller check; relays with its own identity |

**Backend roles** ([gate.rs L128-180][be-gate-lists], [README L7-26][be-readme-roles]):

| gate | methods | default holders |
|---|---|---|
| custodian | `configure`, `create_wallet`, `restore_wallet`, `open_wallet`, `change_password`, `reveal_seed`, `export_viewing_key`, `set_active_network`, `set_servers`, `apply_preset`, `set_proxy`, `clear_suspect`, `watch_servers`, `set_local_node`, `set_chain_source`, `set_own_server`, `set_local_sends`, `set_tor_use` | `["zcash_wallet_ui"]` |
| approver | `approve_send`, `approve_migration` (both take the password) | `["zcash_wallet_ui"]` |
| either role | `close_wallet`, `new_address`, `prepare_shielding`, `prepare_migration`, `pause_migration`, `resume_migration`, `cancel_migration` | |
| any named module | `prepare_send`; `cancel_send` of its own request (an approver may cancel any) | |
| ungated | `caller_identity`, `list_networks`, `list_wallets`, `job_status`, `wallet_status`, `sync_status`, `balances`, `receive_info`, `address_valid`, `history`, `servers`, `server_health`, `local_node`, `tor_use`, `send_status`, `list_sends`, `migration_status` | |

Refusals are exactly `{"ok":false,"error":"not authorized"}`. **`configure` needs the custodian
role**, is total (a role not named is held by nobody) and is saved to `roles.json`, which is read at
load: absent means the defaults, unreadable means nobody ([gate.rs L91-117][be-gate-roles],
[glue.rs L519-537][be-glue-configure]). The Monero backend's `configure` is still ungated (its
[contract](../modules/monero_wallet_backend/monero_wallet_backend.lidl) says so).

**Receipts and ids.** Core jobs return `{jobId, receipt}`; the receipt is compared in constant time
on every `job_status`/`job_result`/`ack_job`/`cancel_job` ([jobs.rs L84-86][c-jobs]). The backend
hides receipts and exposes its own `bN` job ids and `sN` send ids. Both are readable by anyone, and
a `bN` result can be read by any caller; no job result carries a secret (`reveal_seed` is a direct
call, not a job) ([model.rs L28-80][be-model-jobs]).

**Inter-module access.** Basecamp 0.4.0's `--access-policy` is still **off by default**: any loaded
module may call any other, except `package_manager` and `package_downloader`
([Basecamp README L421-434][bc-policy]). The core's and node module's own caller checks hold either
way.

**What a malicious (or buggy) co-loaded module can do today:**
- Request sends. Its request takes the backend's **single** send slot, and the wallet app opens
  the review for it, marked `Requested by <module name>` (§10). A user who approves out of habit
  pays it.
- Read everything ungated: balances, the current addresses, full history with memos, and every
  send's preview and result through `send_status`/`list_sends`, whoever requested it. For a
  shielded wallet this is the main leak.
- Drive `zebrad_module`: stop or restart the node, change its `cacheDir`, or set
  `exposeLightwalletd` to any `host:port` (no address check in [configure L231-260][zd-configure]),
  which opens Zebra's unauthenticated lightwalletd port on the next start.
- Use `zcash_wallet_cli` as a confused deputy once an operator enrolled it: it relays custodian
  calls for whoever calls it, so the caller can change servers, proxy and Use Tor for without a
  password. Sends and secrets still need the password.
- It **cannot** call the core, change the node module's settings, or reassign roles, and it
  cannot sign without the password. The password check is one age scrypt decryption, so guessing
  costs about a second a try; no attempt limit was found.

## 5. Flows (backend API unless noted)

Every method returns a JSON string, `{ "ok": true, ... }` or `{ "ok": false, "error" }`. Amounts are
**zatoshis as JSON numbers** (1 ZEC = 10^8). The backend has no ZEC formatting method; the UI
formats. Full signatures: [glue.rs L20-125][be-glue-trait] and the [contract](../modules/zcash_wallet_backend/zcash_wallet_backend.lidl).

**Networks.** `list_networks()` → `{networks: ["mainnet","testnet"], active}`, plus `regtest` only
when a test harness puts `regtest.json` in the persistence directory. The active network **defaults
to `mainnet`** ([glue.rs L159-169][be-glue-default]); `set_active_network(n)` is custodian-only,
refused while a wallet is open ("close the wallet first"), and saved in `settings.json`.

**Node first.** While the node module's `torUseChosen` is false for the active network, the wallet
app shows "Set up Node" and holds Create, Restore and Open (and an unlock another app asked for)
until the user saves a Use Tor for choice ([UI README L31-39][ui-readme-node]). This gate is in the
UI only; the backend does not enforce it.

**Create** (custodian): `create_wallet(name, password)` → `{jobId:"bN"}`. The core asks a sync
server for the tree state at the 1,000-block grid line at least 100 blocks below the tip, so every
wallet created in that window asks for the same one, then generates a 24-word phrase, seals it and
opens the wallet ([engine.rs L432-457][c-engine-create]). Names are letters, digits, `-` and `_`, at
most 64; an existing name fails.

**Restore** (custodian): `restore_wallet('{"name","password","phrase","birthdayHeight":<number>}')`
→ job. The phrase must be 24 English words; 12 and 18 are refused. The scan starts from the bundled
checkpoint at or below `birthdayHeight` (one every 10,000 blocks; mainnet entries agree across two
operators), so no server learns the birthday; below the first checkpoint it starts at Sapling
activation ([checkpoints.rs L66-75][c-checkpoints], [README L61-63][c-readme-restore]).

**Open / close.** `open_wallet(name, password)` (custodian) → job. The core first **closes any wallet
already open** without asking, unseals the database key, applies any `zcash_client_sqlite` migrations
the database lacks, and starts sync ([engine.rs L464-510][c-engine-open]). Routes are taken at open:
server and Tor changes apply at the next open. `close_wallet()` (either role) → job.
`job_status("bN")` → `{jobId, kind, state: queued|running|done|failed|cancelled, result?, error?}`;
open-like results are `{name, network, birthdayHeight, accountUuid}`. One account per wallet: the
core ignores its `account` arguments.

**Sync and status.** `wallet_status()` → `{open, name?, network?, accountUuid?, birthdayHeight?}`.
`sync_status()` → `{sync: {state, tip, birthday, fullyScanned, blocksFetched, blocksScanned,
outputsScanned, downloadsInFlight, detailsPending, etaSecs, blocksLeft, chunksCached, lastError,
crossCheck}}` ([driver.rs L99-119][c-progress]). The tip is polled every 30 s (5 s for the local
node or a LAN server).

**Balances.** `balances()` → `{ready, chainTip, fullyScanned, pools: {ironwood, sapling, orchard,
transparent}, shielded, orchardToMigrate, transparentAddresses, shieldingThreshold, total}`. Each
pool is `{spendable, pendingChange, pendingSpendability, total, uneconomic}`. `shielded` is Ironwood
plus Sapling; Orchard is spend-only after NU6.3 and reported as `orchardToMigrate`; transparent
funds are listed per address ([engine.rs L773-818][c-engine-balances]). With no wallet open it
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
([send.rs L247-273][c-send-propose]).

**Receive.** `receive_info()` → `{unified, transparent}`: the current **shielded-only** Unified
Address, and the lowest unused transparent address, replaced once it is paid
([engine.rs L661-681, L820-835][c-engine-addresses]). `new_address()` (either role) → a new
diversified shielded address. `address_valid(text)` → `{valid, kind: unified|sapling|transparent|tex,
shielded, receivers?}` or `{valid:false, reason}`.

**Send** ([README L28-41][be-readme-sends], [glue.rs L772-849][be-glue-send], [send.rs L275-324][c-send-preview]):
1. `prepare_send('{"recipients":[{"address":"u1...","amount":100000,"memo":"..."}]}')` or
   `prepare_send('{"uri":"zcash:..."}')` (ZIP 321), optional `"allowMixedPools": true` →
   `{requestId:"sN"}`. Any named module. Memos go only to shielded recipients, at most 512 bytes.
   **One open send per backend**: anything `preparing|previewed|signing` blocks the next
   ("send sN is still open").
2. The core builds an unsigned proposal, waiting up to 30 s for blocks it already knows of to be
   scanned. `send_status(sN)` → `{requestId, state, requester, preview, result, error, ttlSecs}`.
   `preview = {recipients: [{address, amount, pool, uneconomic, memo}], fee, change, spentFrom, steps,
   targetHeight, expiryHeight, amountMadePublic, network, ttlSecs}`.
3. `approve_send(sN, password)` (approver), within **120 s** of the preview → `signing`. The core
   checks the Sapling parameters against `zcash_proofs`' hashes, proves, signs with an expiry of 40
   blocks before NU7 or 120 after it (refused within 3 blocks of NU7), and broadcasts each
   transaction on a fresh circuit, trying the broadcast servers in order. Within two minutes
   another server must know the transaction, or it is sent there too
   ([engine.rs L559-611][c-engine-sign], [send.rs L34-38, L209-220][c-send-expiry]).
4. → `sent` only if every transaction was accepted; else `failed` with per-transaction results;
   `unknown` if the core stopped answering mid-broadcast. A wrong password also ends the send as
   `failed` (from reading `settle_send`, [glue.rs L352-383][be-glue-settle]): prepare it again.
5. `cancel_send(sN)` by the requester or an approver while `preparing`/`previewed`.

States: `preparing | previewed | signing | sent | failed | expired | cancelled | unknown`.

**Shielding** (either role): `prepare_shielding(address)` shields everything at one transparent
address, never several in one transaction (ZIP 315); `""` proposes one transaction per address above
0.001 ZEC, and after the first each goes out 2 to 10 minutes apart on its own circuit. Reviewed and
approved through `send_status`/`approve_send` ([send.rs L115-161][c-send-shield]). The app shields one
address at a time. From reading, the `""` form has two rough edges: the scheduled transactions are
held only in memory until they go out, and the backend marks the request `failed` even when the
first transaction was accepted, because scheduled entries carry `accepted: null`
([engine.rs L572-588][c-engine-spaced], [glue.rs L363-371][be-glue-settle]).

**Orchard → Ironwood (ZIP 318).** `prepare_migration("private")` → job whose result is
`{planId, preview}` with the schedule, fees, amounts made public and a `digest`.
`approve_migration(planId, digest, password)` signs **every transaction of the run at once**; the
core then proves and broadcasts them on schedule, every 30 s while synced, without asking again
unless a transfer expires or the run must be re-planned (`needsApproval`). A run that would still be
broadcasting at NU7 is refused. `pause_migration`, `resume_migration`, `cancel_migration` (either
role); `migration_status()`. `prepare_migration("now")` instead files a send request that moves all
Orchard funds in one transaction, the whole amount public ([migration.rs L1-6, L112-140][c-migration],
[glue.rs L862-880][be-glue-migration]).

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

## 6. Servers, Tor and the local node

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

A fresh install starts at `identifying` ([store.rs L257-266][n-store-toruse]), and the app preselects
it at the Node first step. So by default **blocks download directly**, not over Tor, which is
narrower than the core's catalog description ("sync over Tor"). The app states the cost: the sync
server and the internet provider see that this IP uses a Zcash wallet and when it is open, and the
sync server can tell roughly when the wallet was created, within about a day for a new wallet and
about nine days for a restored one ([QML L165-186][ui-qml-toruse]). With two operators enabled,
blocks come from the first, lookups go to the other over Tor, sends try the other first, and the
other checks the first's chain; with one operator, that operator sees both sides
([engine.rs L116-150][c-engine-split]). `set_tor_use` is refused while a wallet is open or opening.

**The fixed download grid** ([README L32-42][c-readme-grid], [cache.rs L16-21][c-grid]). Downloads and
tree states follow 1,000-block grid lines whatever the wallet holds. Chunks are fetched from the tip
down, 50 blocks a call, each chunk on its own circuit when it goes through Tor; a timed-out call is
retried on a fresh circuit, in halves. Tree states are fetched only at grid lines, and a scan that
starts mid-chunk advances the state through cached blocks. Each chunk must continue the tree state
below it. Transaction lookups go to a random server on a fresh circuit after a random 0-20 s delay,
plus up to 60 s more while sync goes direct ([enhance.rs L1-38][c-enhance]). What the grid hides is
which blocks matter to the wallet; it does not hide the IP when blocks download directly.

**Cross-check.** Every 2 minutes another operator's server compares the block at the lower of the
two tips with the chain the wallet reads (the local node's, or the sync server's); two mismatches in
a row set `lastError` ([README L43-46][c-readme-crosscheck]).

**Which Tor.** The proxy `tor` (default) is `tor_module` over IPC: each gRPC call is one HTTP/2
request it makes, with its own isolation key, and it does the TLS; no SOCKS port is involved
([core glue.rs L224-291][c-glue-tor]). The alternative is the user's own `socks5h://host:port`. The
node module polls Tor's state only while a watched network uses it
([node README L110-130][n-readme-tor]). See [platform.md](platform.md) for `tor_module` and `tor_ui`.

**Fail-closed.**
- The node module routes only servers that can be dialled as configured. With no proxy, only LAN
  servers have a route; otherwise `route_table` answers `no proxy is set`
  ([node.rs L261-297][n-route-table]).
- The backend refuses a route table that still needs a proxy with none set
  ([model.rs L138-155][be-model-routes]).
- The core refuses plain-http servers that are neither onion nor LAN, a `directFor` class other than
  `sync`/`tip`, an onion service marked direct, and a remote server that must go through Tor when
  the proxy is `direct` or does not parse ([engine.rs L67-114][c-engine-config]). A LAN name must
  resolve only to LAN addresses, a direct dial is https only, and an unreachable built-in Tor is an
  error, never a fallback to direct ([client.rs L170-234][c-connect]).
- With the local node as source, reads never fall back to public servers.

**Where the chain comes from** ([node README L57-85][n-readme-source]): `public` (the list, as Use
Tor for says), `local` (`zebrad_module` over IPC, `set_local_node(true)`), or `own` (the user's
lightwalletd, `set_own_server({url, tor, label?})`). For `local` and `own`, `set_local_sends`
chooses `servers` (default: sends, the follow-up check, the cross-check and health checks all go
through Tor whatever Use Tor for says) or `node` (no public server is contacted; Zebra's peers can
tell this computer sent it).

**The local node** ([zebrad README][zd-readme]): Zebra 7.1.0 in-process; no subprocess, no port by
default. `grpc(path, bodyBase64)` forwards one lightwalletd call; `rpc(method, paramsJson)` forwards
one JSON-RPC call from an allowlist (including `sendrawtransaction`, `getaddressutxos`,
`getaddresstxids`, `getrawtransaction`; never `stop`) ([README L45-71][zd-readme-calls]). Zebra
reaches its peers without Tor. A mainnet node keeps about 300 GB ([zebrad_ui README L13-26][zui-readme]).
`exposeLightwalletd` and `exposeJsonRpc` are off by default; the lightwalletd port has no TLS and no
authentication ([README L117-128][zd-readme-expose]).

## 7. The contracts

| module | contract | notes |
|---|---|---|
| `zcash_wallet_core_module` | [lidl](../modules/zcash_wallet_core_module/zcash_wallet_core_module.lidl) | callable by the backend only; `start_job` kinds and params in its description |
| `zcash_wallet_backend` | [lidl](../modules/zcash_wallet_backend/zcash_wallet_backend.lidl) | the API to code against |
| `zcash_node_module` | [lidl](../modules/zcash_node_module/zcash_node_module.lidl) | reads callable by anyone; events `server_health_changed(network, payload)`, `routes_changed(network)` |
| `zebrad_module` | [lidl](../modules/zebrad_module/zebrad_module.lidl) | camelCase (`getConfig`, `logTail`, event `zebradStateChanged`) |
| `zcash_wallet_cli` | [lidl](../modules/zcash_wallet_cli/zcash_wallet_cli.lidl) | mirrors the backend, but names `new_address` as `address_new`; event `job_settled` |
| `zcash_wallet_ui`, `zebrad_ui` | `.rep` in [interface.rep](../modules/zcash_wallet_ui/interface.rep), [interface.rep](../modules/zebrad_ui/interface.rep) | UI-internal; secrets cross as SLOT arguments and return values, never PROPs, and CI checks it ([UI .rep L1-2][ui-rep]) |

Backend events (snake_case): `wallet_state_changed(payload)`, `sync_progress(payload)`,
`balance_changed(payload)`, `server_health_changed(payload)` (active network only),
`job_finished(job_id, state)`, `send_status_changed(request_id, state)`, `migration_changed(payload)`.
The backend relays the core's and node module's events and polls core jobs every 500 ms
([glue.rs L289-516][be-glue-reactor]).

## 8. Platforms

All seven packages ship `darwin-arm64`, `linux-amd64`, `linux-arm64` and `windows-x86_64`
(`registry.json`). Windows builds of `zebrad_module` are cross builds and ship `zebrad_c.dll`
([zebrad README L8-10][zd-readme-platforms]). By the catalog's `size`, the core package is about
279 MB and `zebrad_module` about 286 MB. The core ships `sapling-spend.params` and
`sapling-output.params` beside the plugin; sends fail without them ([metadata.json L18-21][c-meta]).

## 9. Boundaries with other stacks

- **[Key custody](key-custody.md):** this stack is outside it. Keys live in
  `zcash_wallet_core_module`, approval is the wallet password, and no signer-manager signer can sign
  Zcash (§4).
- **[Platform](platform.md):** `tor_module` carries the wallet's and node module's Tor traffic over
  IPC, and `tor_ui` provides the `tor.manage` intent the wallet app uses. The access policy is a
  Basecamp setting (§4).
- **[Bitcoin wallet](bitcoin-wallet.md):** built to the same layout (core, backend, node module over
  Tor, in-process node, UI, CLI) and the Node sheet shares its wording
  ([QML L157-163][ui-qml-toruse]), but the Bitcoin core signs through `signer_manager_module`.
- **[Monero wallet](monero-wallet.md):** the closest relative; both keep keys in their own core and
  neither uses the signer manager. Differences at the pinned versions: the Zcash core admits only its
  backend (the Monero core has no caller check), the Zcash `configure` needs the custodian role, and
  Zcash asks for the password on every approval where Monero's password is a once-per-session unlock
  (per the Monero backend's contract).

## 10. Using this stack from another module

**Call target.** Call `zcash_wallet_backend`; the core refuses everyone else. Declare
`{"name": "zcash_wallet_backend", "version": "~0.2.0"}` in `dependencies`, which installs the core,
the node module and `tor_module` with it. Add `zebrad_module` only if you call it. Per-language call
patterns: [guides/calling-official-modules.md](../guides/calling-official-modules.md). Every value is
a JSON string; in an untyped client a JSON document arrives encoded inside a JSON string. Check once
that `caller_identity()` shows you as a module, or `prepare_send` is refused.

**Requesting a payment (recommended).**
1. From your `ui_qml`, make sure a wallet is open: `logos.request("zcash.wallet.unlock", {wallet:
   "<name from list_wallets()>"}, cb)`. The app opens its password sheet and answers `ok` only when
   that wallet ends up open; otherwise you get `another wallet is already open`, `a different wallet
   was opened`, `superseded`, `cancelled` or the open error ([QML L40-57, L361-373][ui-qml-intents]).
   Declare `"uses": [{"intent": "zcash.wallet.unlock"}]`.
2. From your core module, `prepare_send('{"recipients":[{"address":"...","amount":<zat>,"memo":"..."}]}')`.
3. The wallet app adopts any send another module requests while none is on screen, opens its review
   with `Requested by <your module name>`, and the user approves with the password
   ([UI backend L238-245][ui-cpp-adopt], [QML L296-300, L2733-2738][ui-qml-review]). If the app is
   not loaded, it picks the open send up when it loads ([L578-586][ui-cpp-recover]); the preview
   still expires 120 s after it was built. `zcash.accounts.manage` (handoff) brings the app up; that
   it then shows the review is inferred from the code, not tested.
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
- **Broadcast and watch:** not through the backend. With the local node running,
  `zebrad_module.rpc("sendrawtransaction", ...)`, `getaddressutxos`, `getaddresstxids` and
  `getrawtransaction` serve this and are ungated (Zebra reaches peers without Tor). Otherwise the
  module talks to a lightwalletd itself, for instance through `tor_module.request`.
- **Shielded swaps:** nothing here supports them.

[gaps.md](../gaps.md) tracks the ZEC swap work.

**Shared session.** One open wallet per core instance, shared with the app. Opening another wallet
closes the current one without asking; watch `wallet_state_changed` and check `name` and `network`.

## 11. Known gaps and gotchas

- **Not installable on Basecamp 0.4.2 yet.** All seven packages are unsigned 0.2.0 releases, and so is
  `tor_module` 0.2.0, which the node and core modules require. 0.4.2 installs a package under a Logos
  name only if Logos signed it, so none of them installs there; on 0.4.1 they install after the
  unsigned warning. On 2026-12-10 the catalog queued signed 0.2.1 releases of all seven and of
  `tor_module`/`tor_ui` ([#169](https://github.com/logos-co/logos-modules-release/pull/169)); they are not in the 2026-12-11 index. Read from the
  index and source, **not run**; see [platform.md](platform.md).
- **Default routing downloads blocks directly** (`identifying`), despite "sync over Tor" in the core's
  description (§6).
- **`zebrad_module` is ungated**: any module can stop the node, move its data directory or expose an
  unauthenticated lightwalletd port on any address at the next start (§4).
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
  ([send.rs L326-338][c-send-params]).
- Near NU7, sends within 3 blocks of activation and migration runs that would cross it are refused.
- The registry's dependency graph omits the optional `zebrad_module` edges (§2).
- Open: whether Basecamp resolves `optional_dependencies` from the catalog at install the same way
  for these packages (the guide covers the general case); whether incoming mempool transactions
  ever show before mining.

## 12. References

- Module cards: [zcash_wallet_core_module](../modules/zcash_wallet_core_module/README.md),
  [zcash_wallet_backend](../modules/zcash_wallet_backend/README.md),
  [zcash_node_module](../modules/zcash_node_module/README.md),
  [zebrad_module](../modules/zebrad_module/README.md), [zebrad_ui](../modules/zebrad_ui/README.md),
  [zcash_wallet_ui](../modules/zcash_wallet_ui/README.md),
  [zcash_wallet_cli](../modules/zcash_wallet_cli/README.md).
- READMEs at the pinned commits: [core][c-readme], [backend][be-readme], [node module][n-readme],
  [zebrad_module][zd-readme], [zebrad_ui][zui-readme], [wallet UI][ui-readme], [CLI][cli-readme].
- [Basecamp 0.4.0 README, access policy][bc-policy].

[core]: https://github.com/logos-co/logos-zcash-wallet-core-module/tree/75d8218d3d7778992bcd54eae42cef0961f55b98
[be]: https://github.com/logos-co/logos-zcash-wallet-backend/tree/d49db93bf6c9379e0cad0b067e8dea930e621519
[node]: https://github.com/logos-co/logos-zcash-node-module/tree/0e0d6b7c27177efc557944f222d800b954652565
[zd]: https://github.com/logos-co/logos-zebrad-module/tree/ab43ad345ea9d89ceb08750f46621389262eb508
[zui]: https://github.com/logos-co/logos-zebrad-ui/tree/3b4f4e948b17065bd6576726cb71a18061e906e2
[ui]: https://github.com/logos-co/logos-zcash-wallet-ui/tree/908ba4ca75340105c19906836aca126e81fc3c9e
[cli]: https://github.com/logos-co/logos-zcash-wallet-cli/tree/c211533df4eefc812caf4d534399566f9bc6d12c
[zebra-nix]: https://github.com/logos-co/logos-zebra-nix/tree/fce53354081bf026dbab0f300a61a9719014b6c1
[zd-8]: https://github.com/logos-co/logos-zebrad-module/commit/0f18649616772cb1bddf13f2be147b1bdf6b9705
[zd-open]: https://github.com/logos-co/logos-zebrad-module/commit/ab43ad345ea9d89ceb08750f46621389262eb508
[bc-policy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L452

[c-readme]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md
[c-readme-top]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L3-L20
[c-readme-sync]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L21-L60
[c-readme-grid]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L32-L42
[c-readme-crosscheck]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L43-L46
[c-readme-restore]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/README.md#L61-L63
[c-meta]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/metadata.json#L12-L21
[c-gate]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/gate.rs#L1-L48
[c-glue-gate]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs#L91-L110
[c-glue-tor]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs#L224-L291
[c-glue-zebrad]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/glue.rs#L293-L329
[c-keys]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/keys.rs#L1-L81
[c-keys-phrase]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/keys.rs#L35-L58
[c-storage]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/storage.rs#L17-L29
[c-wallet-files]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/wallet.rs#L32-L36
[c-jobs]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/jobs.rs#L84-L86
[c-engine-config]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L67-L114
[c-engine-split]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L116-L150
[c-engine-create]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L432-L457
[c-engine-open]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L464-L510
[c-engine-sign]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L559-L618
[c-engine-addresses]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L661-L835
[c-engine-reveal]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L729-L748
[c-engine-balances]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L773-L818
[c-engine-spaced]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L572-L588
[c-engine-signcmd]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/engine.rs#L979-L986
[c-send-head]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L1-L2
[c-send-expiry]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L34-L38
[c-send-shield]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L115-L161
[c-send-propose]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L247-L273
[c-send-preview]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L275-L324
[c-send-params]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L326-L338
[c-send-sign]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/send.rs#L340-L382
[c-migration]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/migration.rs#L112-L140
[c-history]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/history.rs#L143-L164
[c-checkpoints]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/checkpoints.rs#L66-L75
[c-grid]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/sync/cache.rs#L16-L21
[c-enhance]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/sync/enhance.rs#L1-L38
[c-progress]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/sync/driver.rs#L99-L119
[c-connect]: https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/src/net/client.rs#L170-L234

[be-readme]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md
[be-readme-roles]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L7-L26
[be-readme-sends]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/README.md#L28-L41
[be-gate-caller]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L17-L180
[be-gate-roles]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L91-L117
[be-gate-lists]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/gate.rs#L128-L180
[be-glue-head]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L1-L5
[be-glue-trait]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L20-L125
[be-glue-default]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L159-L169
[be-glue-routes]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L213-L273
[be-glue-reactor]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L289-L516
[be-glue-settle]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L352-L383
[be-glue-configure]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L519-L537
[be-glue-send]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L772-L849
[be-glue-migration]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/glue.rs#L862-L880
[be-model-jobs]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/model.rs#L28-L80
[be-model-local]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/model.rs#L132-L133
[be-model-routes]: https://github.com/logos-co/logos-zcash-wallet-backend/blob/d49db93bf6c9379e0cad0b067e8dea930e621519/rust-lib/src/model.rs#L138-L155

[n-readme]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md
[n-readme-top]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L3-L11
[n-readme-presets]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L13-L27
[n-readme-toruse]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L29-L55
[n-readme-source]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L57-L85
[n-readme-tor]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/README.md#L110-L130
[n-meta]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/metadata.json#L12-L17
[n-gate]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/gate.rs#L1-L56
[n-glue-gates]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/glue.rs#L109-L172
[n-servers]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/servers.rs#L84-L103
[n-route-table]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/node.rs#L261-L297
[n-store-toruse]: https://github.com/logos-co/logos-zcash-node-module/blob/0e0d6b7c27177efc557944f222d800b954652565/rust-lib/src/store.rs#L257-L266

[zd-readme]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md
[zd-readme-top]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L3-L6
[zd-readme-platforms]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L8-L10
[zd-readme-calls]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L45-L71
[zd-readme-ipc]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L104-L115
[zd-readme-expose]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/README.md#L117-L128
[zd-configure]: https://github.com/logos-co/logos-zebrad-module/blob/ab43ad345ea9d89ceb08750f46621389262eb508/src/zebrad_module_impl.cpp#L231-L260
[zui-readme]: https://github.com/logos-co/logos-zebrad-ui/blob/3b4f4e948b17065bd6576726cb71a18061e906e2/README.md#L13-L35

[ui-readme]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/README.md
[ui-readme-home]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/README.md#L23-L28
[ui-readme-node]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/README.md#L31-L39
[ui-rep]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/src/zcash_wallet_ui.rep#L1-L2
[ui-qml-intents]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/qml/ZcashWalletView.qml#L40-L57
[ui-qml-toruse]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/qml/ZcashWalletView.qml#L157-L186
[ui-qml-review]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/qml/ZcashWalletView.qml#L2733-L2738
[ui-cpp-adopt]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/src/zcash_wallet_ui_backend.cpp#L238-L245
[ui-cpp-recover]: https://github.com/logos-co/logos-zcash-wallet-ui/blob/908ba4ca75340105c19906836aca126e81fc3c9e/src/zcash_wallet_ui_backend.cpp#L578-L586

[cli-readme]: https://github.com/logos-co/logos-zcash-wallet-cli/blob/c211533df4eefc812caf4d534399566f9bc6d12c/README.md#L6-L17

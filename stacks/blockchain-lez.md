# Stack: Logos Blockchain (Bedrock L1) + Logos Execution Zone (LEZ L2)

**Pinned at:** Basecamp 0.4.2 (`12e3506`, 2026-12-11); amm_module 0.3.2 (`d0db0a2`), amm_ui 0.3.2 (`d0db0a2`), blockchain_module 0.4.4 (`b87a91b`), blockchain_ui 0.4.4 (`d97e77a`), lez_core 0.8.1 (`6f12c25`), lez_explorer_ui 1.4.3 (`6077cc8`), lez_indexer_module 1.2.2 (`55cf6c7`), lez_wallet_ui 1.5.0 (`1ec8b74`), logos_execution_zone 1.0.0 (`01ceef1`), oracle_module 0.1.1 (`d0db0a2`), token_module 0.1.2 (`d0db0a2`), token_ui 0.1.2 (`d0db0a2`).

Twelve catalog packages from the `logos-blockchain` org, as shipped in the default catalog
`logos-co/logos-modules-release` (index 2026-12-17T12:29Z). Since the 2026-11-04 revision of this page
the L1 node and the LEZ wallet line both moved to their 0.4 releases. `lez_core` jumped from 0.5.1 to **0.8.0**
(LEZ v0.4.1): it now embeds a **LEZ sequencer**, encrypts the wallet under a password, charges fees,
and changed almost every signature (0.8.1 is the same code, released again to be signed). The explorer dropped
`lez_indexer_module` and reads through that embedded sequencer instead. On 2026-12-17 `lez_wallet_ui` 1.5.0 became the
**LEZ App** (wallet, bridge and an Explorer tab, with a backend module), and `lez_explorer_ui` 1.4.3 was released
archived, its last release. The LEZ App and `blockchain_ui` 0.4.4 now ask and answer the bridge's intents only through
`intents_module` (see [`lez_wallet_ui`](#lez_wallet_ui)). The DEX, token and oracle packages kept their code (on 2026-12-04 the DEX and
token were re-released unchanged and unsigned, to drop a revoked signature, then signed with the new key: the DEX on
2026-12-11, the token and oracle on 2026-12-14), so `lez_core` still has **consumers with incompatible ranges**
(see [The LEZ split](#the-lez-split-lez_core-043-vs-080)). On Basecamp 0.4.2 every package here now installs from the
catalog except `logos_execution_zone` 1.0.0, which is unsigned: on 2026-12-14 the catalog published signed releases
of the LEZ packages and re-published `lez_core` 0.4.3 signed (see [Gotchas](#gotchas--open-questions)).
Three independent chains of modules sit here. They share no process state and talk to different networks:

1. **L1 node.** `blockchain_module` runs a full Bedrock node in-process; `blockchain_ui` drives it, and since 0.4.3
   can bridge the node's funds into a LEZ account (see [`blockchain_ui`](#blockchain_ui)).
2. **LEZ wallet and node.** `lez_core` 0.8.1 wraps the Rust `core_ffi` (wallet plus sequencer). Its wallet
   talks HTTPS to a LEZ sequencer (default `https://testnet.lez.logos.co`) or to a sequencer embedded in the same
   `lez_core` process. `lez_wallet_ui` and `lez_explorer_ui` call it on the 0.8 line. `amm_module`, `amm_ui`,
   `token_module`, `token_ui` and `oracle_module` call it on the legacy `0.4.3` line. No one `lez_core`
   version satisfies both groups' ranges (see [the split](#the-lez-split-lez_core-043-vs-080)).
3. **LEZ read side.** The LEZ App's Explorer tab (and the archived `lez_explorer_ui`) starts `lez_core`'s embedded
   sequencer as a follower of a LEZ channel, reading an L1 node's HTTP API, and browses it. On devnet the tab reads
   that network's indexer over HTTP instead. `lez_indexer_module` still ships but nothing in the
   catalog uses it any more.

`logos_execution_zone` 1.0.0 is in the index but is an accidental re-release of the pre-rename
`lez_core` from June 2026. Do not use it (see [§logos_execution_zone](#logos_execution_zone-superseded)).
The RLN modules (`rln_module`, `rln_lez_module`, `membership_allocation_client_module`, `membership_allocation_module`)
belong to the messaging stack. `rln_lez_module` reads the LEZ chain and sends registration and funding transactions with a wallet of its
own, not through `lez_core`; see [messaging.md](messaging.md).

Source was read at the commits the catalog pins (`registry.json` → `source.commit`). The AMM, token and oracle
wrappers were followed to `logos-blockchain/lez-programs@d0db0a2`, and `lez_core`'s Rust library to
`logos-blockchain/logos-execution-zone@3478211` (tag `v0.4.1`). The legacy `lez_core` 0.4.3 was read at
`logos-blockchain/logos-execution-zone-module@e02937c` (its `lez-0.2.4` wallet-ffi is LEZ `80a648a`). The other
`lez_core` consumer, `accounts_ui` (platform stack), was read at `logos-co/logos-accounts-ui@eac75c2`. The
`lez_core` contract below is the atlas's `modules/lez_core/lez_core.lidl`, built from
`github:logos-blockchain/logos-execution-zone-module/6f12c25#lidl`.

## Modules

| module | type | role | holds keys? | depends on (manifest) | catalog version |
|---|---|---|---|---|---|
| `blockchain_module` | core | Bedrock L1 node + node wallet, PoW, channel deposits | **yes**: node `keystore.yaml` (ed25519 + zk) | — | 0.4.4 |
| `blockchain_ui` | ui_qml | node onboarding, dashboard, wallet, mining, rewards, LEZ channel deposit and bridge; its intents through `intents_module` | no (drives the module; can copy the keystore) | `blockchain_module ~0.4.0` | 0.4.4 |
| `lez_core` | core | LEZ wallet (accounts, transfers with fees and dry runs, generic/private txs, program deploy, bridge withdraw) and an embedded LEZ sequencer with block/tx/account queries | **yes**: BIP39-derived key tree in `storage.json` (encrypted when a password is given); a channel signing key in its sequencer home | — | 0.8.1 |
| `lez_wallet_ui` | ui_qml | the **LEZ App**: wallet (password, accounts, 6 transfer rails with fee edits and simulation), bridge both ways (withdraw greyed out), and an Explorer tab over `lez_core`'s embedded sequencer or a network's indexer; answers `lez.choose_deposit_account` through `intents_module` | no (mnemonic shown once; sets up a sequencer home inside `lez_core`) | `lez_core >=0.8.0`; optional `blockchain_module >=0.4.0` | 1.5.0 |
| `lez_indexer_module` | core | LEZ channel indexer (RocksDB), JSON query API, on LEZ v0.3.1; no consumer in the catalog | no | — | 1.2.2 |
| `lez_explorer_ui` | ui_qml | **archived** LEZ block explorer over `lez_core`'s embedded sequencer; now the LEZ App's Explorer tab | no wallet keys (sets up a sequencer home inside `lez_core`) | `lez_core >=0.8.0` | 1.4.3 |
| `amm_module` | core | Logos DEX logic (quotes, swaps, liquidity, admin) over `lez_core` | no (signs via `lez_core`) | `lez_core` **exactly `0.4.3`** | 0.3.2 |
| `amm_ui` | ui_qml | Logos DEX app | no | `lez_core` exactly `0.4.3`, `amm_module` | 0.3.2 |
| `token_module` | core | LEZ Token Program: inspect definitions/holdings, create, transfer, mint, burn, NFT print | no (signs via `lez_core`) | `lez_core` exactly `0.4.3` | 0.1.2 |
| `token_ui` | ui_qml | Token app: create and inspect Token Program assets, with its own wallet onboarding | no (mnemonic shown once) | `lez_core` exactly `0.4.3`, `token_module` | 0.1.2 |
| `oracle_module` | core | TWAP oracle feeds: create and update price accounts, record ticks, publish prices | no (signs via `lez_core`) | `lez_core` exactly `0.4.3` | 0.1.1 |
| `logos_execution_zone` | core | **superseded** old name of `lez_core` | yes | — | 1.0.0 (linux only) |

Variants: every package above ships `darwin-arm64`, `linux-amd64`, `linux-arm64`, and `logos_execution_zone` ships
linux only. `lez_explorer_ui` 1.4.3 also ships `windows-x86_64` (1.4.2 dropped an unused `krb5` runtime dependency
that broke its Windows build), but `lez_core` has no Windows build: 0.8.1 publishes only
its contract for Windows, since LEZ's core library has none
([flake.nix#L39-L48](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/flake.nix#L39-L48)),
so on Windows the explorer's dependency cannot be installed (inferred, not run). `lez_wallet_ui` 1.4.1 shipped
`windows-x86_64` too; 1.5.0 drops it again, as `blockchain_ui` does: the app cannot run without `lez_core`, and its
Windows build stopped at `blockchain_module`'s contract, which is not published for Windows
([#80](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/80)). Manifests use two dependency spellings:
objects (`{"name","version"}`) and bare strings (`amm_ui`'s and `token_ui`'s `amm_module` / `token_module`,
mixed with an object for `lez_core`, and `accounts_ui`'s `lez_core`). Both are valid LGX. A bare string is an
unranged dependency. `blockchain_ui` 0.4.x is back to an object with a range (0.3.5 had a bare string); 0.4.3
narrows it from `>=0.4.0` to `~0.4.0`. `lez_wallet_ui` 1.5.0 adds `optional_dependencies: [{"name": "blockchain_module",
"version": ">=0.4.0"}]`, which the registry's dependency list does not show. The builder documents an optional dependency as
loaded with the module when it is installed and never required
([configuration.md#L330-L341](https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L330-L341)).

## How it fits together

```mermaid
flowchart LR
  subgraph L1["Bedrock L1 (p2p)"]
    NET1[("L1 network")]
  end
  subgraph LEZ["LEZ testnet (v0.4.x)"]
    SEQ[("sequencer<br/>testnet.lez.logos.co")]
  end
  subgraph LEZL["LEZ testnet legacy (v0.2.x)"]
    SEQL[("sequencer<br/>testnet-legacy.lez.logos.co")]
  end
  BUI["blockchain_ui"] -->|"result calls + block events"| BCM["blockchain_module<br/>in-process node, HTTP API"]
  BCM <--> NET1
  WUI["lez_wallet_ui (LEZ App)<br/>backend lez_wallet_ui_backend"] -->|"open(..., force_rpc = true);<br/>Explorer tab: start_sequencer, get*"| LC["lez_core 0.8.1<br/>core_ffi (LEZ v0.4.1)<br/>wallet + embedded sequencer"]
  WUI -.->|"optional: get_cryptarchia_info, get_chain_id"| BCM
  EXP["lez_explorer_ui<br/>(archived)"] -->|"start_sequencer, get*"| LC
  ACC["accounts_ui<br/>(platform stack, unranged)"] -.-> LC
  EXT["your module<br/>lp_client_create(lez_core)"] --> LC
  LC -->|"wallet: JSON-RPC over HTTPS"| SEQ
  LC -->|"embedded sequencer follows a channel<br/>via bedrock_config.node_url"| BCM
  AUI["amm_ui"] --> AM["amm_module<br/>amm_ffi"] --> LCL["lez_core 0.4.3<br/>wallet_ffi (LEZ v0.2.4 legacy)"]
  AUI --> LCL
  TUI["token_ui"] --> TM["token_module<br/>token_ffi"] --> LCL
  TUI --> LCL
  OM["oracle_module<br/>oracle_ffi"] --> LCL
  LCL -.->|"programs deployed here"| SEQL
  SEQ -.->|"inscribes channel"| NET1
  IDX["lez_indexer_module<br/>(no consumer, LEZ v0.3.1)"] -.->|"bedrock_config.addr"| BCM
  BCM -.->|"channel_deposit (L1 to L2)"| SEQ
  LC -.->|"bridge_withdraw (L2 to L1; refused on LEZ v0.4.1)"| NET1
  INT["intents_module<br/>(bundled, platform stack)"]
  BUI -.->|"asks lez.choose_deposit_account;<br/>answers blockchain.bridge, blockchain.receive_address"| INT
  WUI -.->|"asks blockchain.bridge, blockchain.receive_address;<br/>answers lez.choose_deposit_account"| INT
```

Two `lez_core` boxes are drawn because the catalog's manifests demand two different versions, and the dependency
gate checks against one installed `lez_core` (see below). The legacy sequencer edge is from the programs'
deployment record, not from `lez_core`'s defaults, which still name `testnet.lez.logos.co`. That
`testnet.lez.logos.co` runs LEZ v0.4.x is inferred from the wallet line that targets it, not checked.

---

<a id="the-lez-split-lez_core-043-vs-05x"></a>

## The LEZ split: `lez_core` 0.4.3 vs 0.8.0

**The catalog ships LEZ modules whose `lez_core` ranges no single installed version satisfies.** This is read
from the manifests and the dependency gate; the runtime outcome is **unverified** (below).

| group | modules | declares `lez_core` | built against | LEZ line |
|---|---|---|---|---|
| wallet and explorer | `lez_wallet_ui` 1.5.0, `lez_explorer_ui` 1.4.3 | `>=0.8.0` | `lez_core` 0.8.0 (`bffb708`) | LEZ **v0.4.1** |
| programs | `amm_module` 0.3.2, `amm_ui` 0.3.2, `token_module` 0.1.2, `token_ui` 0.1.2, `oracle_module` 0.1.1 | exactly `"0.4.3"` | `lez_core` 0.4.3 | LEZ **v0.2.x legacy** (`lez_core` 0.4.3 links LEZ `80a648a`, the v0.2.4 wallet-ffi) |
| platform stack | `accounts_ui` 0.4.2 | bare `"lez_core"` (unranged) | `lez_core` `fdd6a75` (a 0.5.1-era commit) | whatever is installed |

- **The catalog offers** `lez_core` 0.4.0, 0.4.1, 0.4.2, 0.4.3, 0.5.0, 0.5.1, 0.8.0 and 0.8.1. 0.8.0 was released
  2026-11-30; 0.8.1 (2026-12-14) is its code under a new number, signed, and is the catalog's "latest"
  ([#89](https://github.com/logos-blockchain/logos-execution-zone-module/pull/89),
  [#92](https://github.com/logos-blockchain/logos-execution-zone-module/pull/92)). 0.6.x and 0.7.x exist only in the source history
  ([107d74c](https://github.com/logos-blockchain/logos-execution-zone-module/commit/107d74c) "bump to 0.7.0",
  [cfcbc33](https://github.com/logos-blockchain/logos-execution-zone-module/commit/cfcbc33) "release 0.7.1").
  No catalog package declares a 0.5.x range any more. 0.4.3 was published on 2026-10-16 from branch
  `release/lez-0.2.4`
  ([e02937c](https://github.com/logos-blockchain/logos-execution-zone-module/commit/e02937cc9248dabc684c3b1d7daaa8431be27bff),
  "bump LEZ to the 0.2.4 wallet fix and release as 0.4.3").
- **0.4.3 was re-published signed on 2026-12-14**, under the same version number: a new `.lgx` with a new sha256
  (`65c504f2…`, was `ae388fc8…`). Catalog [#174](https://github.com/logos-co/logos-modules-release/pull/174) added a
  second `lez_core` submodule, `logos-execution-zone-module-lez-0.2`, at the same `e02937c`, removed the unsigned
  October release, and let the signed pipeline build and publish it again
  ([a66485f](https://github.com/logos-co/logos-modules-release/commit/a66485f70995a9f026f129325b6c2673327a9a02)). The
  release's tag points at catalog commit `924f903`, whose new submodule is `e02937c`. In indexes 2026-12-11 and 2026-12-15 the
  `linux-amd64` and `linux-arm64` variant hashes are identical and only `darwin-arm64` differs, so the code is the
  same; the macOS rebuild was not compared (**unverified**). The index keeps one `lez_core` entry with both lines in
  its version list. 0.8.1 and 0.4.3 are the only signed `lez_core` releases, so on Basecamp 0.4.2 each line now
  installs from the catalog; the split below still holds ([Gotchas](#gotchas--open-questions)).
- **Why the programs group is pinned.** The five packages are wrappers over `lez-programs@d0db0a2`, whose
  `flake.nix` pins `lez_core` to the 0.4.3 release (`673d115`, "branch `release/lez-0.2.4`") and calls it
  the "LEZ v0.2.4 legacy wallet-ffi" ([flake.nix#L38-L59](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/flake.nix#L38-L59)).
  The stated reason is that the legacy wallet-ffi's storage, config schema and RPC match the deployed legacy sequencer and
  the guests already on chain, and that its 4-argument `send_generic_public_transaction` needs no Borsh migration.
  The wrapper commits say the same ("pin lez-programs to lez-v0.2.x … (lez_core 0.4.3)", e.g.
  [logos-amm-module@81b485c](https://github.com/logos-blockchain/logos-amm-module/commit/81b485c)).
- **The ABIs differ, so a loose range would not save you.** `lez_core` 0.4.3 has `create_new(config, storage, statistics, password)`,
  `open(config, storage, statistics)`, a **4**-argument `send_generic_public_transaction` and the built-in `token_elf()` / `amm_elf()`
  ([lez_core_module.h#L33-L85](https://github.com/logos-blockchain/logos-execution-zone-module/blob/e02937cc9248dabc684c3b1d7daaa8431be27bff/src/lez_core_module.h#L33-L85)).
  0.8.0 has `create_new(config, storage, password, force_rpc)`, `open(config, storage, password, force_rpc)`, an
  **8**-argument `send_generic_public_transaction` and no `*_elf()` (see [Version drift](#using-lez_core-from-another-module)).
- **`accounts_ui` is on neither line.** It declares `lez_core` with no range, so an install resolves the newest,
  0.8.1. Its flake (0.4.2, unchanged here) builds it against `lez_core` `fdd6a75` (`"version": "0.5.1"`), and its one write calls the 0.5.1
  6-argument `send_generic_public_transaction(account_ids, signing_requirements, instruction, program_id, payer, shards)`
  ([AccountsBackend.cpp#L320-L349](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L320-L349)).
  That does not match 0.8.0's 8 arguments or 0.4.3's 4. How a call with the wrong argument count fails over
  QtRO is **unverified**; the UI reports a missing `success` as "the wallet refused the transaction". See `stacks/platform.md`.
- **The gate.** liblogos refuses to load a module whose installed dependency does not satisfy its declared range
  ([guides/calling-official-modules.md §1](../guides/calling-official-modules.md)). The wallet and explorer need
  `>=0.8.0` and the five program packages need `0.4.3`, so no single installed `lez_core` satisfies both groups.
  Whether Basecamp's Package Manager installs both `lez_core` versions side by side, refuses the second install,
  or replaces the first is **unverified**: nothing was installed or loaded to find out. How liblogos reads a bare
  `0.4.3` (as an exact version) is also **unverified**.
- **The LEZ releases behind the lines.** LEZ v0.4.0 (2026-11-27) moved Bedrock to `logos-blockchain` 0.4.0-rc.2
  with a `V2` era schema, removed cross-zone messaging, changed program image ids (risc0 3.1.0), encrypted wallet
  storage ("existing wallets need migrating") and changed the transaction, fee and FFI formats. v0.4.1 (2026-11-30)
  binds signatures to the zone ("Transactions and approvals made for an earlier chain are refused"), changes builtin
  program image ids again and moves to `logos-blockchain` 0.4.0
  ([releases](https://github.com/logos-blockchain/logos-execution-zone/releases)). The legacy line is
  v0.2.4-lez-legacy (2026-10-13). The programs' deployment record lists a separate sequencer for it,
  `https://testnet-legacy.lez.logos.co/`, with the token, AMM, `twap_oracle` and `token_mint_authority` programs
  built from tag `v2.0.1` ([DEPLOYMENTS.md#L5-L21](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/DEPLOYMENTS.md#L5-L21)),
  and its runbook tells you to point the wallet's `sequencers` list there
  ([docs/testnet-runbook.md#L58-L64](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/docs/testnet-runbook.md#L58-L64)).
  The legacy wallet's default config still names `https://testnet.lez.logos.co` ([config.rs#L78-L88](https://github.com/logos-blockchain/logos-execution-zone/blob/80a648a155e524cf869b62778871b95cd6ac36a3/lez/wallet/src/config.rs#L78-L88)),
  so a fresh `token_ui` or `amm_ui` wallet that nobody edits would talk to the v0.4 testnet with a v0.2.4 wallet.
  Whether that works, whether the legacy sequencer is still up, and whether the programs exist on the v0.4 chain
  are all **unverified**; only the legacy deployment is recorded, and v0.4.0 changed program image ids.

What to do: if you depend on `lez_core` yourself, choose a line and pin to it: `">=0.8.0"` for the wallet line,
`"0.4.3"` to sit beside the DEX, token and oracle modules. An unversioned dependency lands on the newest, 0.8.1,
and then cannot coexist with the programs group. On Basecamp 0.4.2 only a signed `lez_core` installs: 0.8.1 satisfies
`>=0.8.0`, and the re-published 0.4.3 satisfies `"0.4.3"` ([Gotchas](#gotchas--open-questions)).

---

## `lez_core` — LEZ wallet and embedded sequencer

Repo `logos-blockchain/logos-execution-zone-module@6f12c25` (0.8.1). A universal (Qt-free) C++ class,
`LEZCoreModule : LogosModuleContext`, over `core_ffi` (the wallet's `wallet_ffi_*` plus `sequencer_ffi_*`) from
`logos-execution-zone` tag `v0.4.1` (`3478211`, locked in `flake.lock`) —
[flake.nix#L16-L33](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/flake.nix#L16-L33).
0.8.1 is 0.8.0 (`bffb708`) with the same source and `flake.lock`, released again so that it is signed. Only the
version and `flake.nix` change: for Windows it now builds only the contract, since the signed pipeline also builds
Windows and otherwise would not publish the module, and a dependent's Windows build still finds `lez_core`
([compare](https://github.com/logos-blockchain/logos-execution-zone-module/compare/bffb708...6f12c25)).
API = [src/lez_core_module.h#L32-L199](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L32-L199).
No events. `metadata.json` declares `capabilities: []` and no `concurrency` key. The repo's `README.md` is
build instructions only.

### The model: one wallet and one sequencer per process

`lez_core` holds a single `WalletHandle* walletHandle` and a single `SequencerServiceFFI* sequencerHandle`
([h#L192-L197](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L192-L197)).
Basecamp loads each core module once, so **every caller in a session shares whichever wallet was opened first,
and whichever sequencer was started** — the AMM README says so for the wallet
([modules/amm/README.md#L73-L79](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/amm/README.md#L73-L79)).
(That is per loaded `lez_core`; whether two versions can be loaded at once is **unverified**, see [the split](#the-lez-split-lez_core-043-vs-080).)
There is no close/switch method for the wallet. `open` and `create_new` refuse while a wallet is open
([cpp#L1292-L1326](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1292-L1326),
[L1400-L1429](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1400-L1429)).

`create_new` and `open` take a `force_rpc` flag that picks how the wallet reaches the chain:

- `force_rpc = true`: the wallet builds an HTTP client for `sequencer.sequencer_addr` in its config file
  (default `https://testnet.lez.logos.co`). `lez_wallet_ui` 1.5.0 always does this.
- `force_rpc = false`: the wallet uses the sequencer embedded in this `lez_core` (`start_sequencer`, below).
  With none running, `create_new` returns `""` and `open` returns 99.
  core_ffi requires that "a non-null sequencer must outlive the returned handle"
  ([lifecycle.rs#L116-L141](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/wallet/lifecycle.rs#L116-L141)),
  but `stop_sequencer` and `reset_storage` free the sequencer without checking whether the open wallet borrows it
  ([cpp#L1262-L1286](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1262-L1286);
  `sequencer_ffi_stop_sequencer` drops the box). A wallet opened this way is left with a dangling sequencer as
  soon as any module stops or restarts the sequencer, which the LEZ App's Explorer tab and `lez_explorer_ui` do on
  every start. This is read from
  the source and was not run: **unverified** at runtime, but avoid `force_rpc = false` unless you own the sequencer.

Known openers and where they put the wallet:

| opener | config / storage | source |
|---|---|---|
| `lez_wallet_ui` 1.5.0 | `<wallet_dir()>/config.json`, `storage.json`, where `wallet_dir()` is now `<instance persistence>/wallet/` (0.5.1 returned the instance directory itself, so 1.2.2 wallets sit one level up). Since 1.5.0 a second wallet (another network, say) goes beside the first in `wallet-2/`, `wallet-3/`, … up to 99, never over it. Opened with the password and `force_rpc = true`; remembered in `QSettings("Logos","ExecutionZoneWalletUI")` and unlocked from the home screen. Its Explorer tab also sets up and starts the embedded sequencer from `sequencer_dir()` ([below](#the-explorer-tab)) | [LEZWalletBackend.cpp#L379-L382](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L379-L382), [L830-L900](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L830-L900); [cpp#L389-L402](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L389-L402) |
| `amm_ui`, `token_ui` (same shared `WalletController` code, legacy `lez_core` 0.4.3) | `~/.lee/wallet/wallet_config.json`, `storage.json`, plus a `statistics.json` path that only 0.4.3 accepts (`LEE_WALLET_HOME_DIR` overrides). Both UIs therefore open the same files | [WalletController.cpp#L50-L61](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/shared/wallet/src/WalletController.cpp#L50-L61) |
| `accounts_ui` (platform stack) | opens nothing; signs with whatever wallet is open, choosing as fee payer the first public account holding 80,000,000 units (or env `LOGOS_ACCOUNTS_LEZ_PAYER`) | [AccountsBackend.cpp#L351-L375](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L351-L375) |
| `lez_explorer_ui` 1.4.3 (archived) | opens no wallet; sets up and starts the embedded sequencer from `sequencer_dir()` | [below](#lez_indexer_module--lez_explorer_ui) |
| any other caller | whatever paths it passes | — |

"Is a wallet already open?" idiom used by the AMM and token apps and by the wallet UI: `get_sequencer_addr()` non-empty, or
`list_accounts()` non-empty ([LogosWalletProvider.cpp#L329-L336](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/shared/wallet/src/LogosWalletProvider.cpp#L329-L336)).

### Method surface (LIDL @ 6f12c25, version "0.8.1")

`name()`, `version()` and `lidl()` are no longer declared by the module. The C++ SDK generates them for every
module from `metadata.json` and keeps them out of the published `.lidl`
([lidl_compat.h#L75-L95](https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp-generator/experimental/lidl_compat.h#L75-L95)),
so `version()` now answers the manifest version rather than a hand-kept literal.

Lifecycle / config

| method | returns | notes |
|---|---|---|
| `wallet_dir()` / `sequencer_dir()` | tstr | `<instance persistence>/wallet` and `/sequencer`, created on demand; `"-"` when the host gave no persistence dir ([cpp#L389-L417](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L389-L417)) |
| `create_new(config_path, storage_path, password, force_rpc)` | tstr | the **BIP39 mnemonic**, `""` on failure, if already open, or with `force_rpc = false` and no sequencer. A missing config file is written with the default (sequencer `https://testnet.lez.logos.co`). The new wallet's sync cursor starts at the chain tip, or at genesis if the node is unreachable ([lifecycle.rs#L116-L141](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/wallet/lifecycle.rs#L116-L141)) |
| `open(config_path, storage_path, password, force_rpc)` | int | 0 ok; 25 `WrongPassword` (wrong password, damaged file, or a non-empty password for an unencrypted file); 99 if already open or no sequencer without `force_rpc` |
| `save()` | int | writes `storage.json` (sealed when the wallet has a password). State is in memory until `save()` or a sync |
| `restore_storage(mnemonic, depth)` | int | needs an open wallet; replaces its key tree and labels and resets the sync cursor to 0 ([storage/mod.rs#L104-L114](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/mod.rs#L104-L114)). Lost its `password` argument in 0.8.0. What `depth` means is not documented in the module (unverified) |
| `reset_storage(config_path, clean_wallet_data)` | int | stops the sequencer and deletes `<sequencer_dir()>/rocksdb-<channel_id>`, reading the channel id from `config_path`'s `bedrock_config.channel_id` (must be 64 hex). With `clean_wallet_data` and a wallet open it also deletes `<wallet_dir()>/storage.json`, whichever file the wallet was actually opened from, and leaves the wallet open in memory ([cpp#L1338-L1398](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1338-L1398)) |
| `get_sequencer_addr()` | tstr | `""` when no wallet is open |

Wallet storage is now encrypted under a non-empty password: AES-256-GCM under an Argon2id key, while an empty
password leaves it plaintext ([storage/mod.rs#L59-L79](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/mod.rs#L59-L79)).
core_ffi also has `wallet_ffi_set_password` and `wallet_ffi_storage_is_encrypted`, but `lez_core` wraps neither,
so a caller cannot change the password or ask whether a file needs one.

Embedded sequencer ([cpp#L1129-L1290](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1129-L1290); the argument fields are documented in the header and in
[sequencer/api/lifecycle.rs#L38-L155](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/sequencer/api/lifecycle.rs#L38-L155))

| method | returns | notes |
|---|---|---|
| `setup_sequencer(home, json_args)` | tstr | like `sequencer_service setup`: writes the config from `{"config": <path>, "funding_public_key": <hex>, "create_channel"?: bool}`, a channel signing key (`<home>/channel_signing_key`) and the Bedrock funding public key into `home` (`""` = `sequencer_dir()`). Returns the channel signing **public** key, "the key to stake"; `""` on failure. Refuses a home already set up and keeps an existing signing key |
| `is_sequencer_set_up(home)` | bool | whether `<home>/sequencer_config.json` exists |
| `start_sequencer(home, json_args)` | int | like `sequencer_service start`; `json_args` overrides `config`, `create_channel`, `wait_for_channel`, `channel_signing_key_file`, `funding_public_key`, `bedrock_node_url`, `channel_id`, `rpc_listen_address`, `metrics_listen_address`, `gossip_listen_addr`, `gossip_bootstrap_peers`. Runs on its own thread and waits 1 s: an early failure is returned, a later one shows in `getStatus`. It reads Bedrock at the config's `bedrock_config.node_url` and serves an RPC on `127.0.0.1:3040` by default, which "has no caller auth" ([start.rs#L62-L69](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/sequencer/service/src/start.rs#L62-L69)). **A second start while one is running returns 0**, the same as success ([cpp#L1220-L1225](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1220-L1225)) |
| `stop_sequencer()` / `sequencer_is_healthy()` | int / bool | stopping a start still in flight stops it once it is up; health is "every task still running" (gossip excluded) |
| `init_logger(level)` | — | the sequencer's log level |

Sequencer queries ([h#L154-L183](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L154-L183)) read the **embedded** sequencer's store and return `""` when it is not started:
`getAccount(id)` (Base58 or hex), `getBlockById(id)`, `getBlockByHash(hash)`, `getTransaction(hash)` (with its
`block_id` and `receipt`), `getBlocks(before, limit)` (`before = ""` for the tip), `getLastFinalizedBlockId()`,
`getTransactionsByAccount(id, offset, limit)` and `getStatus()` → `{"state":"Starting"}`,
`{"state":"StartFailed","error_code":n}`, or `{state: "Bootstrapping"|"Online", height, target_slot, replayed_up_to_slot, is_our_turn}`.
They keep `lez_indexer_module`'s method names, so the explorer could swap one for the other.

Accounts and reads

| method | returns |
|---|---|
| `create_account_public()` / `create_account_private()` | 64-hex account id, `""` on error |
| `list_accounts()` | `[{"account_id": hex32, "is_public": bool}]` |
| `get_balance(account_id_hex, is_public)` | decimal string of a u128 (lepta), `""` on error |
| `get_account_public(id)` / `get_account_private(id)` | JSON string `{"nonce": decimal string, "actor_states": [{"program": hex32, "data": hex}]}` (0.5.1: hex `nonce`, `shards`) |
| `get_public_account_initial_key(id)` | hex32 key commitment (renamed from `get_public_account_key`; "Schnorr is the only key type, so the commitment alone identifies the key") |
| `get_private_account_keys(id)` | `{"nullifier_public_key": hex32, "viewing_public_key": hex}` — the **public** key node a recipient hands out; no secrets despite the name |
| `account_id_to_base58(hex)` / `account_id_from_base58(b58)` | tstr |
| `sync_to_block(block_id)` | int FFI code |
| `get_last_synced_block()` / `get_current_block_height()` | int (0 on error; height is a sequencer round-trip) |
| `poll_transaction_status(tx_hash_hex)` | bool found |
| `get_fee_state()` | `{height, base_fee_exec, base_fee_stor, next_base_fee_{exec,stor}_{floor,ceiling}, max_gas_exec, max_gas_stor}`, decimal strings |
| labels: `check_label_available(label)` → bool; `add_label(label, id, is_private)` → int; `resolve_label(label)` → `"Public/<hex>"` \| `"Private/<hex>"` \| `""`; `get_all_labels_for_account(id, is_private)` → `[tstr]` | |

Value-moving calls. Every send takes two trailing arguments, `fee_params_json` and `dry_run`
([h#L83-L99](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L83-L99)):

- `fee_params_json`: `""` for the wallet's defaults, or an object with any of `gas_limit`, `max_fee`, `tip`,
  `headroom_blocks` (decimal strings or numbers), `payer`, `refund_to` (account ids, Base58 or hex), `payer_is_public` and
  `allow_revert` (bools). An unknown key is an error ([marshalling.cpp#L569-L615](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_ffi_marshalling.cpp#L569-L615)).
  The overrides are set on the shared wallet handle for that one call and cleared afterwards
  ([cpp#L180-L243](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L180-L243)).
- `dry_run`: simulate instead of sending. `tx_hash` is then empty and `dry_run` holds the report
  (`fee_state`, `cycles`, `fee_at_head`, `reserve_at_head`, `wire_bytes`, `revert_reason`, …).
- Every call returns `{"success": bool, "tx_hash": str, "is_dry_run": bool, "dry_run": {…}|null, "fee": {…}|null, "error": str}`;
  `fee` is what the send declared or would declare, with `kind` `public` or `private`
  ([marshalling.cpp#L517-L645](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_ffi_marshalling.cpp#L517-L645)).
  A public send that would revert and still pay its fee is not sent (FFI error 26 `WouldRevert`) unless `allow_revert` is set.

`amount_le16_hex` is exactly 32 hex chars: a u128 **little-endian** in lepta (1 token = 10^9 lepta,
per [LEZWalletBackend.cpp#L65-L116](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L65-L116); the wallet UI labels the unit `TestToken`).

| method (each `+ fee_params_json, dry_run`) | from → to |
|---|---|
| `transfer_public(from_hex, to_hex, amt)` | public → public. A fresh public account is claimed by its first funded transfer; "there is no separate registration under fees" ([h#L92-L94](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L92-L94)) |
| `transfer_shielded(from_hex, to_keys_json, amt)` | public → someone's private key node (`to_keys_json` = `get_private_account_keys` shape) |
| `transfer_shielded_owned(from_hex, to_hex, amt)` | public → own private account |
| `transfer_deshielded(from_hex, to_hex, amt)` | private → public |
| `transfer_private(from_hex, to_keys_json, amt)` | private → someone's key node |
| `transfer_private_owned(from_hex, to_hex, amt)` | private → own private account |
| `bridge_withdraw(from_hex, bedrock_account_pk_hex, amount: uint)` | LEZ → L1 Bedrock; amount is a **u64**, not le16 hex. LEZ v0.4.1's bridge program takes only deposits and panics on anything else, "Withdraws are disabled in the current version of LEZ" ([bridge/src/main.rs#L18-L25](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/programs/bridge/src/main.rs#L18-L25)), so a withdrawal cannot succeed there; the LEZ App greys its form out (read from the source, not run) |

Generic / program calls ([h#L101-L138](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L101-L138)) also return
`"secrets": [hex32...]`:

- `send_generic_public_transaction(account_ids: [tstr], root_mention: uint, signing_requirements: [bool], message: bstr, payer_account_id_hex, actor_state_program_account_ids_hex: [tstr], fee_params_json, dry_run)`.
  `message` is the Borsh-serialized message. `root_mention` is the "index into `account_mentions` of the actor the
  message is delivered to" ([generic_transaction.rs#L266-L277](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/wallet/generic_transaction.rs#L266-L277));
  there is no `program_id_hex` any more. `payer` `""` = self-pay from the first funded signer.
  **Pass a non-empty `actor_state_program_account_ids_hex` entry for every account.** The header says the list may
  be empty, or contain `""` for "the called program's actor_state", but `buildAccountMentions` has no default since
  the merge [32ad8ac](https://github.com/logos-blockchain/logos-execution-zone-module/commit/32ad8ac) and returns
  `{"success": false, "error": "…actor_state_program_account_ids_hex[0] is required…"}` for either
  ([cpp#L22-L57](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L22-L57)).
  Read from the source; the module's tests do not exercise the empty case.
- `send_generic_private_transaction(account_ids, root_mention, message: bstr, program_elf: bstr, program_kind_json, program_dependencies: [bstr], dependency_kinds_json: [tstr], actor_state_program_account_ids_hex, fee_params_json, dry_run)`.
  `program_kind_json` = `{"kind":"disclosed"|"shadow"|"undisclosed","account_id":hex,...}`; an empty `program_elf`
  runs a disclosed program natively. How `bstr` arrays are JSON-encoded over `lp_*` is unverified.
- `send_generic_private_transaction_with_accounts(accounts_json: [tstr], …same…)` (new): each account is described as
  `private_owned`, `public`, `public_no_sign` or `private_foreign` (another user's key node), so a private
  transaction can mention public accounts and create accounts for other users.
- `send_program_deployment_transaction(header_account_id_hex, segment_account_ids_hex: [tstr], program_elf: bstr, immutable: bool, payer_account_id_hex, fee_params_json, dry_run)` — one segment account per 96 KiB; payer must be funded or the sequencer answers `PayerCannotFund`.
  LEZ v0.4.1 refuses a program over 8 load segments or 4 MiB of memory at deploy.

FFI error codes (`int` returns) were **renumbered** in core_ffi: 0 Success, 1 NullPointer (e.g. no wallet open),
3 InvalidArgument, 4 SequencerInitializationError, 5 WalletNotInitialized, 6 ConfigError, 7 StorageError,
8 NetworkError, 12 InsufficientFunds, 13 InvalidAccountId, 14 RuntimeError, 16 SyncError, 21 PayerCannotFund,
25 WrongPassword, 26 WouldRevert, 99 InternalError —
[error.rs#L9-L71](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/error.rs#L9-L71).
Code written against 0.5.1's numbers (4 ConfigError, 9 InsufficientFunds, 18 PayerCannotFund, …) misreads every error.

### Private payments (how receiving works)

A recipient publishes its **key node** (`nullifier_public_key`, `viewing_public_key`). A payment to it lands in a
private account the recipient's wallet discovers by `sync_to_block`, so re-read `list_accounts` after syncing;
the wallet UI does so after every sync
([LEZWalletBackend.cpp#L472-L480](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L472-L480)).
Polling `get_balance` on the account you created and published shows nothing. Up to 0.5.1 `lez_core` picked a
random identifier for the destination itself. 0.8.0 passes only the key node and leaves the choice to core_ffi;
how that picks it was not read. The behaviour above was confirmed on testnet with `lez_core` 0.4.0 (the owner's
Muster labbook, 2026-08/09) and is **unverified** on 0.8.0 beyond the wallet UI's own comment.

### Keys and trust boundary

- Key material is a BIP39-derived key tree inside the `lez_core` host process, persisted by `save()` into
  `storage.json`. Since 0.8.0 (LEZ v0.4.0, #987) a non-empty password seals the file; an empty password still
  writes **plain serde JSON**, and anyone who can read that file holds the funds. Saves write an owner-only (`0600`)
  temp file and rename it over the old one ([storage/mod.rs#L252-L271](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/mod.rs#L252-L271)).
  The key tree is in memory in clear while the wallet is open, whatever the password. `lez_wallet_ui`'s create
  wizard refuses an empty password ([OnboardingPasswordPage.qml#L19-L22](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/qml/views/OnboardingPasswordPage.qml#L19-L22)).
  The legacy `lez_core` 0.4.3 still ignores `password`: its LEZ `80a648a` wallet stores plaintext
  ([storage.rs#L32-L35](https://github.com/logos-blockchain/logos-execution-zone/blob/80a648a155e524cf869b62778871b95cd6ac36a3/lez/wallet/src/storage.rs#L32-L35), [L88-L90](https://github.com/logos-blockchain/logos-execution-zone/blob/80a648a155e524cf869b62778871b95cd6ac36a3/lez/wallet/src/storage.rs#L88-L90)).
- No method exports secret keys; the mnemonic leaves the module once, as `create_new`'s return value.
  No import-key method is exposed.
- **Every spending method is ungated.** There is no per-call consent, per-caller account scope or
  spending limit. In Basecamp 0.4.2, as since 0.4.0, inter-module access enforcement is still **off by default**
  ([main.cpp#L542-L563](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L542-L563)),
  so any loaded module can call `transfer_*`, `send_generic_*`, `bridge_withdraw` on the shared wallet
  (see `stacks/platform.md` §Capabilities). Even under `--access-policy enforce`, any module that declares
  `lez_core` gets full spend authority: today `lez_wallet_ui` (since 1.5.0 its backend module, `lez_wallet_ui_backend`),
  `lez_explorer_ui`, `accounts_ui` (since 0.4.2 its backend module, `accounts_ui_backend`), and on the
  0.4.3 line `amm_module`, `amm_ui`, `token_module`, `token_ui` and `oracle_module`. `accounts_ui` picks a fee payer
  from the shared wallet by itself.
- The same applies to the new operations: any loaded module can set up, start or stop the embedded sequencer,
  and `reset_storage(…, true)` deletes `<wallet_dir()>/storage.json` (the wallet UI's wallet file) while the
  wallet stays open in memory.
- The embedded sequencer adds a key and listeners. `setup_sequencer` generates a channel signing key in the
  sequencer home (the LEZ App's Explorer tab and `lez_explorer_ui` do this on first launch), and a started sequencer
  serves an unauthenticated RPC on `127.0.0.1:3040` by default, plus `/ping`, `/health` and `/metrics` on the
  config's `metrics_listen_address`
  ([sequencer/api/lifecycle.rs#L113-L114](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/sequencer/api/lifecycle.rs#L113-L114), [L216-L219](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/src/sequencer/api/lifecycle.rs#L216-L219)).
  A config without that key gets `0.0.0.0:9000`, every interface
  ([config.rs#L146-L148](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/sequencer/core/src/config.rs#L146-L148)),
  and `lez_explorer_ui`'s default config has none. The LEZ App's follower sets it to `null` and asks for
  kernel-picked RPC and gossip ports ([below](#the-explorer-tab)). Read from the source, not run.
- Signatures are bound to a zone since LEZ v0.4.1. With `zone_id` unset in the wallet config, "the sequencer's is
  trusted" ([config.rs#L36-L67](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/config.rs#L36-L67)),
  so the wallet signs for whatever zone the sequencer it talks to names.
- Calls serialize (no `concurrency` key; single-threaded dispatch is assumed, an unverified default); only
  `start_sequencer`'s wait runs on its own thread. A proving call blocks every other `lez_core` call, and so does a
  `getStatus` while a follower waits for a node that is catching up: the LEZ App's 1.5.0 release test hit that
  ([#81](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/81);
  [logos-execution-zone-module#96](https://github.com/logos-blockchain/logos-execution-zone-module/issues/96), open). Measured by
  Muster on testnet with `lez_core` 0.4.0: 6–8 min per shielded/private transfer, ~10 cores and ~9 GB RSS.
  0.8.0 was not measured.

### Using `lez_core` from another module

1. **Declare it**: `"dependencies": [{"name": "lez_core", "version": ">=0.8.0"}]`. Needed for load
   order, for `--access-policy enforce`, and for typed-client generation (flake input must be named
   `lez_core`). Choose the line on purpose: `>=0.8.0` is the wallet's and explorer's, exactly `"0.4.3"` is the DEX, token and oracle
   modules' ([The LEZ split](#the-lez-split-lez_core-043-vs-080)); an unranged dependency lands on 0.8.1.
2. **Pick a transport.**
   - Universal C++ module: `modules().lez_core.get_balance(id, true)` (generated wrapper).
   - Qt UI backend: `m_logos->lez_core.*`; for anything that proves use
     `getClient("lez_core")->invokeRemoteMethod("lez_core", "transfer_private", args, Timeout(-1))`
     as the wallet UI does ([LEZWalletBackend.cpp#L718-L736](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L718-L736)), or the generated `*Async(..., cb, Timeout(ms))`.
   - C ABI (Nim/Rust/C — e.g. Muster): `lp_client_create("lez_core", "<your_module>", NULL, NULL)`,
     then `lp_invoke(c, "get_balance", "[\"<hex>\", true]", 15000, &res, &err)`; args are a JSON
     array, positional. `tstr` results arrive JSON-encoded (unwrap the string); `int` as a number.
     `timeout_ms <= 0` means the 20 s default ([logos_protocol.cpp#L85](https://github.com/logos-co/logos-protocol/blob/8bbc027c99505c3c2f043265f8c1ae8ff899bdff/cpp/logos_protocol.cpp#L85)), which a proof never fits — use `lp_invoke_async` with ~900 s ([logos_protocol.h#L453-L506](https://github.com/logos-co/logos-protocol/blob/8bbc027c99505c3c2f043265f8c1ae8ff899bdff/cpp/logos_protocol.h#L453-L506)). How `bstr` args are JSON-encoded on this path is unverified.
3. **Adopt, don't clobber.** Probe `get_sequencer_addr()` / `list_accounts()` first. If a wallet is
   open, it is the session's shared wallet (possibly the user's LEZ App wallet) — use it or
   refuse. An "`open()` failed, so `create_new()`" fallback is wrong here: `open` returns 99 *because*
   a wallet is open, `create_new` then returns `""`, and the caller ends up silently operating on
   (and writing labels into) someone else's wallet. Open with `force_rpc = true` unless you also own the
   embedded sequencer (see [the model](#the-model-one-wallet-and-one-sequencer-per-process)). Do not call
   `stop_sequencer` or `reset_storage` on a sequencer you did not start: the LEZ App's Explorer tab may be using it.
4. **Check all four failure shapes**: transport error (`CallError`/`rc != LP_OK`); `""` or `0` from
   reads; non-zero `int`; and the JSON envelope with `"success": false` (non-empty, so an emptiness
   check passes it). The envelope now carries a message in `error`; other failures are only in the host's
   stderr (`[lez_core] …`). An **unknown method returns bare `null`**, not an error ([logos_protocol.h#L484-L497](https://github.com/logos-co/logos-protocol/blob/8bbc027c99505c3c2f043265f8c1ae8ff899bdff/cpp/logos_protocol.h#L484-L497)).
5. **`add_label` always returns 0** after a wallet refusal (it logs and returns `Success`,
   [cpp#L1464-L1481](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.cpp#L1464-L1481)). Confirm with `resolve_label`.
6. **Warm up.** The first cross-module call can race the capability-token handshake and come back
   as a default value (`0` from `open` is indistinguishable from success). Retry `version()` (now the
   generated built-in) until non-empty before trusting results, as the wallet UI does
   ([LEZWalletBackend.cpp#L1032-L1043](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L1032-L1043)).
7. **Persist and pace.** Call `save()` after every account creation, funding and landed transfer.
   A wallet made by 0.8.0 starts syncing at the chain tip; one made by `restore_storage` starts at block 0
   (observed with 0.4.0 in Muster's testnet runs: ~2 min from 0 to a ~29k tip, `storage.json` rewritten per block).
   Walk `sync_to_block` in bounded steps and never while a proof runs. The wallet UI took 100 blocks a step until
   1.5.0 and now takes 5: the sequencer refuses a block-range reply over 10 MiB, and 100 testnet blocks went past it,
   so the sync stalled ([sync_chunks.h#L5-L16](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/sync_chunks.h#L5-L16)). Muster used 250.
8. **Simulate first.** Call a send with `dry_run = true` to read its `fee` and `revert_reason`, then send. Fund the
   fee payer: every transaction now pays a fee.
9. **Version drift.** 0.5.1 → 0.8.0 (built against LEZ v0.4.0-rc3 to v0.4.1 along the way):
   - removed `name()` / `version()` from the module (now generated), and `get_public_account_key` (renamed `get_public_account_initial_key`);
   - `create_new` and `open` take `(config, storage, password, force_rpc)`; `restore_storage` lost `password`;
   - every send gained `fee_params_json, dry_run`;
   - `send_generic_public_transaction` lost `program_id_hex`, gained `root_mention`, renamed `instruction` → `message` and `shard_program_account_ids_hex` → `actor_state_program_account_ids_hex` (6 → 8 arguments);
     `send_generic_private_transaction` likewise (7 → 10);
   - account JSON `shards` → `actor_states`, hex `nonce` → decimal string; error codes renumbered; `wallet_dir()` gained `/wallet`;
   - added the sequencer methods and queries, `get_fee_state`, `reset_storage`, `send_generic_private_transaction_with_accounts`.

   Earlier: `register_public_account`, `register_private_account` and `claim_pinata*` were removed in 3716f57
   (2026-09-07, before 0.4.1); 0.5.1 removed `token_elf`/`amm_elf`/`ata_elf`
   ([1e9ae23](https://github.com/logos-blockchain/logos-execution-zone-module/commit/1e9ae2324471123953e5f79f105234679a072fdc)).
   Code written against 0.5.x passes the wrong argument count to nearly every call. The legacy `0.4.3` keeps the
   pre-0.5.1 shape (`statistics_path`, the 4-argument generic call, `token_elf`/`amm_elf`/`ata_elf` still present), which
   is what `amm_module`, `amm_ui`, `token_module`, `token_ui` and `oracle_module` are written against.

### Config & persistence

- Wallet config JSON (`WalletConfig` at LEZ v0.4.1): `{"sequencer": {"sequencer_addr": url, "basic_auth": null},
  "zone_id"?: …, "seq_poll_timeout": "12s", "seq_tx_poll_max_blocks": 5, "seq_poll_max_retries": 5,
  "seq_block_poll_max_amount": 100, "gas_limit", "public_gas_margin_percent", "fee_headroom_blocks"}`. The last three
  and `zone_id` have serde defaults, so a 0.5.1-era config with one `sequencer` object still parses
  ([config.rs#L36-L87](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/config.rs#L36-L87)).
  The wallet UI writes the `sequencer` object (plus 30 s / 15 / 10 / 100 polling values when it creates the file) to
  override the sequencer ([LEZWalletBackend.cpp#L804-L828](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L804-L828)).
  A flat `{"sequencer_addr": ...}` does not parse and makes `create_new` return `""`. Safest: pass a non-existent
  config path and let the wallet write its default.
- **Existing wallets.** LEZ v0.4.0's notes say "existing wallets need migrating", and neither `lez_core` nor the
  wallet UI migrates one. A 1.2.2 wallet also sits outside the new `wallet/` folder. When the UI cannot open a
  saved wallet for any reason other than a wrong password or another wallet being open, it forgets the saved
  location, shows a notice, and leaves the file on disk
  ([LEZWalletBackend.cpp#L999-L1011](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L999-L1011)).
  That a v0.3 `storage.json` fails to open under v0.4.1 is inferred from the release note, not run: **unverified**.
  Keep the mnemonic; there is no import path in the UI.
- Sequencer home (`sequencer_dir()`): `sequencer_config.json`, `channel_signing_key`, `bedrock_funding_public_key`,
  and `rocksdb-<channel_id>/`.
- Local sequencer URL in the wallet UI is `http://127.0.0.1:3040`, the same address the embedded sequencer's RPC
  binds by default. That is why the LEZ App's own follower asks for a kernel-picked port instead
  ([ExplorerService.cpp#L424-L447](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/ExplorerService.cpp#L424-L447)).
- `config/testnet.config.yaml` in the repo is an L1 node config, not read by `lez_core` (appears unused).

---

## `lez_wallet_ui`

Repo `logos-blockchain/logos-execution-zone-wallet-ui@1ec8b74` (1.5.0, released 2026-12-17; the 1.3.x releases were
never published to the catalog). Basecamp now shows it as **"LEZ App"**, "The Logos Execution Zone app: wallet, bridge
and block explorer". The package is still `lez_wallet_ui`, so installed copies update to it
([#79](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/79)). QtRO backend contract
[src/LEZWalletBackend.rep](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.rep#L1-L171):
`createNew(password, sequencerAddr, depositChannelId)` → `{"success", "mnemonic"|"error"}`, `openExisting(configPath, storagePath,
password)`, `unlockSaved(password)`, `defaultWalletFiles()`, `transferPublic/Private/PrivateOwned/Shielded/ShieldedOwned/Deshielded(from, to,
amountStr, feeParamsJson, dryRun)` (amount as a decimal token string), `bridgeWithdraw(…, feeParamsJson, dryRun)`, labels,
`setDepositChannel(channelIdHex)`, the `explorer*` members and the intent slots; properties include `needsPassword`,
`testnetUrl`, `devnetUrl`, `networkKey`, `depositChannelId`, `localhostUrl` and `syncProblem`. Sends can be
simulated and their fee edited before sending. Never creates over an existing `storage.json`: a second wallet goes in
`wallet-2/`, `wallet-3/`, … beside the first. Saves the wallet on balance refresh and on `aboutToQuit`. Always opens with
`force_rpc = true`, so the wallet talks to the configured sequencer URL; only the Explorer tab uses `lez_core`'s
embedded sequencer.

**1.5.0** ([compare](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/compare/1a36bf2...1ec8b74)). Read from the source, **not run**:

- **The backend is a core module**, `lez_wallet_ui_backend` (`"backend": "module"`,
  [metadata.json#L10](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/metadata.json#L10); [#76](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/76)). The old `ui-host` plugin files are gone.
  Basecamp lets only the app's own view, `core` and `intents_module` call it ([platform.md](platform.md)): use
  `lez_core`, not this app. Its build inputs are 1.4.1's: logos-module-builder `c1572d8`, logos-cpp-sdk `3bf5365`,
  `lez_core` 0.8.0 (`bffb708`); new are `blockchain_module` 0.4.0 (`91967ec`) and `logos-intents-module` `76b1901`.
- **Networks as data.** `metadata.json`'s `lez_networks` names `testnet` (`https://testnet.lez.logos.co`, channel
  `0404…04`) and `devnet` (`http://46.225.45.199:3040`, plain HTTP to an IP address, channel `b1f3…a9`, and an indexer
  on port 8779) ([metadata.json#L19-L32](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/metadata.json#L19-L32)). A channel that is not 64 lowercase hex is
  dropped, never guessed ([network_presets.h#L8-L59](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/network_presets.h#L8-L59)). For a Local or Custom
  sequencer the person sets the deposit channel in Settings (`setDepositChannel`, kept per sequencer in QSettings).
- **Withdrawals are greyed out.** LEZ v0.4.1's bridge program refuses them (see `bridge_withdraw` above), so the
  "LEZ → L1" form stays, disabled, for a LEZ version that allows them
  ([WithdrawPanel.qml#L34-L37](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/qml/views/WithdrawPanel.qml#L34-L37)).
- **Sync** steps 5 blocks at a time, not 100 ([#83](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/83)). A sync that stops making progress sets
  `syncProblem` 2.
- **No Windows build again** ([#80](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/80); see Variants above).

### The Explorer tab

New in 1.5.0 ([#72](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/72)), it replaces `lez_explorer_ui` (archived, [below](#lez_indexer_module--lez_explorer_ui))
and works with no wallet open. It follows the wallet's network: the open wallet's, else the last one used, else testnet
([LEZWalletBackend.rep#L76-L88](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.rep#L76-L88)). Read from the source, **not run**:

- On testnet, and on Local or Custom once a channel is set, it runs `lez_core`'s embedded sequencer as a follower of
  that channel, through the Blockchain node on this computer, as the old explorer did. It sets up `sequencer_dir()`
  once with an all-zero funding key, then calls `stop_sequencer` and `start_sequencer` with a copy of its config, kept
  as `sequencer_config.json` in its own data folder. It asks for RPC on `127.0.0.1:0`, a port the kernel picks
  ([ExplorerService.cpp#L424-L497](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/ExplorerService.cpp#L424-L497)). Its default config reads
  the node at `http://localhost:8080`, turns the metrics exporter off and puts gossip on a kernel-picked port
  ([explorer_data.h#L553-L585](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/explorer_data.h#L553-L585)).
- On devnet it reads the network's indexer over HTTP JSON-RPC instead, and stops any follower it started.
- **It waits for the node** ([#81](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/81)). Before it starts or asks the follower, it asks `blockchain_module`
  (`get_cryptarchia_info`, then `get_chain_id`, compared with the network's `chain_id`) whether the node runs, is
  Online and is on that network ([ExplorerService.cpp#L1312-L1366](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/ExplorerService.cpp#L1312-L1366)).
  `blockchain_module` is an optional dependency for this. In the 1.5.0-rc.1 test, every LEZ App call to `lez_core`
  timed out once the node started catching up: the follower waits for the node, `getStatus` waits for the follower,
  and `lez_core` runs one call at a time
  ([ExplorerService.cpp#L625-L636](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/ExplorerService.cpp#L625-L636)). A node elsewhere, set in
  Settings, is not checked.
- Settings edits and saves the follower's config and restarts it. "Delete cache" calls `reset_storage(config, false)`,
  never the wallet. Reads poll every 2 s, as the old explorer did. Rust logging stays off unless
  `LEZ_EXPLORER_RUST_LOG` names a level, since the wallet's key types print their secrets with `Debug`.

### The bridge with `blockchain_ui`, through `intents_module`

Read from the source, **not run**:

- It provides `lez.choose_deposit_account` and uses `blockchain.receive_address`, `basecamp.apps.launch` and
  `blockchain.bridge` ([metadata.json#L33-L40](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/metadata.json#L33-L40)). Since 1.5.0 the backend asks and
  answers all of them through `intents_module` ([lez_intents.h#L22-L54](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/lez_intents.h#L22-L54)); the
  view no longer calls `logos.request`, `logos.respond` or `onIntentRequested` (none in `src/qml` at `1ec8b74`).
- When another app asks `lez.choose_deposit_account`, a "Receive a deposit" dialog naming that app lets the person pick
  a public account, once the wallet is open and the app shown. The answer has `account_id` (Base58), `account_id_hex`,
  `key_commitment_hex`, `deposit_code` and `channel_id`, plus `sequencer` when known
  ([LEZWalletBackend.cpp#L1169-L1197](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L1169-L1197)). `deposit_code` is base58 of
  `01 00 00` plus the account's key commitment, the public-account deposit code `blockchain_ui` accepts
  ([deposit_target.h#L8-L62](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/deposit_target.h#L8-L62)). `channel_id` is the network's: the preset's from
  `lez_networks`, or the one set for Local or Custom. A network with no channel gets `failed`, not a guess
  ([L1125-L1136](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L1125-L1136)).
- One request at a time: a newer one answers the waiting one `cancelled`, and one older than `intents_module`'s
  10-minute backstop is dropped without an answer ([deposit_requests.h#L8-L41](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/deposit_requests.h#L8-L41)).
- Bridge → "L1 → LEZ" now asks `blockchain.bridge` with the same object (plus the account's name as `label`), so the
  Blockchain app opens its Bridge with this account as the recipient; the deposit itself is still made there. On
  devnet that object names devnet's channel, which `blockchain_ui` 0.4.4 refuses as `unknown_channel`, since it
  deposits only into its own `0404…04` (inferred, not run).
- Bridge → "LEZ → L1" "Choose in Blockchain app" asks `blockchain.receive_address` and takes the answer only if
  `address` is 64 hex ([lez_intents.cpp#L483-L501](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/lez_intents.cpp#L483-L501)); with no provider it asks
  you to paste the key. `basecamp.apps.launch` with `{app: "blockchain_ui"}` is the Explorer's node-offline help.
- The README says to release it with the Blockchain app that also asks and answers from its backend: an app that answers
  only on the QML path no longer hears this one, and the other way round
  ([README.md#L104-L138](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/README.md#L104-L138)). So 1.5.0 and `blockchain_ui` 0.4.3 do not reach each other,
  nor do 1.4.1 and 0.4.4.

1.4.1 ([#70](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/70)) added the wallet's side of the bridge, asked and answered by its view on Basecamp's QML
path, and shipped `windows-x86_64` ([#74](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/pull/74)).

## `logos_execution_zone` (superseded)

The index lists `logos_execution_zone` 1.0.0 (released 2026-09-30T09:04Z, `manifestVersion` 0.2.0,
linux only, plugin `logos_execution_zone_plugin.so`) with no submodule of that name. It is
**the June 2026 build of this same repo under its old module name**:

- `logos-execution-zone-module` was named `lez_wallet_module` → `logos_execution_zone` (1.0.0,
  class `LogosExecutionZoneWalletModule`, LEZ `lssa` v0.1.2) → renamed `lez_core` in 01c6f40
  (2026-06-30).
- Catalog commit [0b28c75](https://github.com/logos-co/logos-modules-release/commit/0b28c75140bbe713b7bf69fe1ceb7a649478add8)
  (2026-09-30 08:10Z, "Update blockchain module to 0.3.0") changed 11 submodule pointers,
  including moving this one back from `bbe150a` to `01ceef1` (2026-06-19,
  `"name": "logos_execution_zone", "version": "1.0.0"`).
  The release `logos_execution_zone-v1.0.0` was created two minutes later; [4a5462c](https://github.com/logos-co/logos-modules-release/commit/4a5462c7571c1c732d78fbf72146a7deaeaaa928)
  (09:39Z, "rebump the reverted LEZ core modules") restored the pointer, but the release stayed.

Its API is the pre-rename surface (`claim_pinata*`, `register_*`, `create_new(config, storage,
password) -> int`, no generic txs) against an older LEZ; nothing in the catalog depends on it.
Treat it as superseded by `lez_core`; never declare a dependency on it.

---

## `blockchain_module` — Bedrock L1 node

Repo `logos-blockchain/logos-blockchain-module@b87a91b` (0.4.4, 2026-12-17, signed with the current Logos key), wraps
`logos-blockchain` ref `0.4.4`
([flake.nix#L12](https://github.com/logos-blockchain/logos-blockchain-module/blob/b87a91b029fbb1ad894360a7626336dc345969cb/flake.nix#L12), locked to `9476e37`).
0.4.4 only pins the node to 0.4.4 and bumps the version ([b87a91b](https://github.com/logos-blockchain/logos-blockchain-module/commit/b87a91b029fbb1ad894360a7626336dc345969cb));
its builder is still logos-module-builder `0.3.1` (`16e2f6b`), with logos-cpp-sdk `3f34c0b`. Node 0.4.4 is node 0.4.2
plus one fix: a core blend node leaked memory without bound through its round clock (testnet node 0 reached about
27 GB in ten days), and the fix removes `fork_stream`
([logos-blockchain#4428](https://github.com/logos-blockchain/logos-blockchain/pull/4428),
[compare](https://github.com/logos-blockchain/logos-blockchain/compare/db43fdf...9476e37)). The node has a `0.4.4` tag
but no GitHub release yet, and there is no node 0.4.3.
0.4.3 (2026-12-09, published 2026-12-11) changed only the version in `metadata.json` ([b25d786](https://github.com/logos-blockchain/logos-blockchain-module/commit/b25d786222bec65849fc5f2ed276c5e8791be3f7)),
so that it is published signed with the new Logos key; 0.4.2 was published unsigned.
0.4.2 only re-pinned the node, through `0.4.2-rc.1`, and bumped the Rust client's lock files
([compare](https://github.com/logos-blockchain/logos-blockchain-module/compare/91967ec...4822de2)); the module's code and contract did not change, so the links below at
0.4.0's `91967ec` still match. Node 0.4.2 (2026-12-04) changes consensus, ledger and chain-service code
([logos-blockchain#4362](https://github.com/logos-blockchain/logos-blockchain/pull/4362)); its release notes describe
none of it, and whether 0.4.0 nodes keep following the chain is **unverified**. The node was pinned through
`0.4.0-rc.2` to `rc.5` on the way to 0.4.0, and the catalog also carries 0.3.6, 0.3.7, 0.4.0, 0.4.2 and 0.4.3.
API = [src/logos_blockchain_module.h#L18-L310](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.h#L18-L310).
Every method except `collectOpenMetricsText()` returns LIDL `result` = `{"success": bool, "value": any, "error": str}`; JSON payloads
are usually a JSON **string** inside `value`. The committed `blockchain_module.lidl` lists the full surface but still says
`version "0.0.999"`; build `#lidl` for the contract with the real version.

**Changes since 0.3.4** (contract diff plus [882694e](https://github.com/logos-blockchain/logos-blockchain-module/commit/882694e), [c4f52b9](https://github.com/logos-blockchain/logos-blockchain-module/commit/c4f52b9), [2aa7de0](https://github.com/logos-blockchain/logos-blockchain-module/commit/2aa7de0)):

| change | methods |
|---|---|
| **gained a parameter** | `participate(config_path, output_dir, external_address, external_port: uint)`; `0` = none, above 65535 is an error |
| **new** | static `show_config(config_path)`: the config a node would run with, as YAML with the keystore merged in and secrets redacted; needs no running node |
| **behaviour** | `blend_join_as_core_node(locator, optional_service_note_id_hex)`: an empty note id lets the node pick the smallest unlocked note that meets the minimum stake. `get_time_info` now returns `{genesis_time, current_slot, current_epoch, era_timings: {"<first epoch>": {slot_duration_ms, slots_per_epoch}}}` instead of `{slot_duration_ms, genesis_time_unix_ms, current_slot, current_epoch}` |

Code written for 0.3.4 passes one argument too few to `participate` and misreads `get_time_info`.
History: 0.3.4 broke the contract in a patch release. It removed `update_user_config`, `migrate_user_config`,
`migrate_user_config_0_1_2` and `merge_user_config`, and dropped a path parameter from `participate`,
`generate_key`, `add_key` and `remove_key`, because node 0.3.3+ keeps the keystore apart from the config
([#130](https://github.com/logos-blockchain/logos-blockchain-module/commit/f4dc57b)). `read_accounts` became an
instance method ([#121](https://github.com/logos-blockchain/logos-blockchain-module/commit/65c518e)). Do not trust a
patch-level range here.

Flow:

1. `generate_user_config(json_args)` → `value` = path written. Keys: `initial_peers: [multiaddr]`,
   `output`, `net_port`, `blend_port`, `http_addr`, `external_address`, `state_path`, `storage_path`,
   `logs_path`, `skip_ibd`, `log_filter`, `kms_file`, and `use_persistence_paths: true` (routes
   config/state/logs under the instance persistence dir) —
   [cpp#L193-L296](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.cpp#L193-L296), [L595-L673](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.cpp#L595-L673). The peer list is not defaulted: `blockchain_ui` passes the `bootstrap_peers` from its own `metadata.json`.
2. `start(config_path, deployment)` (empty `config_path` → env `LB_CONFIG_PATH`) starts the node and
   subscribes all three streams ([cpp#L675-L722](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.cpp#L675-L722)). `stop()`, `does_state_exist()`, `purge_state()`.
3. Reads: `get_cryptarchia_info`, `get_block(header_id_hex)`, `get_blocks(from_slot, to_slot)`,
   `get_transaction`, `get_block_events`, `get_time_info`, `get_network_info`, `get_chain_id`,
   `get_channel_state(channel_id_hex)`, `blend_info`, `get_peer_id(config_path)`, `show_config(config_path)`; and
   `collectOpenMetricsText()` → bare `tstr` (not a `result`): the running node's metrics as an OpenMetrics
   document, `""` when the node is not running or the read fails.
4. Wallet (node keys): `wallet_get_balance(address_hex)`, `wallet_get_known_addresses()`,
   `wallet_get_notes(addr, tip)` → `{"tip", "notes": [{"id","value"}]}`,
   `wallet_transfer_funds(change_pk, sender_addresses: [tstr], recipient, amount: decimal u64, tip)`
   → tx hash, `wallet_fund_tx(request_json)`, `submit_signed_transaction(signed_tx_json)`,
   `leader_claim()`, `wallet_get_claimable_vouchers()`, `wallet_get_leader_aged_notes(tip)`.
5. L1→LEZ deposit: `channel_deposit(channel_id_hex, funding_pk, amount, metadata_hex, tip)` or
   `channel_deposit_with_notes(...)`. The amount-based `channel_deposit` builds transactions that sit in mempools and
   are never included in a block ([logos-blockchain#4337](https://github.com/logos-blockchain/logos-blockchain/issues/4337), open),
   so `blockchain_ui`'s bridge deposits whole notes with `channel_deposit_with_notes`. The module's tag `0.5.0-rc.1`
   (not in the catalog) drops `channel_deposit_with_notes` and gives `channel_deposit` a `holder_public_key_hex`
   ([logos_blockchain_module.h#L149-L161](https://github.com/logos-blockchain/logos-blockchain-module/blob/58dbef1bf4d959d91d2ae4ded5f36bbf11360f50/src/logos_blockchain_module.h#L149-L161)),
   which is why `blockchain_ui` 0.4.3 and 0.4.4 declare `~0.4.0`.
6. PoW: `pow_start/stop_mining`, `pow_start/stop_auto_claim`, `pow_claim(addr)`,
   `pow_claimable_rewards`, `pow_status`, static `pow_configure(config_path, json)`.
7. Keystore (static, file-level): `generate_key(keystore, "ed25519"|"zk", title)`,
   `add_key(keystore, type, key_hex, title)`, `remove_key(keystore, title)`,
   `read_accounts(config_path)` (`""` = the running node's config), `read_pow_config(config_path)`;
   `participate(config_path, output_dir, external_address, external_port)`.

Events ([h#L272-L288](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.h#L272-L288)):
`newBlock(blockJson)`, `processedBlock(eventJson)` (same schema as HTTP `/cryptarchia/blocks/stream`),
`libBlock(blockInfoJson)`. A literal `null` payload means the stream ended; call `subscribe_to_*`
again (not from inside the event handler — the node runtime panics). Blocks missed while down are
lost; backfill with `get_blocks`.

Trust: the node's wallet signs with keys from `keystore.yaml` next to the user config
(`blockchain_ui` locates and backs it up, [BlockchainBackend.cpp#L1627-L1651](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L1627-L1651)).
`wallet_transfer_funds`, `channel_deposit*`, `pow_claim`, `add_key`/`remove_key` are ungated —
any module that can call `blockchain_module` can move node funds or rewrite a keystore at a path it
names. `show_config` redacts secrets. The node also serves an HTTP API at `http_addr` (`localhost:8080` in
`blockchain_ui`'s README); that is what `lez_core`'s embedded sequencer (as configured by the LEZ App or `lez_explorer_ui`) and
`lez_indexer_module` read.

A Rust client crate (`rust-client/`, `BlockchainModuleClient`) lives in the same repo. The Zone SDK backend that sat in
`zone-sdk/` moved to [`logos-blockchain/logos-zone-sdk`](https://github.com/logos-blockchain/logos-zone-sdk)
([1ba3e83](https://github.com/logos-blockchain/logos-blockchain-module/commit/1ba3e83)). The `mock` flake output
(`LOGOS_BLOCKCHAIN_MOCK=1`) swaps the node for a simulated chain while config and key helpers stay real
([mock/README.md](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/mock/README.md)).

## `blockchain_ui`

Repo `logos-blockchain/logos-blockchain-ui@d97e77a` (0.4.4, 2026-12-17, signed with the current Logos key). Contract
[src/BlockchainBackend.rep](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.rep#L1-L322).

**0.4.4 asks and answers its intents only through `intents_module`**
([#138](https://github.com/logos-blockchain/logos-blockchain-ui/pull/138), [compare](https://github.com/logos-blockchain/logos-blockchain-ui/compare/98a3710...d97e77a)). Read from the source, **not run**:

- The view no longer calls `logos.request`, `logos.respond` or `onIntentRequested` (none in `src/qml` at `d97e77a`).
  The backend, `blockchain_ui_backend`, asks and answers through `intents_module`
  ([BlockchainIntents.h#L37-L50](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainIntents.h#L37-L50)), and the view shows what it holds:
  `receiveAddressRequest`, `bridgeHandOff` and `lezAccountAsk`
  ([BlockchainBackend.rep#L251-L267](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.rep#L251-L267)).
- `blockchain.bridge` (a hand-off) is answered on arrival: `ok` when the params name a LEZ account this build can
  deposit into, else `bad_request`. Either way the view opens Wallet → Bridge, with the account or the reason
  (`not_an_account`, `unknown_channel`, `bad_deposit_code`), and the person still picks the amount and confirms
  ([BlockchainView.qml#L159-L176](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/BlockchainView.qml#L159-L176)).
- `blockchain.receive_address` waits for the person, one request at a time (a newer one cancels the waiting one). It
  answers `{address, label}` for one of the node's own accounts only, or `cancelled`, and drops a request at
  `intents_module`'s 10-minute backstop.
- `lez.choose_deposit_account` is asked from the backend when the person presses "Choose LEZ account". With no
  provider (`unavailable`) the Bridge says to install the LEZ App
  ([BlockchainView.qml#L111-L121](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/BlockchainView.qml#L111-L121)).
- Builder: logos-module-builder `c1572d8`, the merge of
  [logos-module-builder#286](https://github.com/logos-co/logos-module-builder/pull/286), which ships an app's
  `provides` and `uses` in its backend's `metadata.json` for `intents_module` to read; logos-cpp-sdk `3bf5365`; and the
  `logos-intents-module` input (`76b1901`) for `contracts/intents.lidl` only
  ([flake.nix#L20-L25](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/flake.nix#L20-L25)). The `blockchain_module` input is now 0.4.3 (`b25d786`). The flake
  still leaves out Windows itself ([flake.nix#L40-L43](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/flake.nix#L40-L43)).
- So `blockchain_ui` 0.4.4 and the LEZ App 1.5.0 meet only through `intents_module`. Neither reaches the other's
  previous release (0.4.3, 1.4.1), which asked and answered only on Basecamp's QML path (see
  [`lez_wallet_ui`](#the-bridge-with-blockchain_ui-through-intents_module)).
- Also in 0.4.4: a node already running when the app loads (after an app update or reopen) now reads Running instead
  of Not started ([#141](https://github.com/logos-blockchain/logos-blockchain-ui/pull/141)); amount fields take "." and "," as the decimal mark and drop nothing typed
  ([#142](https://github.com/logos-blockchain/logos-blockchain-ui/pull/142)); Combine can repeat until one transfer fits the amount (`combineUntilFits`, `cancelCombine`,
  [#126](https://github.com/logos-blockchain/logos-blockchain-ui/pull/126)); a bridge is refused while its account is combining notes; and the Bridge names the "LEZ App"
  ([#144](https://github.com/logos-blockchain/logos-blockchain-ui/pull/144)).

**0.4.3 added a bridge to LEZ** ([#121](https://github.com/logos-blockchain/logos-blockchain-ui/commit/3b357ee),
[compare](https://github.com/logos-blockchain/logos-blockchain-ui/compare/f7c937b...98a3710)). Read from the source, **not run**:

- **Wallet → Bridge** moves funds from one of the node's accounts into a LEZ account, always in this build's
  `lez_channel_id` (`0404…04`): a request naming another channel is refused, and Review waits until `getChannelState`
  finds the channel on the node's network. `bridgeToLez(fromKeyHex, amount, depositCodeBase58, toLabel)` answers at once;
  `bridgeState` reports `finding`, `splitting`, `waiting`, `depositing`, `done` or `failed`
  ([BlockchainBackend.rep#L219-L227](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.rep#L219-L227)). It deposits one whole note: one
  worth exactly the amount, or else it first makes one with a `wallet_transfer_funds` to the same account and polls
  every 10 s, for up to 10 minutes, until that is in a block. Then it calls `channel_deposit_with_notes`
  ([BlockchainBackend.cpp#L4090-L4185](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L4090-L4185)).
- **The LEZ account comes from another app.** The deposit code is the base58 of LEZ v0.4.1's Borsh `DepositMetadata`,
  for a public account (35 bytes) or a PDA (66 bytes). "Anything else is credited to nobody", so other codes are
  refused; since 0.4.4 this check is in C++, not `DepositCode.js`
  ([LezTarget.h#L18-L24](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/LezTarget.h#L18-L24), [LezTarget.cpp#L45-L61](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/LezTarget.cpp#L45-L61)).
  There is no field to paste one. The app asks
  `lez.choose_deposit_account`, or another app opens the page with `blockchain.bridge` (a handoff); either way the
  person picks the amount and confirms here ([metadata.json#L23-L29](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/metadata.json#L23-L29),
  [BlockchainView.qml#L82-L85](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/BlockchainView.qml#L82-L85),
  [L159-L176](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/BlockchainView.qml#L159-L176)). In index 2026-12-17 one package
  provides `lez.choose_deposit_account`: `lez_wallet_ui` 1.5.0 (see [`lez_wallet_ui`](#lez_wallet_ui)). Without it the
  Bridge says that no installed app can give a LEZ account.
- It also provides `blockchain.receive_address`: another app (the LEZ App's LEZ → L1 bridge) asks for one of the
  node's accounts, the person picks it in a dialog, and the answer is `{address, label}`. Since 1.5.0 the LEZ App also
  asks `blockchain.bridge`, from its L1 → LEZ side.
- In 0.4.3 these intents were on Basecamp's QML path, although the backend was already a core module: the view asked
  and answered them, and its builder, `a648b35`, stripped `provides` and `uses` from the backend's generated
  `metadata.json` as "the view's intents"
  ([mkLogosQmlModule.nix#L150-L163](https://github.com/logos-co/logos-module-builder/blob/a648b359eea0ac15f9928be825f3842caf5b1c13/lib/mkLogosQmlModule.nix#L150-L163)).
  Each path sees only its own providers
  ([app-to-app-intents.md#L329-L331](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L329-L331)).
- A transfer spends at most 32 notes (`MAX_ZK_SIGNING_KEYS`). `noteLimits` says how much one transfer can carry, and
  `combineNotes` merges the 32 largest notes with a transfer to the same account. Transfer and Bridge wait for a node
  that is running and caught up.
- `blockchain_module` is now `~0.4.0` (was `>=0.4.0`) because the module's 0.5 line drops `channel_deposit_with_notes`
  (see [the deposit step](#blockchain_module--bedrock-l1-node)). The release commit also names a "testnet info line", but at
  `98a3710`, as at `d97e77a`, the footer still shows the Chain ID.
- 0.4.3's build inputs were 0.4.2's: `blockchain_module` 0.4.0 (`91967ec`), logos-module-builder `a648b35`, the head of
  the unmerged `feat/systems-opt-out` branch ([logos-module-builder#284](https://github.com/logos-co/logos-module-builder/pull/284)),
  and logos-cpp-sdk `3bf5365`.

**0.4.2 runs its backend as a core module** ([#107](https://github.com/logos-blockchain/logos-blockchain-ui/commit/93c7bcc),
[compare](https://github.com/logos-blockchain/logos-blockchain-ui/compare/317d288...f7c937b)). It was the first catalog app
to do so; in index 2026-12-17, 22 of the 25 `ui_qml` apps' latest releases do. Since `lez_wallet_ui` 1.5.0, three LEZ
apps (`lez_explorer_ui`, `token_ui`, `amm_ui`) are the only ones that don't:

- `"backend": "module"` in [metadata.json#L9](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/metadata.json#L9) makes the backend
  the core module `blockchain_ui_backend`, in place of a `ui-host` plugin. It needs Basecamp 0.4.0 or later, and Basecamp
  lets only the app's own view, `core` and `intents_module` call it ([platform.md](platform.md)). Drive the node through `blockchain_module`, not through this app.
- The `.rep` contract and the dependency range did not change.
- Onboarding's keys step waits for the key listing instead of opening on "0 key(s)", and every page now fits a phone's width.

0.4.1 was four fixes and a release commit on top of 0.4.0 ([compare](https://github.com/logos-blockchain/logos-blockchain-ui/compare/2e79265...317d288)); its manifest changed only its version:

- **Auto-claim can be switched on, and Claim pays the account shown**
  ([57c4e1d](https://github.com/logos-blockchain/logos-blockchain-ui/commit/57c4e1d), [logos-basecamp#602](https://github.com/logos-co/logos-basecamp/issues/602)).
  Setup no longer writes `targets: []`. A config that already says so (written by 0.3.4 to 0.4.0) asks for an account
  when auto-claim is switched on, and Save & restart writes the targets and restarts the node, which reads them only
  when it starts (`powConfigureAndRestart`, `restartBlockchain`). Every account picker starts empty and Claim pays
  exactly the account picked; "let the node choose" is gone.
- **Reset the database.** `resetDatabase(path)` stops the node (even one this app did not start), deletes the
  database folder the confirmation named and starts the node again, which re-syncs. The keystore and config stay. It
  deletes only a `db*` folder that holds RocksDB files and neither the config nor the keystore, and only while
  Settings still shows that folder ([BlockchainBackend.cpp#L3571-L3635](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L3571-L3635),
  [49977d4](https://github.com/logos-blockchain/logos-blockchain-ui/commit/49977d4)). A damaged database now sets `databaseDamaged` and reads "Chain database corrupted",
  pointing at Settings → Reset the database.
- **Two more refused-config states:** `ConfigKeystoreMissing` (the keystore is not at `expectedKeystorePath`) and
  `ConfigNewer` (written by a newer node; `preUpgradeBackupPath` names the pre-upgrade copy if it is beside it)
  ([ConfigUpgradeDialog.qml#L14-L31](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/dialogs/ConfigUpgradeDialog.qml#L14-L31)).
- Accounts list alphabetically, `accountBalances` holds the balances read so far, and the dashboard shows total stake
  ([341a92f](https://github.com/logos-blockchain/logos-blockchain-ui/commit/341a92f), [d3dbedf](https://github.com/logos-blockchain/logos-blockchain-ui/commit/d3dbedf)).

0.4.0 was a single release commit on top of 0.3.5 ([2e79265](https://github.com/logos-blockchain/logos-blockchain-ui/commit/2e79265)):
it reads 0.4.0's per-era `get_time_info`, declares `blockchain_module >=0.4.0`, and **restores the testnet bootstrap
peers and sets the LEZ channel id**: four multiaddrs on `65.109.51.37` and `"lez_channel_id": "0404…04"`
([metadata.json#L11-L18](https://github.com/logos-blockchain/logos-blockchain-ui/blob/2e79265609370e6ce04440b3ab744ed9144294d1/metadata.json#L11-L18)).
0.3.5 had shipped both empty, which hid Quick start. With peers, the welcome screen offers Quick start again
([OnboardingView.qml#L55-L60](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/views/OnboardingView.qml#L55-L60)),
and the deposit view presets the channel. Both values are read from the module's own metadata
([BlockchainBackend.cpp#L1653-L1686](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L1653-L1686)).
That the published `.lgx` matches the source `metadata.json` is **unverified** (the package was not downloaded).
Since 0.3.5 the app has no config update flow of its own: the node upgrades a config from the previous release
when it starts, and an older one offers a fresh start
([#104](https://github.com/logos-blockchain/logos-blockchain-ui/commit/46e37ea)).
Persists UI state in `QSettings("Logos","BlockchainUI")` (with `LOGOS_USER_DIR` set, in `<dir>/BlockchainUI/settings.ini` instead: [BlockchainBackend.cpp#L137-L154](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L137-L154)). Calls `modules_state.module_record`
for the node PID without declaring it ([BlockchainBackend.cpp#L1476-L1538](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/BlockchainBackend.cpp#L1476-L1538)).

---

## `lez_indexer_module` + `lez_explorer_ui`

Explorer: `logos-blockchain/lez-explorer-ui@6077cc8` (1.4.3, 2026-12-17). **It is archived**: the explorer is now the
LEZ App's [Explorer tab](#the-explorer-tab), and 1.4.3 is the last release ([README.md#L3](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/README.md#L3)).
1.4.3 is 1.4.2's code plus a notice, "LEZ Explorer is archived", with an "Open LEZ App" button that asks
`basecamp.apps.launch` for `lez_wallet_ui` from the view ([Main.qml#L115-L129](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/qml/Main.qml#L115-L129));
Basecamp shows it as "LEZ Explorer (archived)" ([compare](https://github.com/logos-blockchain/lez-explorer-ui/compare/10a30c2...6077cc8)). 1.4.2 was 1.4.1's code,
released again to be signed, without an unused `krb5` runtime dependency that broke its Windows build
([compare](https://github.com/logos-blockchain/lez-explorer-ui/compare/fdeb13d...10a30c2)). **Since 1.4.0 it no longer uses
`lez_indexer_module`** (the 1.3.x releases never reached the catalog). It runs `lez_core`'s embedded sequencer as a follower and reads through `lez_core`'s
query methods ([#35 "indexer-replacement"](https://github.com/logos-blockchain/lez-explorer-ui/commit/4d0dd6b),
[#40](https://github.com/logos-blockchain/lez-explorer-ui/commit/66f8541)). On load it:

1. seeds `<AppLocalData>/sequencer_config.json` with a default if none is saved: `bedrock_config.node_url`
   `http://localhost:8080` (the L1 node's HTTP API), `channel_id` `0404…04` (since [478a05e](https://github.com/logos-blockchain/lez-explorer-ui/commit/478a05e)), and
   `gossip.bootstrap_peers: []` ([lez_explorer_ui_backend.cpp#L77-L92](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/lez_explorer_ui_backend.cpp#L77-L92));
2. sets up `lez_core`'s `sequencer_dir()` once, passing an all-zero funding key because "the explorer only follows a
   channel, so it never inscribes" ([L68-L71](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/lez_explorer_ui_backend.cpp#L68-L71));
3. calls `stop_sequencer()` then `start_sequencer("", {"config": <path>})`, and retries while the start fails
   ([L887-L921](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/lez_explorer_ui_backend.cpp#L887-L921), [L434-L451](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/lez_explorer_ui_backend.cpp#L434-L451));
4. polls `getStatus`, `getLastFinalizedBlockId` and `getBlocks` every 2 s.

Settings edits the config JSON and restarts the sequencer. "Delete cache" calls `reset_storage(config, false)` (never
the wallet) and restarts ([L506-L530](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/lez_explorer_ui_backend.cpp#L506-L530)).
The transaction page shows fees and receipts. Declares `uses: [{"intent": "basecamp.apps.launch"}]`. It holds no
wallet keys, but opening it creates a channel signing key in `lez_core`'s sequencer home and starts a local
sequencer with an RPC on `127.0.0.1:3040`. With no gossip peers it follows the channel from L1 alone. So the
explorer shows nothing until an L1 node answers at `localhost:8080`, in practice `blockchain_module` started
from `blockchain_ui` (inferred from the defaults). Unlike the LEZ App, it does not wait for that node to be Online: it
starts the follower and reads its status while the node catches up, which the LEZ App's release test found holds every
`lez_core` call (see [the Explorer tab](#the-explorer-tab)). Both run their follower in the one embedded sequencer
`lez_core` has, and each stops whatever runs there before it starts its own, so with both open the one that starts
last replaces the other's (inferred from the source, not run).

Indexer: `logos-blockchain/lez-indexer-module@55cf6c7` (1.2.2: 1.2.1's code, released again to be signed), `indexer_ffi` from LEZ tag `v0.3.1` (`1a003bf`).
Nothing in the catalog depends on it now. Whether a LEZ v0.3.1 indexer can follow a v0.4 channel on a
`logos-blockchain` 0.4.0 node is **unverified**: v0.4.0 moved Bedrock to the `V2` era schema and v0.4.1 bound
signatures to the zone, so expect it not to. API [src/lez_indexer_module_impl.h#L25-L93](https://github.com/logos-blockchain/lez-indexer-module/blob/55cf6c7f50fbb17c873f3e8822a0039a8b8f749c/src/lez_indexer_module_impl.h#L25-L93):

- `start_indexer(config_path)` → int (0 ok, else `OperationStatus`; path must be **absolute**;
  idempotent). Not started on load. `stop_indexer()`, `reset_storage(config_path)` (deletes
  `<persistence>/rocksdb-<channel_id>`).
- Queries return compact JSON strings, `""` = not found; ids/hashes hex32, numbers as decimal
  strings: `getStatus()` → `{state: Starting|Syncing|CaughtUp|Error|Stalled, last_error,
  indexed_block_id, stall_reason}`, `getLastFinalizedBlockId()`, `getBlockById(id)`,
  `getBlockByHash(hash)`, `getBlocks(before, limit)` (`before=""` = tip), `getTransaction(hash)`,
  `getAccount(id)` (Base58 or hex; payload omits the id), `getTransactionsByAccount(id, offset, limit)`. Block JSON carries no `signature` field
  (LEZ v0.3.1 dropped it; removed in 1.2.1, [8a0f888](https://github.com/logos-blockchain/lez-indexer-module/commit/8a0f888b949b2db9bba5ae0b1a8f23837465cd75)).
- Config ([config/indexer_config.json](https://github.com/logos-blockchain/lez-indexer-module/blob/55cf6c7f50fbb17c873f3e8822a0039a8b8f749c/config/indexer_config.json)):
  `bedrock_config.addr` (an **L1 node's HTTP API**, default `http://localhost:8080`), `channel_id`,
  `consensus_info_polling_interval`, `allow_chain_reset`. No events; poll.

---

## `amm_module` + `amm_ui` (Logos DEX)

The catalog repos `logos-amm-module@bffd3e4` / `logos-amm-ui-module@95cdbbe` (0.3.2; 0.3.1 was `b098adb` / `5b469bf`, 0.3.0 was `0efc26a` / `31cfedc`, 0.1.0 was `145a2ac` / `41d8c38`) contain only a
`flake.nix` + `metadata.json` re-exporting `lez-programs@d0db0a2` outputs through the flake input `lez_programs`
([flake.nix#L19](https://github.com/logos-blockchain/logos-amm-module/blob/bffd3e457582abe35f103a26a3e4c328e80a605d/flake.nix#L19)).
0.3.2 (published 2026-12-11) is still 0.3.0's code, now signed with the new Logos key: `d0db0a2` changes only the five
`metadata.json` versions of the DEX, token and oracle ([lez-programs#506](https://github.com/logos-blockchain/lez-programs/pull/506)).
0.3.1 (2026-12-04) was the same code released unsigned, so that Basecamp 0.4.1 would install it: `42deec6` is `543563a` plus the version bumps and token UI
tests ([lez-programs#500](https://github.com/logos-blockchain/lez-programs/pull/500)). Real source:
[modules/amm](https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/amm) and
[apps/amm](https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/amm). The DEX programs were rebuilt as AMM v2 between 0.1.0 and 0.3.0
(instance-namespaced PDAs, an instance-wide swap fee set at `initialize`, protocol fees: [c74b13e](https://github.com/logos-blockchain/lez-programs/commit/c74b13e), [f2fcbcf](https://github.com/logos-blockchain/lez-programs/commit/f2fcbcf), [eae125a](https://github.com/logos-blockchain/lez-programs/commit/eae125a)).

`amm_module` API ([amm_module_impl.h#L28-L318](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/amm/src/amm_module_impl.h#L28-L318);
contract `modules/amm_module/amm_module.lidl`, 22 methods, most returning `{tstr: any}` whose shape is in each method's `description`):
reads `resolvePoolAccount(defA, defB)` (carries the instance-wide `feeBps`), `configAccount()` (authority, program ids, swap and protocol fee),
`tokenHoldings(walletOpen)`, `resolveTokens({tokenIds}, walletOpen)`, and the **legacy** `feeTiers()` → `[1,5,30,100]` (fees are instance-wide now, so the app no longer needs it); quotes
`swapExactInQuote/OutQuote(in, out, amount, slippageBps)`, `createPoolQuote`, `addLiquidityQuote`,
`removeLiquidityQuote`; submits `swapExactInput/Output(...)` → bare tx hash or `""`,
`createPool/addLiquidity/removeLiquidity/syncReserves/transferOwnership/withdrawProtocolFees/createPriceObservations/
createOraclePriceAccount(request)` → `{status:"ok"|"error", error, transactionId}` (`createPool` no longer takes a `feeBps`);
selectors `setAmmProgramId({...})` and `setConfigId({configId})` (which namespaced AMM instance to talk to; empty falls back to env `AMM_CONFIG_ID`). Amounts are JSON integers or decimal strings (floats rejected). The
program id comes from env `AMM_PROGRAM_BIN` (path to `amm.bin`) on the **host process**, or from
`setAmmProgramId`; the UI sets both ids from a network registry URL ([AmmUiBackend.cpp#L45-L56](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/amm/src/AmmUiBackend.cpp#L45-L56)).
`transferOwnership` and `withdrawProtocolFees` are admin-only: the connected wallet must control the config's authority.

Chain I/O goes through `lez_core`: `account_id_from_base58`, `get_account_public`, `list_accounts`,
`send_generic_public_transaction`. Signing therefore uses the shared `lez_core` wallet.
`amm_ui` keeps its wallet at `~/.lee/wallet/` and adopts an already-open shared wallet.

**Compatibility.** 0.3.0 to 0.3.2 *target* the legacy `lez_core`. Both packages declare `lez_core` exactly `"0.4.3"`. `lez-programs` pins `lez_core` to the 0.4.3 release on `release/lez-0.2.4`
([flake.nix#L38-L59](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/flake.nix#L38-L59)), and the module's 4-argument `send_generic_public_transaction` calls and `amm_ui`'s
`lez_core.open(config, storage, statistics)` / `create_new(config, storage, statistics, password)` match that version
([amm_module_impl.cpp#L499-L500](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/amm/src/amm_module_impl.cpp#L499-L500),
[LogosWalletProvider.cpp#L122-L123](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/shared/wallet/src/LogosWalletProvider.cpp#L122-L123), [L149-L150](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/shared/wallet/src/LogosWalletProvider.cpp#L149-L150)).
The consequence is the [LEZ split](#the-lez-split-lez_core-043-vs-080): the DEX cannot sit beside `lez_wallet_ui` 1.5.0 or `lez_explorer_ui` 1.4.3 (`lez_core >=0.8.0`), and it will not work against `lez_core` 0.8.x even if forced
(inferred from the argument counts, not run: **unverified**). Since 2026-12-14 the signed 0.3.2 installs from the
catalog on Basecamp 0.4.2: the `lez_core` 0.4.3 it pulls in was re-published, signed, from the same commit
([the split](#the-lez-split-lez_core-043-vs-080), [Gotchas](#gotchas--open-questions)).

## `token_module` + `token_ui` (LEZ Token Program)

Same wrapper pattern: `logos-token-module@59eda49` and `logos-token-ui-module@6c33fd5` re-export `lez-programs@d0db0a2`
([flake.nix#L19](https://github.com/logos-blockchain/logos-token-module/blob/59eda49b5dd11fd0c0c4e469670ada7652a1d9a4/flake.nix#L19))
([modules/token](https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/token), [apps/token](https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/token)). Both are 0.1.2, released 2026-12-14 and signed with the new key: 0.1.0's code (2026-10-30, wrappers `2afe8a7` / `255f0ca`) under a new version; `d0db0a2` changes only the `metadata.json` versions ([lez-programs#506](https://github.com/logos-blockchain/lez-programs/pull/506)).
0.1.1 (2026-12-04, wrappers `b6bc57a` / `ee91a77`) was the same code released unsigned ([lez-programs#500](https://github.com/logos-blockchain/lez-programs/pull/500)).
Both declare `lez_core` exactly `"0.4.3"`; `token_ui` also needs `token_module`.

`token_module` ([token_module_impl.h#L14-L142](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/token/src/token_module_impl.h#L14-L142); contract `modules/token_module/token_module.lidl`, 16 methods) is headless and every method returns a map
(`{status:"ok"|"error", error, ...}`; the failure codes and the success fields are in each method's `description`, not repeated here):
- reads: `programInfo()`, `inspectDefinition(id)`, `inspectHolding(id)`, `inspectMetadata(id)`, `walletTokenAccounts()` (the wallet's own Token Program accounts, from live reads);
- creates: `createFungible`, `createFungibleWithMetadata`, `createNonFungible`, `initializeHolding`;
- moves: `transfer(senderHolding, recipientHolding, amountRaw)`, `burn`, `mint`, `mintWithAuthority`, `printNft`;
- authority: `setAuthority`, `setAuthorityWithAuthority`.
Amounts are exact raw `u128` (`any`: an integer or a decimal string, see the descriptions). The Token program id comes from env `TOKEN_PROGRAM_ID` or `TOKEN_PROGRAM_BIN`
on the **host process** (if both are set they must agree), reported by `programInfo`. There is no setter, unlike `amm_module`.

What it calls: `lez_core` only, for `account_id_from_base58` / `account_id_to_base58`, `get_account_public`, `list_accounts` and
`send_generic_public_transaction` ([token_module_impl.cpp#L512-L517](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/token/src/token_module_impl.cpp#L512-L517)). Signing is by the shared wallet. New accounts must be fresh **public**
wallet accounts that the caller created through `lez_core` and passes in; the module "reuses the host-loaded `lez_core` instance", never opens a second wallet and never creates account keys
([README#L28-L31](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/token/README.md#L28-L31)). Public accounts only: "no private/shielded token flow" ([README#L262](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/token/README.md#L262)).

`token_ui` (`apps/token`, contract = `modules/token_ui/interface.rep`, 35 members) is a Qt UI over the same wallet code as `amm_ui`
(`~/.lee/wallet/`, `LEE_WALLET_HOME_DIR`): wallet slots (`createNewDefault`, `createNew`, `openExisting`, `disconnectWallet`, account creation and balances) plus one slot per `token_module` method with string arguments, returning `QVariantMap`.
`createNew*` return the BIP39 mnemonic once so the UI can force a backup ([TokenUiBackend.rep](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/apps/token/src/TokenUiBackend.rep)).

## `oracle_module` (TWAP oracle)

Wrapper `logos-twap-oracle-module@c3ec400` over `lez-programs@d0db0a2` ([modules/oracle](https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/oracle)), 0.1.1, released 2026-12-14 and signed with the new key; declares `lez_core` exactly `"0.4.3"`. It is 0.1.0's code (2026-10-30, wrapper `a964dc4`, signed with the revoked key) under a new version ([lez-programs#506](https://github.com/logos-blockchain/lez-programs/pull/506)). Nothing in the catalog depends on it and it has no UI.
API ([oracle_module_impl.h#L17-L81](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/oracle/src/oracle_module_impl.h#L17-L81); contract `modules/oracle_module/oracle_module.lidl`, 9 methods, all returning `{tstr: any}`, all but `programInfo()` taking `request: {tstr: any}`):
- selection and reads: `setOracleProgramId({...})` (empty restores env `TWAP_ORACLE_PROGRAM_ID`), `programInfo()` (the id from the selection, else `TWAP_ORACLE_PROGRAM_ID`, else the ImageID of `TWAP_ORACLE_PROGRAM_BIN`), `feedAddresses({priceSourceId, windowDurationMs})` (derives the current-tick, observations, price and clock ids; does not check existence);
- creates (the price source signs): `createCurrentTickAccount`, `createPriceObservations`, `createOraclePriceAccount`;
- updates: `updateCurrentTick` (the source signs), and the permissionless `recordTick` and `publishPrice` (no signer).
Prices are Q64.64 `u128`; ticks are signed `i32`; the request fields are in each method's `description`.

What it calls: `lez_core` for `account_id_from_base58`, `get_account_public`, `list_accounts` and `send_generic_public_transaction`
([oracle_module_impl.cpp#L199-L206](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/oracle/src/oracle_module_impl.cpp#L199-L206)). It signs only with **public** wallet accounts: it reads the wallet inventory and a price source that is missing or private returns `source_not_signable`
([README#L226-L228](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/modules/oracle/README.md#L226-L228)). `amm_module.createPriceObservations` / `createOraclePriceAccount` are AMM-program instructions that chain into the TWAP oracle program (its id is `twapOracleProgramId` in the AMM config); `amm_module` calls only `lez_core` and never `oracle_module`.

---

## Trust boundaries (summary)

| asset | held by | who can use it (Basecamp 0.4.2 defaults) |
|---|---|---|
| LEZ keys (`storage.json`, sealed under a password or plaintext without one) | `lez_core` process | any loaded module, via `transfer_*` / `send_*` / `bridge_withdraw`. `accounts_ui` picks a fee payer from it by itself. `amm_module`, `token_module` and `oracle_module` sign with the legacy shared wallet's **public** accounts and add no key holder |
| LEZ channel signing key (`<sequencer_dir()>/channel_signing_key`) | `lez_core` process | created by `setup_sequencer` (the LEZ App's Explorer tab and the archived explorer do it on first launch); any loaded module can set up, start or stop the sequencer |
| embedded sequencer RPC (`127.0.0.1:3040` by default, a kernel-picked port for the LEZ App's follower; no caller auth) and metrics (`0.0.0.0:9000` unless the config says otherwise) | `lez_core` process once started | any local process; the metrics port, any host that can reach this one |
| L1 node keys (`keystore.yaml`) | `blockchain_module` process | any loaded module, via `wallet_*`, `channel_deposit*`, `pow_claim`, keystore methods |
| LEZ mnemonic | returned once by `lez_core.create_new` | the caller (wallet UI shows it as a recovery phrase) |
| sequencer DB (`rocksdb-<channel>`) | `lez_core` | read-only queries; `reset_storage` deletes it, and with `clean_wallet_data` the wallet file too |
| indexer DB | `lez_indexer_module` | read-only queries; `reset_storage` deletes it |

## Events

| module | event | payload |
|---|---|---|
| `blockchain_module` | `newBlock`, `processedBlock`, `libBlock` | one JSON string; `null` = stream ended |
| `lez_core`, `lez_indexer_module`, `amm_module`, `token_module`, `oracle_module` | — | none; poll (the LEZ App's Explorer tab and `lez_explorer_ui` poll `lez_core` every 2 s) |

## Gotchas & open questions

- **On Basecamp 0.4.2 every package here installs from the catalog except `logos_execution_zone`.** 0.4.2 installs a
  package under a name in Logos's catalogue only if a Logos key signed it, dependencies included, and refuses an
  unsigned release in Logos's own catalogue as "Logos hasn't signed this release yet"
  ([#643](https://github.com/logos-co/logos-basecamp/pull/643), [platform.md](platform.md)). In index 2026-12-17:
  - The latest releases are signed with the current key: `blockchain_module`/`blockchain_ui` 0.4.4, `lez_core` 0.8.1,
    `lez_wallet_ui` 1.5.0, `lez_explorer_ui` 1.4.3, `lez_indexer_module` 1.2.2, `amm_module`/`amm_ui` 0.3.2,
    `token_module`/`token_ui` 0.1.2 and `oracle_module` 0.1.1. The first four were released on 2026-12-17.
  - Their dependencies resolve to signed releases: the wallet and explorer to `lez_core` 0.8.1, and the DEX, token and
    oracle to `lez_core` 0.4.3, re-published signed on 2026-12-14 ([the split](#the-lez-split-lez_core-043-vs-080)).
  - `logos_execution_zone` 1.0.0 is unsigned and refused, as are the older unsigned releases (`lez_core` 0.8.0, 0.5.x
    and 0.4.0 to 0.4.2, `lez_wallet_ui` 1.4.0, `lez_explorer_ui` 1.4.1, …). `oracle_module` 0.1.0, `token_*` 0.1.0 and
    `amm_*` 0.3.0 carry the revoked key.
  - Whether a `lez_core` 0.4.3 installed earlier from the unsigned October artifact is replaced by the signed one,
    which has the same version number, is **unverified**. So is installing both `lez_core` lines at once
    ([the split](#the-lez-split-lez_core-043-vs-080)).
  - Basecamp's developer build (`nix run .#bin-bundle-dir-dev-portable` at tag `0.4.2`) installs packages whoever
    signed them, with its own data folder.

  On **0.4.1** the unsigned releases install after the unsigned-package warning, the new-key ones install as Logos's,
  and only the revoked-key ones are refused. The DEX and token were re-released unchanged and unsigned on 2026-12-04
  for 0.4.1 ([lez-programs#500](https://github.com/logos-blockchain/lez-programs/pull/500)), then the DEX, token and
  oracle unchanged and signed ([lez-programs#506](https://github.com/logos-blockchain/lez-programs/pull/506)): the DEX
  published on 2026-12-11, the rest on 2026-12-14 with signed `lez_core` 0.8.1, `lez_wallet_ui` 1.4.1,
  `lez_explorer_ui` 1.4.2 and `lez_indexer_module` 1.2.2 (catalog
  [#168](https://github.com/logos-co/logos-modules-release/pull/168),
  [#172](https://github.com/logos-co/logos-modules-release/pull/172)). Catalog
  [#174](https://github.com/logos-co/logos-modules-release/pull/174) re-published `lez_core` 0.4.3 signed the same day.
  All of this was read from the index, the catalog and Basecamp's source, **not run**.
- **Basecamp 0.4.2's other app limits do not touch this stack.** Apps can no longer open files or links through the
  OS (`Qt.openUrlExternally`, [#639](https://github.com/logos-co/logos-basecamp/pull/639)) or load native code through a
  `qmldir` ([#642](https://github.com/logos-co/logos-basecamp/pull/642)). Neither appears in `blockchain_ui` 0.4.4,
  `lez_wallet_ui` 1.5.0, `lez_explorer_ui` 1.4.3, `amm_ui` 0.3.2 or `token_ui` 0.1.2 at their pinned commits (searched, not run).
- **Ask the bridge intents through `intents_module`.** Since `blockchain_ui` 0.4.4 and `lez_wallet_ui` 1.5.0,
  `blockchain.bridge`, `blockchain.receive_address` and `lez.choose_deposit_account` are provided and asked only by the
  two apps' backend modules, through `intents_module`. A view's `logos.request` on Basecamp's QML path reaches neither
  (see [`blockchain_ui`](#blockchain_ui)), so ask from your backend and declare the intent in `uses`. The previous
  releases (0.4.3, 1.4.1) used only the QML path, so an old and a new release do not reach each other: update both.
  Three LEZ apps (`lez_explorer_ui`, `token_ui`, `amm_ui`) are the last catalog apps without a backend module, and the
  archived explorer still asks `basecamp.apps.launch` from its view. Basecamp's intents doc says the QML path goes in 0.5
  ([app-to-app-intents.md#L329](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L329)).
- **Two LEZ lines, one `lez_core` slot.** `lez_wallet_ui` and `lez_explorer_ui` want `lez_core >=0.8.0`; the DEX, token and oracle
  packages want exactly `0.4.3`; `accounts_ui` declares no range and was built against a 0.5.1-era ABI that matches neither.
  Whether Basecamp installs both, refuses one, or replaces one is **unverified**; see [The LEZ split](#the-lez-split-lez_core-043-vs-080).
- **0.8.0 changed nearly every `lez_core` signature and renumbered its error codes.** Rebuild against the 0.8.0 contract;
  do not adapt 0.5.x call sites by hand ([Version drift](#using-lez_core-from-another-module)).
- **`send_generic_*` with an empty actor-state list fails** in 0.8.0 even though the header allows it (see the generic calls above).
- **`start_sequencer` returns 0 when a sequencer is already running**, and a wallet opened with `force_rpc = false`
  is left with a dangling sequencer when anyone stops or restarts it (read from source).
- **Patch releases that break.** `blockchain_module` 0.3.4 removed four methods in a patch release, and `lez_core` 0.5.1 changed
  `create_new`/`open`/`send_generic_*` in another. Do not trust a patch-level range to be compatible.
- **Which channel is LEZ testnet?** The UIs agree: `blockchain_ui` 0.4.4 (like 0.4.0 to 0.4.3) ships `lez_channel_id`
  `0404…04`, `lez_wallet_ui` 1.5.0 ships `lez_networks.testnet.channel_id` `0404…04` (1.4.1 had `lez_testnet.channel_id`),
  and `lez_explorer_ui` 1.4.3 defaults to `0404…04` ([478a05e](https://github.com/logos-blockchain/lez-explorer-ui/commit/478a05e),
  2026-11-28). The LEZ App's devnet preset has its own channel, `b1f3…a9`, which `blockchain_ui` does not deposit into. Before that the values were `0101…01` and `0303…03`, and the unused indexer's sample is still `8301…01`.
  That `0404…04` is the channel the sequencer at `testnet.lez.logos.co` serves is **unverified**.
- Basecamp dev (`nix build`) builds only install `-dev` variants; catalog packages are portable
  variants — test catalog installs on a portable/distributed Basecamp (see `stacks/platform.md`).
- `doctests/logos-execution-zone-runtime.test.yaml` in the `lez_core` repo still names `logos_execution_zone` in its prose.
- Recipient identifiers: with `lez_core` ≤0.5.1, `wallet_ffi_resolve_private_account` reported identifier 0 for every owned
  private account; do not read meaning into it (Muster labbook §9). Not rechecked on 0.8.0.
- `lez_core` has no events: wallet changes made by another caller (another app syncing, creating
  accounts) are invisible until you re-read `list_accounts`.

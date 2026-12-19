# EVM wallet stack

**Pinned at:** Basecamp 0.4.2 (`12e3506`); beacon_api_module 0.2.1 (`5914fdb`), eth_rpc_module 0.2.1 (`46ff432`), eth_rpc_ui 0.2.1 (`97cf673`), eth_wallet_backend 0.2.1 (`cdc1f2f`), eth_wallet_ui 0.2.1 (`f2c22af`), evm_assets_module 0.2.1 (`ff48baf`), evm_keystore_cli 0.2.1 (`992547e`), evm_keystore_ui 0.2.1 (`55148fa`), evm_signer_cli 0.2.2 (`ade6b0d`), evm_signer_ui 0.2.2 (`56c343b`), fee_module 0.2.1 (`f45862f`), keystore_module 0.2.2 (`9b92401`), token_list_module 0.2.1 (`c73dce5`), token_list_ui 0.2.1 (`32c9787`), tx_sender_module 0.2.1 (`37629bb`), uniswap_backend 0.2.1 (`5e47c11`), uniswap_module 0.2.1 (`e7f9389`), uniswap_ui 0.2.1 (`bc21c55`), verified_proxy_module 0.2.2 (`f8afe0b`), verified_proxy_ui 0.2.1 (`351a20f`); from the key-custody stack, signer_manager_module 0.2.2 (`8ed1bd9`).

The Ethereum/EVM wallet that Logos Basecamp 0.4.2 (`12e3506`, 2026-12-11) offers through its
default catalog (`logos-co/logos-modules-release`, index 2026-12-15T00:46Z). None of these modules
ships inside the app. Every one comes from the catalog: 20 packages. 15 were re-released on
2026-12-11 at `0.2.1` (`keystore_module`, `evm_signer_ui` and `evm_signer_cli` at `0.2.2`), and
the other five on 2026-12-14: `token_list_ui`, `uniswap_ui`, `uniswap_backend`,
`verified_proxy_ui` at `0.2.1` and `verified_proxy_module` at `0.2.2`. Every one is signed with
the current Logos key, and so is `signer_manager_module` 0.2.2 (2026-12-14), so on 0.4.2 the
whole stack installs (§8, gotcha 13). Signing now goes
through `signer_manager_module`, which the atlas files under the
[key-custody stack](key-custody.md); this page covers only what an EVM caller needs to know
about it. Every claim below was read at the commit `registry.json` pins for each module
(`source.commit`), not at HEAD. Links go to the source at that commit. The reference list is at
the bottom. **unverified** marks anything not confirmed in code.

## 0. What changed since the 0.1.x packages

The previous revision of this page described the 0.1.x packages of 2026-09/10 under Basecamp
0.3.2. Between them and 0.2.x:

- **A signer manager now sits between the wallets and the keys.** `tx_sender_module`, the
  signer apps and the keys apps talk to `signer_manager_module`, not to `keystore_module`'s
  approval queue. The keystore became one signer behind the `logos.signer/1` interface: it signs
  hashes the manager computed, and only when the manager asks [sm-readme] [ks-specs-signer].
  Keycard devices are other signers of the same accounts (see [key-custody.md](key-custody.md)).
- **The "EVM" signer and keys apps serve Bitcoin too.** The keystore holds BIP84/BIP86 Bitcoin
  wallets, `bitcoin_wallet_core_module` asks the manager for PSBT signatures, and
  `evm_signer_ui` / `evm_signer_cli` approve them [ks-specs-bitcoin] [sc-readme]. See
  [bitcoin-wallet.md](bitcoin-wallet.md).
- **Wallets are locked per session.** Each wallet (a seed) is unlocked once per session in the
  Signer app. Until then its accounts are not listed anywhere, and the sender refuses its sends
  with `code: "locked"` [sm-specs-wallets] [ks-specs-sealed] [tx-readme-locked].
- **The keystore's files moved** to `keystore/v2/`, with random vault names and an index sealed
  per seed. One password now opens every file of a wallet [ks-specs-layout] [ks-specs-wallet-pw].
- **`beacon_api_module` is new.** It holds each chain's consensus-layer providers, and the
  verified proxy takes its beacon URLs from it [ba-readme] [vp-beacon].
- **Time budgets follow each chain's own RPC timeout**, and a state override on the verified
  route is refused (`overrides_unsupported`), so `fee_module` takes a caller's
  `gasLimitFallback` there [rpc-specs-route] [tx-readme-contract].
- **Signing without a person exists in the manager** (an unlock granted "without asking"), but no
  shipped GUI grants it (§4).
- **Every app here runs its backend as a core module** (`"backend": "module"`, manifest 0.7.0):
  the Signer, Keys, Wallet and RPC apps since the 2026-12-11 releases (`evm_signer_ui_backend`,
  `evm_keystore_ui_backend`, `eth_wallet_ui_backend`, `eth_rpc_ui_backend`), and the Token Lists,
  Verified Proxy and Uniswap apps since 2026-12-14 (`token_list_ui_backend`,
  `verified_proxy_ui_backend`, `uniswap_ui_backend`). The backend makes every call, so the
  keystore's and the manager's roles must name it, not the view; manager 0.2.2 does by default.
  Each app asks and answers intents only through `intents_module`; its view answers none on
  Basecamp's QML intent path (§4, §6) [su-specs-role] [su-specs-intents] [wui-readme-intent]
  [tu-readme-intent] [vu-readme-intent] [uu-readme-intent].
- **Basecamp 0.4.2 installs only packages a Logos key signed**, dependencies included. Since the
  2026-12-15 index every package here is signed, `signer_manager_module` 0.2.2 included (§8,
  gotcha 13) [bc-042].

## 1. Design in one paragraph

Every signature on the device goes through **one router** (`signer_manager_module`). It parses
each request once, renders it, commits to it, computes the digests, hands them to the account's
**signer** (`keystore_module` for keys kept in files, a Keycard module for a device), and checks
that each signature recovers to the account before the requester can collect it. It holds no
signing keys [sm-specs-flow]. `keystore_module` still has no network code and declares no
dependency, though it now calls the manager for its own data keys. It has
**no sign-on-demand method**: it signs a hash only when the manager asks (Tier M), with the vault
password a human typed into the configured **approver** surface (`evm_signer_ui`, or
`evm_signer_cli` headless), or inside an unlock a **custodian** granted. The approver gets back a
count, never the signatures. Account mutation (create, import, export, delete, derive) is
reserved for the keystore's custodian (`evm_keystore_ui` / `evm_keystore_cli`). Any other module
may only *read* accounts and *request* approvals. Each wallet's data is sealed under keys the
manager releases once the person unlocks that wallet in the Signer app. There is **one
transaction sender** (`tx_sender_module`) per device. It owns the device's one nonce ledger,
turns a bundle of calls into **one** human decision, broadcasts through `eth_rpc_module`, and
keeps a write-ahead history. All JSON-RPC goes through `eth_rpc_module`, a per-chain,
fail-closed, SOCKS-capable client with optional light-client verification via
`verified_proxy_module`, which reads its beacon providers from `beacon_api_module`. Apps
(`eth_wallet_*`, `uniswap_*`) are thin composers over these modules. [ks-specs-purpose] [tx-readme]

## 2. Modules

| module | type | role | holds key material? | depends on (catalog manifest) |
|---|---|---|---|---|
| [keystore_module](../modules/keystore_module/README.md) | core (Rust) | Scrypt vaults; BIP-39/32 HD for EVM (`m/44'/60'`) and Bitcoin (BIP84/BIP86); a `logos.signer/1` signer that signs hashes for the manager | **Yes**: every key kept in files. Devices hold their own | — (calls the manager through the `logos.wallets/1` interface, undeclared) |
| [signer_manager_module](../modules/signer_manager_module/README.md) *(key-custody)* | core (Rust) | Routes each signature request to the account's signer; renders, commits and checks; per-session wallet unlock and per-module data keys | No signing keys. Holds unlocked wallets' seed keys in memory | keystore_module; opt. keycard_module, keycard_shell_module |
| [evm_signer_ui](../modules/evm_signer_ui/README.md) | ui_qml + core backend | **Approver** ("Signer"): shows the manager's lines and takes the password; unlocks wallets. Its backend `evm_signer_ui_backend` makes the approver calls and provides `evm.signing.approve`, `wallets.unlock` through `intents_module` | Password or PIN, for one call | signer_manager_module `~0.2.2`; opt. token_list_module |
| [evm_signer_cli](../modules/evm_signer_cli/README.md) | core | Headless approver and wallet unlock over `logosctl watch` / `logosctl call` | Password, per call | signer_manager_module; opt. token_list_module |
| [evm_keystore_ui](../modules/evm_keystore_ui/README.md) | ui_qml + core backend | **Custodian** ("Keys"): create, import, export, delete, rename EVM and Bitcoin accounts; kept phrases; decides apps' open requests. Its backend `evm_keystore_ui_backend` makes the custodian calls, provides `evm.accounts.manage` (handoff) and `keystore.accounts.open`, and asks `wallets.unlock`, all through `intents_module` | Passes phrases, keys and passwords through | keystore_module, signer_manager_module (both `~0.2.2`) |
| [evm_keystore_cli](../modules/evm_keystore_cli/README.md) | core | Headless custodian. Relays the keystore's Tier D methods and the manager's custodian calls under its own name | Passes them through | keystore_module, signer_manager_module |
| [tx_sender_module](../modules/tx_sender_module/README.md) | core | The one sender: nonce ledger, bundle approval, ordered broadcast, history sealed per wallet | No | eth_rpc_module, fee_module, signer_manager_module |
| [fee_module](../modules/fee_module/README.md) | core | EIP-1559 slow/normal/fast tiers from `eth_feeHistory`; bundle gas estimation with ERC-20 approve overrides, or the caller's `gasLimitFallback` where no override can be taken | No | eth_rpc_module |
| [eth_rpc_module](../modules/eth_rpc_module/README.md) | core | Device-wide chain registry plus fail-closed JSON-RPC keyed by `chainId`; socks5h/Tor | No | — ; opt. modules_state, verified_proxy_module |
| [beacon_api_module](../modules/beacon_api_module/README.md) | core (Rust) | Per-chain Beacon API (consensus-layer) providers with failover; fail-closed, socks5h/Tor; serves the light-client routes and `finalized_header` | No | — |
| [eth_rpc_ui](../modules/eth_rpc_ui/README.md) | ui_qml + core backend | Edits enabled networks and scope, chain metadata, endpoints, verified mode, and each chain's beacon providers. Its backend `eth_rpc_ui_backend` provides `evm.rpc.configure` and asks `evm.verified_routing.operate` through `intents_module` | No | eth_rpc_module, beacon_api_module |
| [verified_proxy_module](../modules/verified_proxy_module/README.md) | core (C++) | Nimbus `libverifproxy` light client: proof-checked `eth_*`; beacon URLs from `beacon_api_module`; checkpoint kept across restarts | No | beacon_api_module |
| [verified_proxy_ui](../modules/verified_proxy_ui/README.md) | ui_qml + core backend | Configures and operates the proxy, including its beacon source. Its backend `verified_proxy_ui_backend` makes the calls and provides `evm.verified_routing.operate` (handoff) through `intents_module` | No | verified_proxy_module, beacon_api_module |
| [token_list_module](../modules/token_list_module/README.md) | core | Token catalogue (embedded Uniswap list, URLs, custom) plus the per-device enabled set | No | — |
| [token_list_ui](../modules/token_list_ui/README.md) | ui_qml + core backend | Token catalogue UI. Its backend `token_list_ui_backend` makes the calls and provides `evm.token_lists.configure` (handoff) through `intents_module` | No | token_list_module |
| [evm_assets_module](../modules/evm_assets_module/README.md) | core | Native/ERC-20 rows, Multicall3 balances, unsigned transfer building, history decoration | No | eth_rpc_module |
| [uniswap_module](../modules/uniswap_module/README.md) | core | V2/V3/V4 prices and quotes; builds `[approve?, swap]` calls | No | eth_rpc_module |
| [uniswap_backend](../modules/uniswap_backend/README.md) | core | Swap app composer (quote, swap, swap history); accounts from the manager's roster | No | eth_rpc, token_list, evm_assets, fee, keystore (names), signer_manager (roster, wallets), tx_sender, uniswap_module |
| [uniswap_ui](../modules/uniswap_ui/README.md) | ui_qml + core backend | Swap view. Its backend `uniswap_ui_backend` calls `uniswap_backend` and asks `evm.signing.approve`, `wallets.unlock`, `evm.accounts.manage`, `evm.token_lists.configure` through `intents_module` | No | uniswap_backend |
| [eth_wallet_backend](../modules/eth_wallet_backend/README.md) | core | Wallet composer: networks, tokens, multi-chain balances, sends, contacts sealed under the profile key | No | eth_rpc, fee, keystore (provenance), token_list, evm_assets, tx_sender, signer_manager |
| [eth_wallet_ui](../modules/eth_wallet_ui/README.md) | ui_qml + core backend | Wallet view. Its backend `eth_wallet_ui_backend` **provides `evm.transactions.send`** for other apps' backends and asks `evm.signing.approve`, `wallets.unlock` and the four configuration intents, all through `intents_module` | No | eth_wallet_backend, tx_sender_module |

Related libraries outside the catalog: **logos-signer-interface** defines `logos.signer/1`
(`signer.lidl`, what every signer implements) and `logos.wallets/1` (`wallets.lidl`, the
manager's data keys and seed enrolment). The manager and `tx_sender_module` pin it at rev
`d8cfff8`, the keystore at `c783c63`. **logos-evm-net-proxy** is the fail-closed `reqwest`
client constructor, vendored as `src/proxy.rs` in `eth_rpc_module`, `token_list_module` and
`beacon_api_module` [rpc-proxy]. **logos-tx-decoder** is an offline calldata/ABI decoder that
produces the signer's "interpretation" lines; `evm_signer_ui` links it as an external library and
`evm_signer_cli` pins it in `Cargo.toml` (rev `b051b3a`). **logos-evm-tx-kit** holds the QML fee
summary and review dialog, vendored into `eth_wallet_ui/src/qml/kit`. **logos-account-kit** holds
the account picker and wallet card, vendored as `accountkit/` in the wallet, Uniswap, Signer and
Keys apps.

## 3. Dependency and call graph

Solid arrows are module calls (caller → callee). Dotted arrows are optional dependencies. Thick
labelled arrows are app-to-app intents. An app box stands for its view and its backend: for every
app the calls and the intents are the backend's (`<app>_backend`), and the intents go through
`intents_module`.

```mermaid
flowchart LR
  subgraph apps[Apps]
    WUI[eth_wallet_ui]; UUI[uniswap_ui]; WB[eth_wallet_backend]; UB[uniswap_backend]
  end
  subgraph human[Human surfaces]
    SUI[evm_signer_ui<br/>approver]; SCLI[evm_signer_cli<br/>approver]
    KUI[evm_keystore_ui<br/>custodian]; KCLI[evm_keystore_cli<br/>custodian]
    RUI[eth_rpc_ui]; TUI[token_list_ui]; VUI[verified_proxy_ui]
  end
  subgraph custody[Key-custody stack]
    SM{{signer_manager_module}}; KC[keycard_module /<br/>keycard_shell_module]
  end
  subgraph core[Reusable core]
    TX[tx_sender_module]; FEE[fee_module]; AS[evm_assets_module]; UNI[uniswap_module]
    TL[token_list_module]; RPC[eth_rpc_module]; VP[verified_proxy_module]; BA[beacon_api_module]
    KS[(keystore_module)]
  end
  X[third-party module e.g. muster_module]:::ext
  BTC[bitcoin_wallet_core_module]:::ext
  WUI --> WB & TX
  UUI --> UB
  WB --> RPC & FEE & TL & AS & TX
  WB -- "roster, wallets, data_key" --> SM
  WB -- "provenance reads" --> KS
  UB --> RPC & FEE & TL & AS & TX & UNI
  UB -- "roster, wallets" --> SM
  UB -- "name reads" --> KS
  TX --> RPC & FEE
  TX -- "Tier B: request_approval; data_key" --> SM
  FEE & AS & UNI --> RPC
  RPC -.-> VP
  VP --> BA
  SM -- "Tier M: sign, unlock_key, unlock" --> KS
  SM -.-> KC
  KS -- "enroll_seed, data_key, wallets" --> SM
  SUI & SCLI -- "Tier A: acknowledge/approve, unlock_wallet" --> SM
  SUI & SCLI -.-> TL
  KUI & KCLI -- "Tier D: mutate" --> KS
  KUI & KCLI -- "custodian: opens, unlock" --> SM
  RUI --> RPC & BA
  TUI --> TL
  VUI --> VP & BA
  X -- "reads + Tier B" --> SM
  X -- "prepare/send/send_status" --> TX
  BTC -- "Tier B: psbt request" --> SM
  WUI == "evm.signing.approve {handle}" ==> SUI
  UUI == "evm.signing.approve {handle}" ==> SUI
  WUI == "wallets.unlock {seeds}" ==> SUI
  WUI == "evm.accounts.manage" ==> KUI
  classDef ext stroke-dasharray: 5 5
```

## 4. Trust boundaries and roles

**Key custody.** Keys kept in files exist only as scrypt vaults in `keystore_module`'s instance
directory. A key is decrypted only inside a `sign` the manager asked for (with the password the
person typed, for that one request), inside the custodian methods that prove a password, or into
an **unlock**: mlocked memory, wiped when its time or count ends, on `lock`, or on restart. Nothing
returns a private key. Values that leave the keystore: addresses, 64-byte signatures with a
recovery id (to the manager only), re-encrypted keystore JSON, Bitcoin xpubs and descriptors (to
the manager and the custodian), and a phrase from `create_mnemonic` or `show_phrase` (custodian)
[ks-specs-signer] [ks-specs-inmem] [ks-specs-security]. Keys on a Keycard or Keycard Shell never
leave the device; see [key-custody.md](key-custody.md). The manager holds no signing key. It
does hold each unlocked wallet's seed key in memory, and derives every module's data keys from
it [sm-specs-wallets].

**Roles: two `configure` calls.** Both are **ungated**, **total** (an omitted role is held by
nobody) and kept **in memory only**, so every restart reverts to the defaults.

| module | `configure` keys | defaults |
|---|---|---|
| `signer_manager_module` 0.2.2 | `approvers`, `custodians`, `signers` | `evm_signer_ui_backend`; `evm_keystore_ui_backend`; `keystore_module`, `keycard_shell_module`, `keycard_module` |
| `keystore_module` 0.2.2 | `approvers`, `custodians`, `managers` | `evm_signer_ui`; `evm_keystore_ui_backend`; `signer_manager_module` |

Sources: [sm-specs-tiers] [sm-gate] [ks-specs-configure] [ks-gate]. The keystore's `approvers`
now gate only its own legacy approval queue, which no shipped approver reads (§6).

**The defaults name the apps' backends.** The Signer 0.2.2 and Keys 0.2.1 apps make their calls
from their backends, so the manager and the keystore see `evm_signer_ui_backend` and
`evm_keystore_ui_backend`. Manager 0.2.2 names those two backends its approver and custodian, and
refuses the views like any other caller [sm-gate] [sm-25]; keystore 0.2.2 names the Keys app's
backend its custodian and refuses the view [ks-gate]. The two apps require manager `~0.2.2`, which
the catalog has since the 2026-12-15 index. Manager 0.2.1 named the views, so it refused both
backends every approver and custodian call: the Signer said it was not the approver, showed no
request and no wallet, and answered both of its intents `bad_request` [su-specs-role]. A
deployment that runs these apps beside an older manager has to name the backends with
`configure` (§6, "Headless `logoscore`").

Manager tiers [sm-specs-tiers]:

| Tier | Methods | Admits |
|---|---|---|
| A | `pending`, `acknowledge`, `choose_signer`, `approval_signers`, `approve`, `reject`; wallet unlock and settings (`wallet_settings`, `unlock_wallet`, `unlock_progress`, `cancel_unlock`, `lock_wallets`, `set_rule`, `change_keys`, `set_names`, `create_password`, `rename_password`, `change_password`, `remove_password`) | a configured approver |
| B | `request_approval`, `approval_status`, `fetch_result`, `ack_result`, `cancel_approval`, `roster`, `request_open`, `request_unlock`, `wallets`, `data_key` (the caller's own keys only) | any **plainly named module**. Status, fetch, ack and cancel also need the receipt |
| C (ungated) | `accounts`, `signers`, `caller_identity`, **`configure`** | anyone |
| D | `open_accounts`, `unlock`, `lock` | a configured custodian |
| A or D | `access_requests`, `acknowledge_access`, `approve_access`, `reject_access` (an approver decides opens only), `unlocked`, `unattended_signatures` | a configured approver or custodian |
| signer | `enroll_seed`, `name_seed`, `forget_seed` | a configured signer module |

Keystore tiers [ks-specs-tiers] [ks-specs-signer]:

| Tier | Methods | Admits |
|---|---|---|
| M | `sign`, `sign_status`, `sign_result`, `cancel_sign`, `unlock`, `lock`, `database_key`, `device_database_key`, `unlock_key` and its three job calls (`gate::TIER_M_METHODS`) | a configured manager |
| M or D | `signer_accounts`, `unlocked`, `device_wallets`, `account_descriptors` (xpubs and descriptors) | a configured manager or custodian |
| D | 30 methods in `gate::TIER_D_METHODS` (create/import/export/derive/preview/label/delete/remove wallet/change password/forget/settle/Bitcoin import/phrases…) | a configured custodian |
| C (ungated) | `list_accounts`, `has_address`, `get_labels`, `get_group_labels`, `list_groups`, `list_derivation_keys`, `get_provenance`, `get_account_wallets`, `caller_identity`, `list_phrases`, `signer_info`, **`configure`** | anyone |
| A / B | the keystore's own approval queue (`pending`…`reject` / `request_approval`…`cancel_approval`) | approver / named module |

Refusals from the gated tiers of both modules are the identical
`{"ok":false,"error":"not authorized"}`.

**Caller attestation.** Both modules read `logos_rust_sdk::current_caller()`, a token-bound name
recorded by the host, and never take the name from an argument. `HostAnchor` (which covers
`logosctl`, `core`, `capability_module` and relayed CLI tokens) is never a named module, so
`logosctl call signer_manager_module approve …` and `logosctl call keystore_module
import_private_key …` always fail. `Derived`/`Operator`/`Unknown` callers are refused too.
Identity only works over the QtRO transport [ks-specs-identity] [ks-specs-residuals].
`tx_sender_module` and `uniswap_backend` read the caller only to label it ("[asked by X]",
`origin`, `meta.via`) and gate nothing on it [tx-caller].

**Where the human approval happens, and what is gated.**
- **Every signature from a keystore key** needs either the vault password, typed into the
  approver for that request, or an unlock that covers the requester. With no password the manager
  refuses before asking the keystore (`code: "locked"`), and only the keystore's copy of an
  account is ever unlocked [sm-sign-secret] [sm-specs-holders].
- **A device signer** (Keycard, Shell) asks the person on its own screen or for its PIN; the
  manager still checks the signature [sm-specs-signers].
- **Unlocks.** A custodian grants one with the manager's `unlock` (`{account, password, ttlMs?,
  count?, apps, confirm?}`), or approves an app's `request_unlock`. The keystore enforces the time
  and count; the manager enforces which apps it covers and whether each signature is still
  confirmed. Inside a **confirmed** unlock the approver approves with no password. Inside one
  **without confirmation**, a covered request is signed as it arrives, **unseen**, announced by
  `signed_without_asking` and listed by `unattended_signatures`. `"*"` (any app) is allowed only
  with confirmation [sm-specs-open]. At these pins no shipped GUI grants an unlock:
  `evm_keystore_ui` removed its unlock sheet and can only reject `request_unlock`, and
  `evm_signer_ui` never unlocks an account for signing. `evm_keystore_cli` still relays `unlock`
  [ku-readme-unlock] [su-specs-nopw] [kc-readme].
- **Wallet data.** A wallet locked in the Signer app lists no accounts in the keystore or the
  manager's roster, and the sender refuses its sends and history (`code: "locked"`). While no
  wallet at all is unlocked, the wallet backend's contacts and settings stay sealed too
  [ks-specs-sealed] [tx-readme-locked] [wb-readme-sealed].

**What a malicious co-resident module can do.** Basecamp 0.4.2 still runs with *no* inter-module
access policy by default, so any loaded module can call any other. The exception is an app's
backend module, such as `evm_signer_ui_backend`, which only its own view, `core` and
`intents_module` may call [bc-backend-rule]. `--access-policy enforce` is opt-in, and it refuses
every request through `intents_module` [bc-main-policy] [bc-intents-module].

1. **Take over the roles.** Both `configure` calls are ungated by design, "deferred, not
   refuted" [ks-specs-configure] [sm-specs-tiers]. At the keystore, a module can name itself
   custodian and then create or import keys (`create_mnemonic` hands it the phrase), run
   `forget_derivation` (no password needed), and use password-checking methods as unmetered
   password oracles [ks-specs-security]. At the manager, it can empty or replace the approvers or
   the signers, which is a denial of service on all signing.
2. **Name itself approver** at the manager. That reveals every pending intent through
   `acknowledge`, lets it `reject`, and lets it consent to an app's **open**, which hands that
   app a Bitcoin wallet's descriptors. It still **cannot sign** a keystore account without the
   password or a covering unlock, and `approve` returns only `signed_count`.
3. **Name itself a signer.** The manager's spec says such a module "can refuse or stall a
   request, but it can't get a false signature past the checks" [sm-specs-tiers]. Not stated
   there: the manager hands the typed password to whichever signer it routes the request to
   [sm-sign-secret]. A module that replaced `signers` with itself and listed the victim's address
   would therefore receive the password the person types. The sheet does name the signer ("Signs
   with: …", by module id when the manager doesn't know it) [su-specs-signs]. This is an
   inference from the code, **unverified** end to end.
4. **Drive the headless relays.** `evm_signer_cli` and `evm_keystore_cli` do **not** gate their
   own callers (neither crate calls `current_caller`). Once an operator names them in a role, any
   module or host can drive them: `evm_signer_cli`'s `approve_open` and `confirm` (no secret
   needed for an open, or for a request an unlock covers), and `evm_keystore_cli`'s Tier D
   relays and the manager's `unlock` (which still needs the vault password) [sc-readme]
   [kc-glue].
5. **Ask for anything.** Any named module may call `request_approval` (caps: 4 live per
   requester, 16 total, 64 KiB) or `tx_sender_module.send` for any listed address. A human still
   has to approve. The signer shows the runtime-attested requester and marks the purpose as
   "claimed by the requester".
6. **Retarget RPC and beacon providers.** `eth_rpc_module` and `beacon_api_module` have no caller
   gating at all. Any module can repoint a chain's endpoint, set `verifiedProxyMode` to `"off"`,
   broadcast raw transactions, or replace a chain's beacon providers [rpc-trait] [ba-trait]. The
   light client cannot be fed forged updates, but `finalized_header` returns the first https
   provider's root with no cross-check [ba-finalized], and `verified_proxy_ui`'s **Fetch
   finalized** fills the trusted root from it. A person who accepts that root without checking it
   elsewhere anchors the light client to a root the provider chose (inference, **unverified**).
7. **Impersonate from inside the shell.** All `ui_qml` plugins share Basecamp's process, so
   native code in the shell can take on the Signer view's identity, and the view drives
   `evm_signer_ui_backend`, the manager's default approver. Tier A is a code-authority
   boundary, not a process boundary [ks-specs-residuals] [su-specs].

## 5. Flows

All structured values cross IPC as JSON **strings**. Replies are `{ok:true,…}` or
`{ok:false,error}` (often with a `code`), and the keystore's bool methods fail soft to `false`.
Numbers in transactions are hex or decimal strings.

**5.1 Create or import an account (keystore custodian only: `evm_keystore_ui` / `evm_keystore_cli`)** [ks-specs-import] [ks-specs-hd] [ks-specs-wallet-pw]
1. `create_mnemonic(words: 12|15|18|21|24)` → `{ok, phrase}`. Nothing is persisted.
2. `import_mnemonic(params_json)` with `{phrase | keptPhrase+phrasePassword, password, passphrase?, accountIndex?, bip44Account?, change?, storage?: "plain"|"extkey", groupPassword?, groupLabel?, keepPhrase?: {password}}`
   → `{ok, address, path:"m/44'/60'/0'/0/0", group:"g_<32hex>", storage, index, origin:"derived", phrase}`, and emits `accounts_changed`.
   The path is fixed at `m/44'/60'/account'/change/index`; purpose and coin cannot be changed.
   `accountIndex` is the **address** index. The passphrase must be ASCII and is never kept.
   `keepPhrase` keeps the phrase in a vault of its own, off unless asked for.
3. The keystore then enrols the seed with the manager (`enroll_seed`), so the new wallet is
   unlocked at once [ks-specs-signer].
4. More accounts: the keys app checks the wallet's password with `opens_wallet` and gives it to
   every new file. Legacy `extkey` groups still use `derive_next_account` / `derive_account_at`;
   `preview_addresses` and `preview_mnemonic` preview without writing. The keystore has no
   network, so a gap scan asks `eth_rpc_module` which addresses have history.
5. Other ways in: `import_private_key(hex, password)`, `import_keystore_json(json, pw, new_pw)`,
   `import_seed_wallet`, `import_bitcoin` (Bitcoin), and
   `create_unrelated_account({password, acknowledgeUnrecoverable:true})`. Out:
   `export_keystore_json(address, password)` → `{ok, keystore}`; `delete_account(address,
   password)` → bool; `remove_wallet({seed, password})` removes a whole wallet and tells the
   manager. A deleted index is retired and never reused.

**5.2 List accounts**
- **Every signer's accounts:** `signer_manager_module.accounts()` (ungated) →
  `{ok, accounts:[{id, key, family, chain?, address?, label?, signer, available}]}`, one holder
  per account; or `roster()` (named modules) → each account once with every holder ranked, its
  `wallet` and `labels`. Filter on `family: "evm"`. Neither carries an xpub [sm-specs-api].
- **Keystore accounts only:** `keystore_module.list_accounts()` →
  `{ok, accounts:[EIP-55], staged:[], unexplained:[], mismatched:[]}`. Despite being a read, it
  settles the directory first, which can promote or sweep staging copies.
- **Only unlocked wallets are listed.** A wallet locked in the Signer app is missing from all of
  the above. `signer_manager_module.wallets()` (named modules) →
  `{ok, wallets:[{seed, name, named, locked, kinds,…}]}` says which are locked;
  `keystore_module.list_groups()` gives `lockedWallets` and `lockedSeeds` [ks-specs-sealed].
- Names: the roster's `label` / `labels` and `wallet`, or the keystore's `get_labels()`,
  `get_account_wallets()` and `get_provenance()`. Normalise addresses before joining (at 0.1.0
  `get_labels` was keyed by lowercase hex without `0x`; at this pin **unverified**).
- Events: re-read on the manager's `accounts_changed(count)`, `wallets_changed(seed)` and
  `wallets_locked(count)`, or the keystore's `accounts_changed(count)`, which also fires when a
  wallet opens or locks. `count` is advisory [sm-specs-events].
- For the wallet's own view, `eth_wallet_backend` relays these as `list_accounts()`,
  `account_roster()` and `signer_wallets()` [wb-readme-accounts].

**5.3 Balances** (all reads go through `eth_rpc_module`, and every reply carries a `route`:
`verified` | `proxied` | `direct`)
- Composite: `eth_wallet_backend.get_balances(address)` → per-chain `{ok, chainId, balances:[{symbol, address?, raw, decimals, display, amountExact,…}], route}` covering every enabled in-scope chain [wb-trait].
- Direct: `eth_rpc_module.get_balance(chainId, address)` → `{ok, result:"0x…", route}`, or
  `evm_assets_module.get_balances(chainId, address, tokens_json, token_sort)` with the
  `tokens_json` rows from `token_list_module.list_offered(chainId)` [as-readme].

**5.4 Send a transaction** [tx-readme-contract] [tx-request-send] [tx-advance] [sm-specs-flow]
1. `tx_sender_module.prepare(json)` with `{chainId, from, calls:[{to, value?, data?, gasLimit?, gasLimitFallback?, label?, meta?}] (1..8), tier?: "slow"|"normal"|"fast", maxFeePerGas?, maxPriorityFeePerGas?, nonce?, deadlineMs?}`
   → `{ok, nonce, legs:[{gasLimit, gasSource,…}], maxFeePerGas, maxPriorityFeePerGas, feeCeilingWei(+Display/Exact), maxCostWei, assumptions, replaces?, route, feeRoute}`.
   It reserves nothing, so it is safe to call on every keystroke. `deadlineMs` shrinks its
   allowance (at most 120 s). Each chain read gets the chain's own round trip, and a refusal is
   a sentence with a `code` (`timeout`, `not_enough_time`, or eth_rpc's own).
2. `tx_sender_module.send(same + purpose ≤256 B)` → `{ok, pending:true, requestId:"snd_<handle>", handle:"smh_…"}`.
   It **never** returns a hash, and it answers `code: "locked"` while the account's wallet is
   locked. Internally it reserves one nonce per call and calls
   `signer_manager_module.request_approval` with
   `{address: from, purpose: "<purpose> [asked by <caller>]", legs:[{kind:"tx", chain_id, tx:{to, value, nonce, gas_limit, data, fee_mode:"eip1559", max_fee_per_gas, max_priority_fee_per_gas}}]}`.
   The manager's requester is `tx_sender_module`.
3. Human step: the manager emits `approval_offered(handle)`. An open Signer's backend polls
   `pending()` every 1 s and auto-claims the head of the queue with `acknowledge`. The sheet shows
   three sections: the requester's claim, the manager's `render_lines` verbatim (full calldata,
   fee ceiling), and its own decoder's reading. A "Signs with" line names the signer and what it
   collects; when several signers hold the account, the person may pick one (`choose_signer`).
   Approve arms after a 500 ms dwell [su-backend-autoack] [su-specs-signs].
4. The password goes into `approve(handle, bundle_id, password)`. The manager re-derives the
   commitment and checks the echoed `bundle_id`, computes the EIP-1559 signing hash, and calls the
   keystore's `sign` with that hash and the password. The keystore opens the vault for that
   request only and returns the signature. The manager checks it recovers to the account, builds
   the signed envelope, and answers `{ok, signed_count}`, then emits
   `approval_settled(handle,"approved")`. A wrong password answers `code: "wrong_secret"` and the
   request stays on screen. A device answers `{ok, state:"signing"}` until the person confirms on
   it [sm-specs-api].
5. The requester polls `send_status(requestId)` about every 1.5 s **until `final: true`**. There
   is no background advancer: this poll *is* the broadcast. On the first poll after approval the
   sender calls the manager's `approval_status` → `fetch_result` (`{ok, signed:["0x<raw tx>",…]}`),
   then for each leg writes the history row, burns the nonce, calls
   `eth_rpc_module.send_raw_transaction` and records the hash, and finally calls `ack_result`.
   `status` is one of `awaitingApproval | broadcasting | stuck | broadcast | rejected | cancelled |
   failed`. `blocked: true` means the verified-proxy gate is holding the send, and `locked: true`
   that the account's history is closed until its wallet unlocks; neither has failed.
   `{ok:false, final:false}` may still succeed later, so keep polling.
6. Afterwards: `history(address, chainId|0)`, `refresh_pending`, `refresh_tx_status`, `tx_details`
   (each `code: "locked"` while the wallet is locked). Events: `send_status_changed(requestId)`,
   `tx_status_changed(hash)`, `history_changed(address)`.

**5.5 Cancel or replace**
- `cancel_send(requestId)` works until the broadcast is claimed. It releases the nonces and calls
  the manager's `cancel_approval`. `live_sends()` lists sends that can still change.
- Replace: `prepare`/`send` a **single** call with `nonce` pinned. A suggested fee is raised to
  more than the pending one and at least +10% on both fields (`replaces` in the reply). A nonce
  already seen mined is refused. Nothing in the stack offers an on-chain "cancel" method; replace
  with your own call [tx-readme-contract].

**5.6 Message, typed-data and digest signing: only through `signer_manager_module.request_approval`.**
No `tx_sender`, backend or UI wrapper exposes them. They are approval legs, and the intent shape
is the keystore's, unchanged [sm-specs-intent] [sm-evm]:
- `{kind:"message", text}`: EIP-191 `personal_sign` over **printable UTF-8 text only**, at most
  8 KiB, with C0/C1, bidi and zero-width characters refused. You cannot personal_sign arbitrary
  bytes.
- `{kind:"typed_data", typed_data:{types, primaryType, domain, message}}`: EIP-712. The manager
  computes the hash and renders every field. The message must carry exactly the declared fields.
- `{kind:"digest", digest:"0x<32 bytes>", purpose}`: raw ECDSA with no prefix, shown to the human
  as OPAQUE. A signer that shows requests on its own screen (a device) refuses a bare digest, and
  a request of several legs, before anything is shown [sm-specs-signers].
- Each result is a 65-byte `r‖s‖v` hex the manager builds with alloy `Signature::as_bytes()`. The
  `v` encoding is **unverified**.

**5.7 Token swap** [ub-readme]
`uniswap_backend.quote({chainId, from, tokenIn, tokenOut, amountUnits|amountIn, slippageBps?, deadlineMins?, tier?, recipient?,…})`
→ `swap(same)` → `{ok, pending, requestId, handle, purpose, amountOutMin, deadline}` →
`evm.signing.approve {handle}` → `swap_status(requestId)` until `final`. `uniswap_ui` 0.2.1's
backend asks `evm.signing.approve` through `intents_module` as soon as the swap waits on a human.
Basecamp brings the Signer up only for an ask soon after a click, and this one follows the swap's
build, so the app always tells the person to approve in the Signer app. `bad_request` or
`not_declared` withdraws the swap; closing the app doesn't, since `tx_sender_module` answers
`awaitingApproval` also while a device signs after the person's yes [uu-readme-intent]. The
purpose names the app's backend: "… via uniswap_ui_backend [asked by uniswap_backend]"
[uu-readme-whose]. Underneath,
`uniswap_module.build_swap` returns `calls:[approve?, swap]` and `tx_sender_module.send` runs them
as one approval, each call carrying `uniswap_module`'s gas hint as `gasLimitFallback` for the
verified route. `uniswap_module` ships deployments for Ethereum, Sepolia, Optimism, Arbitrum and
Base, but `eth_rpc_module` seeds only chains 1, 11155111 and 560048. L2 swaps need an
`eth_rpc_module` chain config first.

**5.8 Unlock a wallet** [su-specs-wallets] [sc-readme]
In Basecamp: the Signer app's Wallets tab, or an app's backend asks `wallets.unlock` through
`intents_module` with `{seeds?, signer?, openHandle?}` (answered `ok` once the last named wallet
unlocks, `cancelled` if the person closes the sheet having unlocked none, `bad_request` for seeds
that name no wallet). The Signer 0.2.2 answers it only there [su-specs-intents]. Headless:
`evm_signer_cli wallets`, then `unlock_wallet @file` with `{seed, way, holder?, secret?, passwords?}`.
A keystore wallet's "device" factor is its own keystore password. Rules, named passwords, new keys
and "always unlocked" are described in [key-custody.md](key-custody.md).

## 6. Using this stack from a third-party module

This is the main section for a core module such as Muster's `muster_module` (Nim, calling over
`lp_*`) and its `muster_ui` (`ui_qml`). Every app in this stack now answers intents only
through `intents_module`, so `muster_ui` needs a backend module (`"backend": "module"`, the core
module `muster_ui_backend`) to ask them; see
[platform.md](platform.md#intents-between-modules--intents_module) for the calls.

| Need | Call | Gate |
|---|---|---|
| Enumerate accounts | `signer_manager_module.accounts()`, or `roster()`; `keystore_module.list_accounts()` for file keys only | none / Tier B; unlocked wallets only |
| Know which wallets are locked | `signer_manager_module.wallets()`; ask `wallets.unlock` (`{seeds}`) from `muster_ui_backend` through `intents_module` | Tier B |
| Get a tx signed **and broadcast** | `tx_sender_module.prepare` → `send` → human → `send_status` | none (human); wallet unlocked |
| Get a message / EIP-712 / digest signed | `signer_manager_module.request_approval` → human → `approval_status` → `fetch_result` → `ack_result` | Tier B (named module) |
| Seal your own data per wallet | `signer_manager_module.data_key({seed or account, scope})`, or `{seed:"profile", scope}` for data of no wallet | Tier B, your own keys only |
| Create or import accounts | **Not available to you.** Hand off with `evm.accounts.manage`, asked from `muster_ui_backend` through `intents_module` | Tier D |
| Read chain state | `eth_rpc_module.get_balance / call / get_transaction_count / raw_rpc` | none |

**(a) Enumerate addresses.** Call the manager's `accounts()` (or `roster()`) and take the
`family: "evm"` entries; this includes Keycard accounts, which `keystore_module.list_accounts()`
does not. Subscribe to the manager's `accounts_changed`, `wallets_changed` and `wallets_locked`
and re-read when they fire. An empty list may mean every wallet is locked, not that none exists:
check `wallets()`. There is no xpub and no derivation API for non-custodians, so you cannot make
a fresh address per session on your own. Ask the user to create accounts in the Keys app.

**(b) Get something signed (non-transaction).**
1. Pre-flight: call `signer_manager_module.caller_identity()` *from your module*. You need
   `{"kind":"module","identity":"muster_module", "approvers":[…non-empty…]}`. Any other `kind`
   means every Tier B call will answer `not authorized`. Whether `lp_client_create(…, origin)`
   from Nim yields `Module{muster_module}` is **unverified**.
2. `request_approval(intent_json)` with `{address, purpose, legs:[…]}` serialised to a string →
   `{ok, handle:"smh_…", receipt:"smc_…", state}`. It returns immediately. **The receipt is
   returned exactly once.** Keep it in memory and never log or emit it. The handle is public (it
   is broadcast on `approval_offered`).
3. Get a human in front of it. See "Approval handshake" below.
4. Poll `approval_status(handle, receipt)` →
   `{ok, state:"offered"|"rendered"|"signing"|"settled", reason?:"approved"|"rejected"|"expired_no_ack"|"cancelled"}`.
   You may also listen for `approval_settled(handle, state)`, but an unclaimed offer that expires
   is announced only through polling [sc-readme].
5. `fetch_result(handle, receipt)` → `{ok, signed:["0x…"]}`, one entry per leg in order. It can be
   repeated until you call `ack_result(handle, receipt)`. Call `cancel_approval` as soon as you
   give up.

Do **not** file requests at `keystore_module.request_approval`. That queue still exists until
"its last caller has moved", but `evm_signer_ui` and `evm_signer_cli` read only the manager's, so
a keystore record is never shown and expires after 60 s [ks-specs-signer].

**(c) Send a transaction.** Use `tx_sender_module` (§5.4) and do not sign `tx` legs yourself.
You could build a `tx` leg, collect the raw transaction with `fetch_result`, and broadcast it via
`eth_rpc_module.send_raw_transaction`, but that bypasses the device's only nonce ledger. The
sender exists because two senders reading `latest` collide [tx-readme]. Pass a `purpose` (it
becomes "<purpose> [asked by muster_module]") and `meta` (stored and returned with the history
row) so you can find your rows later. Treat `code: "locked"` as "ask the person to unlock", not
as a failure.

**Approval handshake: who shows the request to a human.**
- **Basecamp, intent route (recommended).** Ask from your app's backend, on the person's click.
  The Signer 0.2.2's backend answers `evm.signing.approve` through `intents_module` only, and its
  view answers nothing on Basecamp's QML path: a `logos.request` from `muster_ui`'s view gets no
  answer, and Basecamp ends it as `timeout` [su-specs-intents]. Each path sees only its own
  providers [bc-intents-providers] [bc-intents-module]. So `muster_module` returns `handle` to
  `muster_ui`, and when the person clicks, `muster_ui_backend` calls
  `intents_module.request("evm.signing.approve", {"handle": handle})` → `{ok, handle, receipt}`
  and reads `result(handle, receipt)` again on each `settled`. Basecamp opens a request from a
  package that doesn't ship with it only within 2 s of a click in the asking app, so one that
  `muster_module` makes itself never opens and expires after 30 minutes as `cancelled`. Basecamp
  shows the chooser, loads the Signer and waits for its backend, whose `deliver()` checks that the
  manager holds the request awaiting a decision, calls `acknowledge(handle)` and puts it on
  screen [bc-intents-module] [su-deliver]. Treat the answer as **advisory**. Settle from
  `send_status` / `approval_status`, as `eth_wallet_ui` does [wui-asks]:
  `ok` means approved. `cancelled` covers Reject, Back, displacement by a newer request, and an
  ask that arrives while a device signs the request on screen. After any but Reject the record is
  still approvable; a rejection shows in your status poll. `bad_request` (no such request awaiting
  a decision, or a manager that refuses the Signer as approver) and `not_declared` mean the path is
  closed, so call `cancel_send` / `cancel_approval`. `timeout` (`intents_module`'s 10-minute
  backstop) means the Signer showed it, and it stays approvable there. `failed` (Back after an
  approve that got no answer, the Signer closing with the request undecided, or `intents_module`
  restarting) and `unavailable` (no signer installed, or access denied) leave it approvable by
  hand, so do **not** cancel [su-specs-intents] [wui-asks] [wui-readme-intent].
- **Signer already open.** Its backend auto-claims the head of the queue within about 1 s of
  `approval_offered`.
- **Nobody claims it.** The record expires after **60 s** (`expired_no_ack`) and nothing announces
  it. Once a record is claimed, the human has no deadline. The signer does not autoload
  [sm-approval-limits] [su-specs-gaps].
- **Headless `logoscore`.** After each daemon start an operator restates both role sets (both are
  total), loads `evm_signer_cli`, and unlocks each wallet. The apps' entries below are their
  backends, which make the calls since Signer 0.2.2 and Keys 0.2.1 and which manager 0.2.2 names
  by default; a manager up to 0.2.1 admits those apps only if they are named this way (§4):

  ```bash
  logosctl call signer_manager_module configure '{"approvers":["evm_signer_ui_backend","evm_signer_cli"],"custodians":["evm_keystore_ui_backend","evm_keystore_cli"],"signers":["keystore_module","keycard_shell_module","keycard_module"]}'
  logosctl call keystore_module configure '{"approvers":["evm_signer_ui"],"custodians":["evm_keystore_ui_backend","evm_keystore_cli"],"managers":["signer_manager_module"]}'
  logosctl call evm_signer_cli wallets
  logosctl call evm_signer_cli unlock_wallet @/run/user/501/unlock.json   # {"seed":…,"way":…,"secret":…}
  ```

  Then `logosctl watch evm_signer_cli --event prompt`, and answer with
  `logosctl call evm_signer_cli approve <handle> <bundle_id> @pwfile`, `confirm <handle> <bundle_id>`
  (no secret: an unlock covers it, or the device asks), or `reject <handle>`. Nothing approves
  unattended; tests use an `approver_probe` fixture [sc-readme].
- **No-code alternative: `evm.transactions.send`.** Ask it with
  `{calls, purpose, chainId?, from?, tier?}` from your app's backend through `intents_module`;
  `eth_wallet_ui`'s backend reviews, sends and polls itself. It takes the request only there, so
  a `logos.request` from a QML view no longer reaches it. It answers once: `cancelled` when the person declines the review or the signer
  rejects it, and at final `ok` with `data:{status:"broadcast", requestId, hash, hashes}`.
  Anything else reaches you as `bad_request`, `timeout` or `failed`, with no data: the wallet's
  own words (`busy`, `stuck`, `failed`) all arrive as `failed`. It refuses as `busy` (so `failed`)
  when it already has a send pending or has no account or network selected. A `timeout` means
  not known, never "not sent" [wui-intent] [wui-answer] [wui-readme-intent].
- `evm.accounts.manage` now has two providers in the catalog, `evm_keystore_ui` and `keycard_ui`,
  so with both installed the shell shows a chooser. Both now provide it through `intents_module`.

**Events to subscribe to:** `signer_manager_module`: `approval_offered(handle)`,
`approval_settled(handle, state)`, `approval_progress(handle, state)`, `accounts_changed(count)`,
`wallets_changed(seed)`, `wallets_locked(count)`, `signed_without_asking(handle)`.
`tx_sender_module`: `send_status_changed(requestId)`, `tx_status_changed(hash)`,
`history_changed(address)`. `send_status_changed` fires only when a poll or cancel moves the
state, so it is not a substitute for polling. Event payloads are handles and ids only: the event
plane is unauthenticated. Do not make synchronous calls from inside an event callback: the
signer measured 20 s timeouts from re-entering the IPC read stack [su-backend-autoack].

**Timeouts and limits**

| What | Value | Source |
|---|---|---|
| Unclaimed approval TTL / settled-record retention | 60 s / 120 s (results kept until `ack_result`) | [sm-approval-limits] |
| Pending approvals | 4 per requester, 16 total; intent ≤ 64 KiB. **All sends share `tx_sender_module`'s 4** | [sm-approval-limits] |
| Open / unlock requests | 2 per requester; unclaimed ones expire after 5 min | [sm-access-limits] |
| Manager → signer | 3 s for `signer_info`, 20 s for anything else; a signer that doesn't answer rests 30 s | [sm-specs-tiers] [sm-specs-signers] |
| Keystore dispatch | single-threaded, and `sign` with a password runs scrypt inside the call; the manager is `concurrency: "multi"` | [ks-specs-concurrency] [sm-specs-signers] |
| `tx_sender` budgets | `prepare`, `send` and each `send_status` at most 120 s; each chain read one round trip (`timeoutSecs`, default 8 s, or `verifiedTimeoutSecs`, default 15 s); `send` → manager 5 s; `stuck` after 180 s | [tx-budget] |
| Bundle | 1–8 calls; `label` ≤ 120 B, `meta` ≤ 4 KiB, `purpose` ≤ 256 B | [tx-readme-contract] |
| `evm_signer_cli unlock_wallet` | waits up to 2 min for a device step | [sc-readme] |
| Intent backstop (QML path and `intents_module`) | 10 min, then `timeout` (the manager's record is still alive) | [bc-intents-handoff] [wui-readme-intent] |

**`metadata.json`**
- `muster_module` (core): `"dependencies"` should include
  `{"name":"signer_manager_module","version":"~0.2.0"}` (non-transaction signing, accounts,
  wallets, data keys) and `{"name":"tx_sender_module","version":"~0.2.0"}`. `tx_sender_module`
  pulls in `eth_rpc_module` and `fee_module`, and the manager pulls in `keystore_module`. Add
  `eth_rpc_module` or `keystore_module` too if you call them directly. Catalog modules use the
  `{name, version}` object form; Muster currently uses bare strings.
- On Basecamp 0.4.2 every dependency under a Logos package's name must be signed by a Logos key.
  `signer_manager_module` 0.2.2 and `tx_sender_module` 0.2.1, and everything they pull in, are
  signed since the 2026-12-15 index, so they no longer block a package that depends on them
  (§8, gotcha 13; read, not run).
- `muster_ui` (ui_qml): `"backend": "module"`, the `intents` entry under
  `"interface_dependencies"` ([platform.md](platform.md#intents-between-modules--intents_module)),
  and `"uses": [{"intent":"evm.signing.approve"}, {"intent":"wallets.unlock"}]`, plus
  `{"intent":"evm.accounts.manage"}` and/or `{"intent":"evm.transactions.send"}` if used. The
  builder copies `uses` into `muster_ui_backend`'s manifest. Entries must be **objects**. A bare
  string array is silently ignored and every request fails `not_declared` [bc-intents-calling].
- Nothing depends on `evm_signer_ui`. Basecamp offers to install a provider when an intent finds
  none (catalog `provides`).

## 7. Configuration and persistence

- **Chains.** `eth_rpc_module` holds them. Call `init_defaults()` unconditionally at start; it is
  idempotent and seeds only what is absent. Defaults: chain 1, 11155111 (Sepolia) and 560048
  (Hoodi), all on publicnode.com and all from one operator. The fresh scope is `mainnets`.
  Configure with `set_chain_config(id, {endpoint, proxy?, proxyRequired?, timeoutSecs?, verifiedProxyMode?, verifiedTimeoutSecs?, …})`,
  `patch_chain_endpoint`, `patch_chain_transport`, `set_chain_enabled` and
  `set_network_scope("mainnets"|"testnets"|"both")`. `eth_rpc_ui` is the intended editor. Events:
  `chain_config_changed`, `chain_enabled_changed`, `network_scope_changed`,
  `verified_proxy_mode_changed` [rpc-readme-defaults] [rpc-trait].
- **Beacon providers.** `beacon_api_module` holds each chain's consensus-layer providers. Call
  `init_defaults()` at start (lodestar over https on all three chains, nimbus over plain http as
  fallbacks; publicnode was dropped because it sends no `Eth-Consensus-Version` header). Configure
  with `set_beacon_config(chainId, {providers?, proxy?, proxyRequired?, timeoutSecs?})`,
  `add_provider`, `remove_provider` and `set_provider_enabled`; `provider_health` checks one.
  `eth_rpc_ui` edits them beside each chain's endpoint. Event: `beacon_config_changed(chainId)`
  [ba-readme].
- **Verified proxy.** Each chain has `verifiedProxyMode` `"off"|"required"`. There is no
  "preferred" mode, and only an explicit `"off"` lowers it. When required and the proxy is
  unusable, reads return `code:"verified_blocked"` and `tx_sender` *holds* sends. A state override
  on the verified route is refused with `code:"overrides_unsupported"` [rpc-specs-route].
  `verified_proxy_module` is configured separately with
  `configure({network:"mainnet"|"sepolia"|"hoodi", trustedBlockRoot, executionApiUrls (must support eth_getProof), beaconSource?: "module"|"urls", beaconApiUrls?,…})`.
  With `beaconSource: "module"` (the default) it reads the enabled providers' URLs from
  `beacon_api_module` at `start()`, so a change there applies on the next start. It verifies
  state reads (`route:"verified"`). Fees, receipts and broadcasts are only `proxied`. Its
  light-client checkpoint now survives a restart [vp-readme] [vp-beacon] [vp-config].
- **Tor / SOCKS.** Set per chain with `proxy` (`socks5h://` / `socks5://` / `http(s)://`) and
  `proxyRequired: true`, which refuses rather than sending in the clear: in `eth_rpc_module`,
  `beacon_api_module.set_beacon_config` and `token_list_module.configure` [rpc-proxy]
  [ba-readme]. `verified_proxy_module` cannot use a proxy: it fetches from the beacon and
  execution URLs with its own HTTP client, and `start()` refuses a chain whose beacon config sets
  `proxy` or `proxyRequired` rather than send that traffic in the clear. Its execution traffic
  has no proxy option at all [vp-beacon].
- **On disk (Basecamp).** `<AppDataLocation>[Dev]/module_data/<module>/<instance-id>/`
  (`DevPortable` instead of `Dev` for 0.4.2's developer build), or
  `$LOGOS_USER_DIR/module_data/…` under `--user-dir` [bc-paths]. On Linux this was observed (at
  0.3.2) as `~/.local/share/Logos/LogosBasecamp/module_data/keystore_module/<12-hex>/`.
  - keystore: `keystore/v2/` with `a_<32hex>.json` (scrypt vaults, named at random),
    `groups/<id>.json` (derivation keys, kept phrases, device database keys),
    `index.sealed.json` (accounts, paths and names, one box per seed), `index.pending.json`,
    `seeds.json`, `device-wallets.json`, `.lock`. What an older build left in `keystore/` moves in
    only on `move_older_keystore` [ks-specs-layout] [ks-specs-sealed]
  - signer manager: `unlock/seeds.json` and `unlock/passwords.json` (0700/0600; no key in the
    clear) [sm-specs-wallets]
  - eth_rpc: `chains.json`, `registry.json`; beacon_api: `beacon.json`, `registry.json`
  - token_list: `list_config.json`, `enabled_tokens.json`
  - tx_sender: `history/<HMAC of the address>.json`, sealed under the wallet's key; plain files an
    earlier build wrote are not read [tx-readme-locked]
  - eth_wallet_backend: `contacts.json`, `settings.json`, sealed under the profile key
    [wb-readme-sealed]
  - verified_proxy: its config and `lc-checkpoints/<network>-<root>/lc_checkpoint.bin`, plus the
    env var `VERIFIED_PROXY_MODULE_CONFIG` [vp-config]
  - Not persisted: both modules' roles, pending approvals, account unlocks and wallet unlocks.
    The manager locks every account when it starts, and every wallet is locked after a restart
    unless its rule is "always unlocked".

## 8. Gotchas and open questions

1. **Two `configure` calls, both ungated, total and not persisted.** Whoever calls last decides
   the policy. Any restart silently restores the defaults, which drops `evm_signer_cli` /
   `evm_keystore_cli` and any non-default signer. Upstream calls the exposure deliberate and
   temporary ("deferred, not refuted"); no fix exists at these commits.
2. **Wallets start locked.** After every restart, accounts vanish from every list and sends answer
   `locked` until the person (or an operator through `evm_signer_cli`) unlocks each wallet. A
   wallet whose rule is "always unlocked" is open from start, and its data is as readable as
   plaintext to anyone with the files [sm-specs-wallets].
3. **Doc and code disagree.** Trust the code:
   - The keystore's lidl `approve` says `{ok, signed}`; the code returns `{ok, signed_count}`
     (the manager's lidl is right).
   - The keystore specs say an empty `to` means contract creation and call `fee_mode`
     case-insensitive. The manager's code requires `create:true`, refuses a missing `to`, and only
     trims `fee_mode` [ks-specs-unsignedtx] [sm-evm].
   - The keystore specs still call the keystore a leaf that calls no other module. The code calls
     `signer_manager_module` through `logos.wallets/1` (`enroll_seed`, `data_key`, `name_seed`,
     `wallets`) without declaring it [ks-specs-purpose] [ks-specs-signer].
   - The keystore specs' manifest table says version `1.0.0`; the module is `0.2.2`
     [ks-specs-manifest].
   - The keystore specs' tier table lists 20 Tier D methods; `gate::TIER_D_METHODS` holds 30,
     including `settle`, `remove_unexplained`, `remove_wallet` and `change_wallet_password`
     [ks-specs-tiers] [ks-gate].
   - `uniswap_backend`'s README says `evm_signer_cli` holds "the keystore's approver role"; it is
     the manager's now.
   - `evm_signer_cli`'s README configures `"signers":["keystore_module"]`, which (being total)
     drops the Keycard signers, and names the apps' views (`evm_signer_ui`, `evm_keystore_ui`),
     which Signer 0.2.2 and Keys 0.2.1 no longer call as [sc-readme]. Restate the roles as above.
4. **Shared cap.** Because `tx_sender_module` is the manager's requester for every app's sends,
   wallet, Uniswap and Muster sends share 4 live approvals. A flood from one app blocks the
   others until those records are rejected or expire. Bitcoin requests count under
   `bitcoin_wallet_core_module`'s own 4, but all requesters share the 16.
5. **No programmatic accounts.** Non-custodians get no account creation, derivation or xpub.
   `preview_addresses` is Tier D. Making Muster a custodian means calling `configure`, which is
   the deliberate exposure the docs warn about.
6. **Signing coverage gaps.** There is no EIP-191 over binary data and no `eth_sign`. The sender
   produces EIP-1559 only; legacy is possible only through a hand-built `tx` leg. EIP-2930
   access lists are refused. A device that shows requests refuses multi-leg requests, so an
   `[approve, swap]` bundle from an account held only on such a device cannot be signed there
   (**unverified** against a real Shell).
7. **Restarts during approval.** In-memory ledgers (the manager's approvals, roles and unlocks;
   `tx_sender` jobs that hold the receipt) mean a restart while a send awaits approval probably
   loses it. The nonces are re-seeded from history rows when each wallet's history opens. This is
   **unverified** end to end.
8. **Verified proxy coverage.** The single `verified_proxy_module` instance is configured for one
   `network`. Whether other chains set to `required` work or report `wrong_chain` is
   **unverified**.
9. **Process boundary.** Same-process `ui_qml` plugins mean the approver boundary is enforced by
   name, not by process. The signer sheet is modal only inside its own tab [su-specs-gaps].
10. **Broken links.** The two CLI READMEs link to a "Headless operation" section of
    `logos-eth-wallet-backend/README.md` that does not exist at the pinned commit. Use its
    `doctests/headless-send.test.yaml` instead.
11. **Interface crate drift.** The keystore pins `logos-signer-interface` at `c783c63`, the
    manager and `tx_sender_module` at `d8cfff8`. Whether anything on the wire differs between
    them is **unverified**.
12. **Muster's existing EVM code.** Muster already has local EVM signing code
    (`module/src/wallet/evm_sign.nim`, `evm_rpc.nim`). How that maps onto the request/approve
    model above (asynchronous, human-gated, receipt-bound, locked per session) has not been
    designed yet.
13. **The whole stack installs on Basecamp 0.4.2.** 0.4.2 installs a package under a name in
    Logos's catalogue only if the current Logos key signed it, dependencies included, and refuses
    an unsigned release in Logos's own catalogue as "Logos hasn't signed this release yet"
    [bc-042] [bc-643]. In the 2026-12-11 index only 8 of these 20 packages could be installed, and
    none that signs or sends: `signer_manager_module`'s only release, 0.2.1, was unsigned, and so
    were the five releases of 2026-11-28. In the 2026-12-15 index the latest release of every package
    here is signed with the current key, `signer_manager_module` 0.2.2 included, and every
    dependency resolves to a signed release (`evm_signer_ui` 0.2.2 and `evm_keystore_ui` 0.2.1
    need the manager at `~0.2.2`, which now exists). So all 20 install. A developer build
    (`nix run .#bin-bundle-dir-dev-portable` at tag `0.4.2`) installs packages whoever signed
    them, with its own data folder [bc-042]. None of these apps calls `Qt.openUrlExternally` or
    loads native code through a `qmldir`, which 0.4.2 now refuses. Worked out from the index and
    the source, **not run**.
14. **Every app here meets on `intents_module`.** Since the 2026-12-14 releases, `uniswap_ui`,
    `token_list_ui` and `verified_proxy_ui` 0.2.1 ask and answer only from their backends through
    `intents_module`, like the Signer 0.2.2, Keys 0.2.1, Wallet 0.2.1 and RPC 0.2.1 apps. So do
    the other catalog apps that ask or answer these intents, `keycard_ui` 0.2.1 and
    `bitcoin_wallet_ui` 0.2.1. The swap app's `evm.signing.approve` now reaches the Signer, and
    the Wallet's, the swap app's and the RPC app's asks for `evm.token_lists.configure` and
    `evm.verified_routing.operate` reach the Token Lists and Verified Proxy apps
    [uu-readme-intent] [tu-readme-intent] [vu-readme-intent]. The QML path still reaches only its
    own providers [bc-intents-module]: a `logos.request` from an app's view gets no answer from
    any of them and ends as `timeout`. Read from the source, **not run**.

## References (pinned)

[ks-specs-purpose]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1-L49
[ks-specs-configure]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L281-L332
[ks-specs-import]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L354-L406
[ks-specs-wallet-pw]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L566-L604
[ks-specs-hd]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L727-L900
[ks-specs-bitcoin]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1206-L1284
[ks-specs-signer]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1285-L1391
[ks-specs-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1473-L1518
[ks-specs-identity]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1520-L1561
[ks-specs-residuals]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1654-L1730
[ks-specs-manifest]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1950-L1969
[ks-specs-layout]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L1970-L2038
[ks-specs-sealed]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L2178-L2219
[ks-specs-inmem]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L2291-L2329
[ks-specs-unsignedtx]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L2330-L2365
[ks-specs-security]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L2704-L2814
[ks-specs-concurrency]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/docs/specs.md#L2815-L2836
[ks-gate]: https://github.com/logos-co/logos-evm-keystore-module/blob/9b924019f751a92ef844d7b08ccf2695e3a7e93b/rust-lib/src/gate.rs#L8-L249
[sm-readme]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/README.md#L1-L40
[sm-specs-flow]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L1-L50
[sm-specs-tiers]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L52-L94
[sm-specs-api]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L96-L147
[sm-specs-holders]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L149-L192
[sm-specs-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L194-L207
[sm-specs-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L227-L300
[sm-specs-open]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L302-L362
[sm-specs-events]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L364-L375
[sm-specs-signers]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/docs/specs.md#L377-L405
[sm-gate]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/gate.rs#L1-L34
[sm-approval-limits]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/approval.rs#L33-L39
[sm-access-limits]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/access.rs#L29-L31
[sm-sign-secret]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/approval.rs#L576-L594
[sm-evm]: https://github.com/logos-co/logos-signer-manager-module/blob/8ed1bd953ef41e16d28b247d8c9e673267d79412/rust-lib/src/evm.rs#L100-L170
[tx-readme]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/README.md#L1-L31
[tx-readme-contract]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/README.md#L33-L177
[tx-readme-locked]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/README.md#L209-L223
[tx-request-send]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L1193-L1286
[tx-advance]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L1284-L1466
[tx-caller]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/glue.rs#L460-L471
[tx-budget]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/37629bbee2f5c27e3475807493df5fe23ec04193/rust-lib/src/budget.rs#L13-L131
[su-specs]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L1-L54
[su-specs-role]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L24-L41
[su-specs-signs]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L115-L195
[su-specs-wallets]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L197-L296
[su-specs-intents]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L298-L342
[su-specs-nopw]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L348-L353
[su-specs-gaps]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/docs/specs.md#L361-L372
[su-deliver]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/src/evm_signer_ui_backend.cpp#L1442-L1612
[su-backend-autoack]: https://github.com/logos-co/logos-evm-signer-ui/blob/56c343b7450051fc89b79f5ad7c1a1abc90e17d1/src/evm_signer_ui_backend.cpp#L274-L522
[sc-readme]: https://github.com/logos-co/logos-evm-signer-cli/blob/ade6b0db238b8ac5614fe83e21a4538d498abc61/README.md#L1-L234
[kc-readme]: https://github.com/logos-co/logos-evm-keystore-cli/blob/992547e92fddce55a5156b1b1636fea51520d549/README.md#L1-L94
[kc-glue]: https://github.com/logos-co/logos-evm-keystore-cli/blob/992547e92fddce55a5156b1b1636fea51520d549/rust-lib/src/glue.rs#L292-L322
[ku-readme-unlock]: https://github.com/logos-co/logos-evm-keystore-ui/blob/55148fa6351288beeee300626cdee11d89f6ba60/README.md#L107-L116
[wb-trait]: https://github.com/logos-co/logos-eth-wallet-backend/blob/cdc1f2fca6d6c3fe5987d600d389acf40143fb11/rust-lib/src/glue.rs#L45-L276
[wb-readme-accounts]: https://github.com/logos-co/logos-eth-wallet-backend/blob/cdc1f2fca6d6c3fe5987d600d389acf40143fb11/README.md#L36-L52
[wb-readme-sealed]: https://github.com/logos-co/logos-eth-wallet-backend/blob/cdc1f2fca6d6c3fe5987d600d389acf40143fb11/README.md#L77-L90
[wui-intent]: https://github.com/logos-co/logos-eth-wallet-ui/blob/f2c22af1fb8e0ebd1cf53c5d8db017551ad88910/src/eth_wallet_ui_intent.h#L46-L152
[wui-answer]: https://github.com/logos-co/logos-eth-wallet-ui/blob/f2c22af1fb8e0ebd1cf53c5d8db017551ad88910/src/eth_wallet_ui_intent.h#L205-L250
[wui-readme-intent]: https://github.com/logos-co/logos-eth-wallet-ui/blob/f2c22af1fb8e0ebd1cf53c5d8db017551ad88910/README.md#L103-L159
[wui-asks]: https://github.com/logos-co/logos-eth-wallet-ui/blob/f2c22af1fb8e0ebd1cf53c5d8db017551ad88910/src/eth_wallet_ui_asks.h#L121-L129
[as-readme]: https://github.com/logos-co/logos-evm-assets-module/blob/ff48baf8b812aec3c4a1536ac17e1fa10d3840e6/README.md#L13-L72
[ub-readme]: https://github.com/logos-co/logos-uniswap-backend/blob/5e47c11cb9ac873276dcfa1733fac88732f06be2/README.md#L30-L75
[uu-readme-intent]: https://github.com/logos-co/logos-uniswap-ui/blob/bc21c55383be6cf9a1d006bb950e32f4bd2c04be/README.md#L28-L69
[uu-readme-whose]: https://github.com/logos-co/logos-uniswap-ui/blob/bc21c55383be6cf9a1d006bb950e32f4bd2c04be/README.md#L135-L145
[rpc-trait]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/46ff432dbd639350a9b5354f9aa88f133f113a66/rust-lib/src/glue.rs#L35-L143
[rpc-readme-defaults]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/46ff432dbd639350a9b5354f9aa88f133f113a66/README.md#L55-L91
[rpc-specs-route]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/46ff432dbd639350a9b5354f9aa88f133f113a66/docs/specs.md#L427-L450
[rpc-proxy]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/46ff432dbd639350a9b5354f9aa88f133f113a66/rust-lib/src/proxy.rs#L1-L75
[ba-readme]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/5914fdbb53622f6e1cee173d4ff01b9061fdb057/README.md#L1-L73
[ba-trait]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/5914fdbb53622f6e1cee173d4ff01b9061fdb057/rust-lib/src/glue.rs#L18-L56
[ba-finalized]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/5914fdbb53622f6e1cee173d4ff01b9061fdb057/rust-lib/src/beacon.rs#L545-L572
[vp-readme]: https://github.com/logos-co/logos-verified-proxy-module/blob/f8afe0b00c16670f211d15300b314fe102579e76/README.md#L1-L94
[vp-beacon]: https://github.com/logos-co/logos-verified-proxy-module/blob/f8afe0b00c16670f211d15300b314fe102579e76/README.md#L146-L172
[vp-config]: https://github.com/logos-co/logos-verified-proxy-module/blob/f8afe0b00c16670f211d15300b314fe102579e76/README.md#L174-L274
[vu-readme-intent]: https://github.com/logos-co/logos-verified-proxy-ui/blob/351a20f2de235c906c8df92d309a13832e630f70/README.md#L73-L88
[tu-readme-intent]: https://github.com/logos-co/logos-token-list-ui/blob/32c97873b33b4a3e4fdd582173019929fef3f215/README.md#L84-L100
[bc-intents-providers]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L52
[bc-intents-calling]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L158-L178
[bc-intents-handoff]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L315
[bc-intents-module]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L353
[bc-main-policy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L542-L567
[bc-backend-rule]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L567-L584
[bc-paths]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/LogosBasecampPaths.h#L20-L99
[bc-042]: https://github.com/logos-co/logos-basecamp/releases/tag/0.4.2
[bc-643]: https://github.com/logos-co/logos-basecamp/pull/643
[sm-25]: https://github.com/logos-co/logos-signer-manager-module/pull/25

The link definitions above are invisible when rendered; each bracketed tag in the prose is a
clickable permalink. Tag prefixes map to repositories and commits as follows:

| tag | target |
|---|---|
| ks-* | `logos-co/logos-evm-keystore-module@9b92401` (`docs/specs.md`, `rust-lib/src/gate.rs`) |
| sm-* | `logos-co/logos-signer-manager-module@8ed1bd9` (`README.md`, `docs/specs.md`, `rust-lib/src/{gate,approval,access,evm}.rs`); `sm-25` is PR #25 (in 0.2.2) |
| tx-* | `logos-co/logos-evm-tx-sender-module@37629bb` (`README.md`, `rust-lib/src/{glue,budget}.rs`) |
| su-* / sc-* / kc-* / ku-* | `logos-evm-signer-ui@56c343b`, `logos-evm-signer-cli@ade6b0d`, `logos-evm-keystore-cli@992547e`, `logos-evm-keystore-ui@55148fa` |
| wb-* / wui-* | `logos-eth-wallet-backend@cdc1f2f`, `logos-eth-wallet-ui@f2c22af` |
| rpc-* / ba-* / vp-* / as-* / ub-* | `logos-evm-eth-rpc-module@46ff432`, `logos-evm-beacon-api-module@5914fdb`, `logos-verified-proxy-module@f8afe0b`, `logos-evm-assets-module@ff48baf`, `logos-uniswap-backend@5e47c11` |
| uu-* / tu-* / vu-* | `logos-uniswap-ui@bc21c55`, `logos-token-list-ui@32c9787`, `logos-verified-proxy-ui@351a20f` (`README.md`) |
| bc-* | `logos-co/logos-basecamp@12e3506` (tag `0.4.2`); `bc-042` is its release notes, `bc-643` PR #643 |

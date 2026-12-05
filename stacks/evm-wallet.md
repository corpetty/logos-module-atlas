# EVM wallet stack

**Pinned at:** Basecamp 0.4.1 (`eb28eda`); beacon_api_module 0.2.0 (`d0ac27d`), eth_rpc_module 0.2.0 (`9590ff3`), eth_rpc_ui 0.2.0 (`37338ab`), eth_wallet_backend 0.2.0 (`23b6423`), eth_wallet_ui 0.2.0 (`6a43607`), evm_assets_module 0.2.0 (`8d6a71c`), evm_keystore_cli 0.2.0 (`c6db2ad`), evm_keystore_ui 0.2.0 (`f192df8`), evm_signer_cli 0.2.1 (`2cb46d8`), evm_signer_ui 0.2.1 (`4b4b196`), fee_module 0.2.0 (`f2065e7`), keystore_module 0.2.1 (`de0b8a1`), token_list_module 0.2.0 (`5750f54`), token_list_ui 0.2.0 (`33d9563`), tx_sender_module 0.2.0 (`f1754c3`), uniswap_backend 0.2.0 (`d1cc6d1`), uniswap_module 0.2.0 (`2755021`), uniswap_ui 0.2.0 (`65f2518`), verified_proxy_module 0.2.1 (`3c4dd15`), verified_proxy_ui 0.2.0 (`552125d`); from the key-custody stack, signer_manager_module 0.2.1 (`152c96d`).

The Ethereum/EVM wallet that Logos Basecamp 0.4.1 offers through its default catalog
(`logos-co/logos-modules-release`). None of these modules ships inside the app. Every one comes
from the catalog: 20 packages, all published 2026-11-28, at `0.2.0` except `keystore_module`,
`evm_signer_ui`, `evm_signer_cli` and `verified_proxy_module` at `0.2.1`. Signing now goes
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
| [evm_signer_ui](../modules/evm_signer_ui/README.md) | ui_qml | **Approver** ("Signer"): shows the manager's lines and takes the password; unlocks wallets. Provides `evm.signing.approve`, `wallets.unlock` | Password or PIN, for one call | signer_manager_module; opt. token_list_module |
| [evm_signer_cli](../modules/evm_signer_cli/README.md) | core | Headless approver and wallet unlock over `logosctl watch` / `logosctl call` | Password, per call | signer_manager_module; opt. token_list_module |
| [evm_keystore_ui](../modules/evm_keystore_ui/README.md) | ui_qml | **Custodian** ("Keys"): create, import, export, delete, rename EVM and Bitcoin accounts; kept phrases; decides apps' open requests. Provides `evm.accounts.manage` (handoff), `keystore.accounts.open`; uses `wallets.unlock` | Passes phrases, keys and passwords through | keystore_module, signer_manager_module |
| [evm_keystore_cli](../modules/evm_keystore_cli/README.md) | core | Headless custodian. Relays the keystore's Tier D methods and the manager's custodian calls under its own name | Passes them through | keystore_module, signer_manager_module |
| [tx_sender_module](../modules/tx_sender_module/README.md) | core | The one sender: nonce ledger, bundle approval, ordered broadcast, history sealed per wallet | No | eth_rpc_module, fee_module, signer_manager_module |
| [fee_module](../modules/fee_module/README.md) | core | EIP-1559 slow/normal/fast tiers from `eth_feeHistory`; bundle gas estimation with ERC-20 approve overrides, or the caller's `gasLimitFallback` where no override can be taken | No | eth_rpc_module |
| [eth_rpc_module](../modules/eth_rpc_module/README.md) | core | Device-wide chain registry plus fail-closed JSON-RPC keyed by `chainId`; socks5h/Tor | No | — ; opt. modules_state, verified_proxy_module |
| [beacon_api_module](../modules/beacon_api_module/README.md) | core (Rust) | Per-chain Beacon API (consensus-layer) providers with failover; fail-closed, socks5h/Tor; serves the light-client routes and `finalized_header` | No | — |
| [eth_rpc_ui](../modules/eth_rpc_ui/README.md) | ui_qml | Edits enabled networks and scope, chain metadata, endpoints, verified mode, and each chain's beacon providers. Provides `evm.rpc.configure`; uses `evm.verified_routing.operate` | No | eth_rpc_module, beacon_api_module |
| [verified_proxy_module](../modules/verified_proxy_module/README.md) | core (C++) | Nimbus `libverifproxy` light client: proof-checked `eth_*`; beacon URLs from `beacon_api_module`; checkpoint kept across restarts | No | beacon_api_module |
| [verified_proxy_ui](../modules/verified_proxy_ui/README.md) | ui_qml | Configures and operates the proxy, including its beacon source. Provides `evm.verified_routing.operate` | No | verified_proxy_module, beacon_api_module |
| [token_list_module](../modules/token_list_module/README.md) | core | Token catalogue (embedded Uniswap list, URLs, custom) plus the per-device enabled set | No | — |
| [token_list_ui](../modules/token_list_ui/README.md) | ui_qml | Token catalogue UI. Provides `evm.token_lists.configure` | No | token_list_module |
| [evm_assets_module](../modules/evm_assets_module/README.md) | core | Native/ERC-20 rows, Multicall3 balances, unsigned transfer building, history decoration | No | eth_rpc_module |
| [uniswap_module](../modules/uniswap_module/README.md) | core | V2/V3/V4 prices and quotes; builds `[approve?, swap]` calls | No | eth_rpc_module |
| [uniswap_backend](../modules/uniswap_backend/README.md) | core | Swap app composer (quote, swap, swap history); accounts from the manager's roster | No | eth_rpc, token_list, evm_assets, fee, keystore (names), signer_manager (roster, wallets), tx_sender, uniswap_module |
| [uniswap_ui](../modules/uniswap_ui/README.md) | ui_qml | Swap view. Uses `evm.signing.approve`, `wallets.unlock`, `evm.accounts.manage`, `evm.token_lists.configure` | No | uniswap_backend |
| [eth_wallet_backend](../modules/eth_wallet_backend/README.md) | core | Wallet composer: networks, tokens, multi-chain balances, sends, contacts sealed under the profile key | No | eth_rpc, fee, keystore (provenance), token_list, evm_assets, tx_sender, signer_manager |
| [eth_wallet_ui](../modules/eth_wallet_ui/README.md) | ui_qml | Wallet view. **Provides `evm.transactions.send`** for other apps; uses `evm.signing.approve`, `wallets.unlock` and the four configuration intents | No | eth_wallet_backend, tx_sender_module |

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
labelled arrows are Basecamp app-to-app intents (QML `logos.request`).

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
| `signer_manager_module` | `approvers`, `custodians`, `signers` | `evm_signer_ui`; `evm_keystore_ui`; `keystore_module`, `keycard_shell_module`, `keycard_module` |
| `keystore_module` | `approvers`, `custodians`, `managers` | `evm_signer_ui`; `evm_keystore_ui`; `signer_manager_module` |

Sources: [sm-specs-tiers] [sm-gate] [ks-specs-configure] [ks-gate]. The keystore's `approvers`
now gate only its own legacy approval queue, which no shipped approver reads (§6).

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

**What a malicious co-resident module can do.** Basecamp 0.4.0 still runs with *no* inter-module
access policy by default, so any loaded module can call any other. `--access-policy enforce` is
opt-in, and it refuses every request through Basecamp's new `intents_module` [bc-main-policy]
[bc-intents-module].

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
   native code in the shell can take on `evm_signer_ui`'s identity. Tier A is a code-authority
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
3. Human step: the manager emits `approval_offered(handle)`. An open Signer polls `pending()`
   every 1 s, auto-claims the head of the queue with `acknowledge`, and shows three sections:
   the requester's claim, the manager's `render_lines` verbatim (full calldata, fee ceiling), and
   its own decoder's reading. A "Signs with" line names the signer and what it collects; when
   several signers hold the account, the person may pick one (`choose_signer`). Approve arms
   after a 500 ms dwell [su-backend-autoack] [su-specs-signs].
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
`evm.signing.approve {handle}` → `swap_status(requestId)` until `final`. Underneath,
`uniswap_module.build_swap` returns `calls:[approve?, swap]` and `tx_sender_module.send` runs them
as one approval, each call carrying `uniswap_module`'s gas hint as `gasLimitFallback` for the
verified route. `uniswap_module` ships deployments for Ethereum, Sepolia, Optimism, Arbitrum and
Base, but `eth_rpc_module` seeds only chains 1, 11155111 and 560048. L2 swaps need an
`eth_rpc_module` chain config first.

**5.8 Unlock a wallet** [su-specs-wallets] [sc-readme]
In Basecamp: the Signer app's Wallets tab, or an app raises `wallets.unlock` with
`{seeds?, signer?, openHandle?}` (answered `ok` once the last named wallet unlocks, `cancelled`
if the person closes the sheet having unlocked none). Headless: `evm_signer_cli wallets`, then
`unlock_wallet @file` with `{seed, way, holder?, secret?, passwords?}`. A keystore wallet's
"device" factor is its own keystore password. Rules, named passwords, new keys and "always
unlocked" are described in [key-custody.md](key-custody.md).

## 6. Using this stack from a third-party module

This is the main section for a core module such as Muster's `muster_module` (Nim, calling over
`lp_*`) and its `muster_ui` (`ui_qml`).

| Need | Call | Gate |
|---|---|---|
| Enumerate accounts | `signer_manager_module.accounts()`, or `roster()`; `keystore_module.list_accounts()` for file keys only | none / Tier B; unlocked wallets only |
| Know which wallets are locked | `signer_manager_module.wallets()`; ask with QML `logos.request("wallets.unlock", {seeds})` | Tier B |
| Get a tx signed **and broadcast** | `tx_sender_module.prepare` → `send` → human → `send_status` | none (human); wallet unlocked |
| Get a message / EIP-712 / digest signed | `signer_manager_module.request_approval` → human → `approval_status` → `fetch_result` → `ack_result` | Tier B (named module) |
| Seal your own data per wallet | `signer_manager_module.data_key({seed or account, scope})`, or `{seed:"profile", scope}` for data of no wallet | Tier B, your own keys only |
| Create or import accounts | **Not available to you.** Hand off with QML `logos.request("evm.accounts.manage")` | Tier D |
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
- **Basecamp, intent route (recommended).** Raise the intent from QML. Basecamp 0.4.0 adds
  `intents_module`, through which app backends and core modules can ask, but each side sees only
  its own providers, and `evm_signer_ui` provides from the QML side. A request from a core module
  that doesn't ship with Basecamp also waits for a click in the asking app and otherwise expires
  after 30 minutes [bc-intents-providers] [bc-intents-module]. So `muster_module` returns `handle`
  to `muster_ui`, which calls `logos.request("evm.signing.approve", { handle: handle }, cb)`. The
  shell confirms the dispatch with the user, then loads `evm_signer_ui`, which calls
  `acknowledge(handle)` [su-view-intent]. Treat `cb` as **advisory**. Settle from `send_status` /
  `approval_status`, as `eth_wallet_ui` does [wui-askapprove]:
  `ok` means approved. `cancelled` covers Reject, Back and displacement by a newer request. After
  Back or displacement the record is still approvable; a rejection shows in your status poll.
  `bad_request` (handle unknown or settled), `not_declared` and `timeout` mean the path is
  closed, so call `cancel_send` / `cancel_approval`. `unavailable` means no signer is installed or
  access was denied; the user can still open the Signer by hand, so do **not** cancel. The shell's
  backstop is 10 min [bc-intents-calling] [bc-intents-handoff].
- **Signer already open.** Its backend auto-claims the head of the queue within about 1 s of
  `approval_offered`.
- **Nobody claims it.** The record expires after **60 s** (`expired_no_ack`) and nothing announces
  it. Once a record is claimed, the human has no deadline. The signer does not autoload
  [sm-approval-limits] [su-specs-gaps].
- **Headless `logoscore`.** After each daemon start an operator restates both role sets (both are
  total), loads `evm_signer_cli`, and unlocks each wallet:

  ```bash
  logosctl call signer_manager_module configure '{"approvers":["evm_signer_ui","evm_signer_cli"],"custodians":["evm_keystore_ui","evm_keystore_cli"],"signers":["keystore_module","keycard_shell_module","keycard_module"]}'
  logosctl call keystore_module configure '{"approvers":["evm_signer_ui"],"custodians":["evm_keystore_ui","evm_keystore_cli"],"managers":["signer_manager_module"]}'
  logosctl call evm_signer_cli wallets
  logosctl call evm_signer_cli unlock_wallet @/run/user/501/unlock.json   # {"seed":…,"way":…,"secret":…}
  ```

  Then `logosctl watch evm_signer_cli --event prompt`, and answer with
  `logosctl call evm_signer_cli approve <handle> <bundle_id> @pwfile`, `confirm <handle> <bundle_id>`
  (no secret: an unlock covers it, or the device asks), or `reject <handle>`. Nothing approves
  unattended; tests use an `approver_probe` fixture [sc-readme].
- **No-code alternative for QML apps.** `logos.request("evm.transactions.send", {calls, purpose, chainId?, from?, tier?})`
  goes to `eth_wallet_ui`, which reviews, sends and polls itself. It answers once, at final:
  `ok` with `data:{status, hash, hashes}`, or the status word as the error (the broker passes an
  unknown word such as `stuck` as `failed`). It answers `busy` if the wallet already has a send
  pending or has no account or network selected [wui-intent] [wui-readme-intent].
- `evm.accounts.manage` now has two providers in the catalog, `evm_keystore_ui` and `keycard_ui`,
  so with both installed the shell shows a chooser.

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
| Basecamp intent backstop | 10 min, then `timeout` (the manager's record is still alive) | [bc-intents-handoff] |

**`metadata.json`**
- `muster_module` (core): `"dependencies"` should include
  `{"name":"signer_manager_module","version":"~0.2.0"}` (non-transaction signing, accounts,
  wallets, data keys) and `{"name":"tx_sender_module","version":"~0.2.0"}`. `tx_sender_module`
  pulls in `eth_rpc_module` and `fee_module`, and the manager pulls in `keystore_module`. Add
  `eth_rpc_module` or `keystore_module` too if you call them directly. Catalog modules use the
  `{name, version}` object form; Muster currently uses bare strings.
- `muster_ui` (ui_qml): `"uses": [{"intent":"evm.signing.approve"}, {"intent":"wallets.unlock"}]`,
  plus `{"intent":"evm.accounts.manage"}` and/or `{"intent":"evm.transactions.send"}` if used.
  Entries must be **objects**. A bare string array is silently ignored and every request fails
  `not_declared` [bc-intents-calling].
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
- **On disk (Basecamp).** `<AppDataLocation>[Dev]/module_data/<module>/<instance-id>/`, or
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
   - The keystore specs' manifest table says version `1.0.0`; the module is `0.2.1`
     [ks-specs-manifest].
   - The keystore specs' tier table lists 20 Tier D methods; `gate::TIER_D_METHODS` holds 30,
     including `settle`, `remove_unexplained`, `remove_wallet` and `change_wallet_password`
     [ks-specs-tiers] [ks-gate].
   - `uniswap_backend`'s README says `evm_signer_cli` holds "the keystore's approver role"; it is
     the manager's now.
   - `evm_signer_cli`'s README configures `"signers":["keystore_module"]`, which (being total)
     drops the Keycard signers. Restate the defaults as above.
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

## References (pinned)

[ks-specs-purpose]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1-L49
[ks-specs-configure]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L281-L331
[ks-specs-import]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L353-L405
[ks-specs-wallet-pw]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L565-L603
[ks-specs-hd]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L726-L899
[ks-specs-bitcoin]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1205-L1283
[ks-specs-signer]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1284-L1390
[ks-specs-tiers]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1472-L1517
[ks-specs-identity]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1519-L1560
[ks-specs-residuals]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1653-L1729
[ks-specs-manifest]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1949-L1968
[ks-specs-layout]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L1969-L2037
[ks-specs-sealed]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2177-L2218
[ks-specs-inmem]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2290-L2328
[ks-specs-unsignedtx]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2329-L2364
[ks-specs-security]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2703-L2813
[ks-specs-concurrency]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/docs/specs.md#L2814-L2835
[ks-gate]: https://github.com/logos-co/logos-evm-keystore-module/blob/de0b8a11634cd5b88085c1a21ccfc5a0e9d3cac3/rust-lib/src/gate.rs#L8-L248
[sm-readme]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/README.md#L1-L36
[sm-specs-flow]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L1-L49
[sm-specs-tiers]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L51-L91
[sm-specs-api]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L93-L144
[sm-specs-holders]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L146-L189
[sm-specs-intent]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L191-L204
[sm-specs-wallets]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L224-L297
[sm-specs-open]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L299-L359
[sm-specs-events]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L361-L372
[sm-specs-signers]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/docs/specs.md#L374-L402
[sm-gate]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/gate.rs#L1-L30
[sm-approval-limits]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/approval.rs#L33-L39
[sm-access-limits]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/access.rs#L29-L31
[sm-sign-secret]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/approval.rs#L576-L594
[sm-evm]: https://github.com/logos-co/logos-signer-manager-module/blob/152c96d185f4b31d11485e5b0dca4b6266615e57/rust-lib/src/evm.rs#L100-L170
[tx-readme]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L1-L31
[tx-readme-contract]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L33-L177
[tx-readme-locked]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/README.md#L209-L223
[tx-request-send]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L1193-L1286
[tx-advance]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L1284-L1466
[tx-caller]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/glue.rs#L460-L471
[tx-budget]: https://github.com/logos-co/logos-evm-tx-sender-module/blob/f1754c3b13c7c580ee449116ba8982ca193e114d/rust-lib/src/budget.rs#L13-L131
[su-specs]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L1-L49
[su-specs-signs]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L108-L169
[su-specs-wallets]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L171-L262
[su-specs-nopw]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L264-L269
[su-specs-gaps]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/docs/specs.md#L277-L288
[su-view-intent]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/qml/SignerView.qml#L162-L210
[su-backend-autoack]: https://github.com/logos-co/logos-evm-signer-ui/blob/4b4b196b7b9750a04bdf6f9c012bd29f2ba5fa3b/src/evm_signer_ui_backend.cpp#L249-L398
[sc-readme]: https://github.com/logos-co/logos-evm-signer-cli/blob/2cb46d8d2a8456afa01b26906ffb206d064e26ec/README.md#L1-L234
[kc-readme]: https://github.com/logos-co/logos-evm-keystore-cli/blob/c6db2ad320f6e14d938d63d5d3fe4977ec909ca5/README.md#L1-L94
[kc-glue]: https://github.com/logos-co/logos-evm-keystore-cli/blob/c6db2ad320f6e14d938d63d5d3fe4977ec909ca5/rust-lib/src/glue.rs#L292-L322
[ku-readme-unlock]: https://github.com/logos-co/logos-evm-keystore-ui/blob/f192df8e9f06797dee865c9ca98c49ce7262cfce/README.md#L106-L115
[wb-trait]: https://github.com/logos-co/logos-eth-wallet-backend/blob/23b6423b25f9b367e6eb709d6fc30e9e25a9496f/rust-lib/src/glue.rs#L45-L276
[wb-readme-accounts]: https://github.com/logos-co/logos-eth-wallet-backend/blob/23b6423b25f9b367e6eb709d6fc30e9e25a9496f/README.md#L36-L52
[wb-readme-sealed]: https://github.com/logos-co/logos-eth-wallet-backend/blob/23b6423b25f9b367e6eb709d6fc30e9e25a9496f/README.md#L77-L90
[wui-intent]: https://github.com/logos-co/logos-eth-wallet-ui/blob/6a436075feaf69da386e8223725aa42d4ac3b7e6/src/eth_wallet_ui_intent.h#L46-L152
[wui-readme-intent]: https://github.com/logos-co/logos-eth-wallet-ui/blob/6a436075feaf69da386e8223725aa42d4ac3b7e6/README.md#L103-L109
[wui-askapprove]: https://github.com/logos-co/logos-eth-wallet-ui/blob/6a436075feaf69da386e8223725aa42d4ac3b7e6/src/qml/EthWalletView.qml#L165-L210
[as-readme]: https://github.com/logos-co/logos-evm-assets-module/blob/8d6a71c7a66fc906c8cf967c4c4ce2245da1dcec/README.md#L13-L72
[ub-readme]: https://github.com/logos-co/logos-uniswap-backend/blob/d1cc6d15224192ae1bc96ba47bd0172c335fa3c0/README.md#L30-L75
[rpc-trait]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/9590ff37ab4a93f579fb71a3de35cff9139633ac/rust-lib/src/glue.rs#L34-L142
[rpc-readme-defaults]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/9590ff37ab4a93f579fb71a3de35cff9139633ac/README.md#L55-L91
[rpc-specs-route]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/9590ff37ab4a93f579fb71a3de35cff9139633ac/docs/specs.md#L427-L450
[rpc-proxy]: https://github.com/logos-co/logos-evm-eth-rpc-module/blob/9590ff37ab4a93f579fb71a3de35cff9139633ac/rust-lib/src/proxy.rs#L1-L75
[ba-readme]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/d0ac27ddbed65089a54e45a5c7b805891c4c0e47/README.md#L1-L73
[ba-trait]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/d0ac27ddbed65089a54e45a5c7b805891c4c0e47/rust-lib/src/glue.rs#L18-L56
[ba-finalized]: https://github.com/logos-co/logos-evm-beacon-api-module/blob/d0ac27ddbed65089a54e45a5c7b805891c4c0e47/rust-lib/src/beacon.rs#L545-L572
[vp-readme]: https://github.com/logos-co/logos-verified-proxy-module/blob/3c4dd15ffff83f3c85052de4752e37b07532556a/README.md#L1-L94
[vp-beacon]: https://github.com/logos-co/logos-verified-proxy-module/blob/3c4dd15ffff83f3c85052de4752e37b07532556a/README.md#L146-L172
[vp-config]: https://github.com/logos-co/logos-verified-proxy-module/blob/3c4dd15ffff83f3c85052de4752e37b07532556a/README.md#L174-L274
[bc-intents-providers]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/docs/app-to-app-intents.md#L52
[bc-intents-calling]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/docs/app-to-app-intents.md#L158-L178
[bc-intents-handoff]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/docs/app-to-app-intents.md#L315
[bc-intents-module]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/docs/app-to-app-intents.md#L327-L353
[bc-main-policy]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/app/main.cpp#L537-L562
[bc-paths]: https://github.com/logos-co/logos-basecamp/blob/eb28eda096c3759eb34ab0d22556370bc8986360/app/utils/LogosBasecampPaths.h#L23-L80

The link definitions above are invisible when rendered; each bracketed tag in the prose is a
clickable permalink. Tag prefixes map to repositories and commits as follows:

| tag | target |
|---|---|
| ks-* | `logos-co/logos-evm-keystore-module@de0b8a1` (`docs/specs.md`, `rust-lib/src/gate.rs`) |
| sm-* | `logos-co/logos-signer-manager-module@152c96d` (`README.md`, `docs/specs.md`, `rust-lib/src/{gate,approval,access,evm}.rs`) |
| tx-* | `logos-co/logos-evm-tx-sender-module@f1754c3` (`README.md`, `rust-lib/src/{glue,budget}.rs`) |
| su-* / sc-* / kc-* / ku-* | `logos-evm-signer-ui@4b4b196`, `logos-evm-signer-cli@2cb46d8`, `logos-evm-keystore-cli@c6db2ad`, `logos-evm-keystore-ui@f192df8` |
| wb-* / wui-* | `logos-eth-wallet-backend@23b6423`, `logos-eth-wallet-ui@6a43607` |
| rpc-* / ba-* / vp-* / as-* / ub-* | `logos-evm-eth-rpc-module@9590ff3`, `logos-evm-beacon-api-module@d0ac27d`, `logos-verified-proxy-module@3c4dd15`, `logos-evm-assets-module@8d6a71c`, `logos-uniswap-backend@d1cc6d1` |
| bc-* | `logos-co/logos-basecamp@4ae39f3` (tag `0.4.0`) |

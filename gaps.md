# Roadmap vs. what ships in Basecamp 0.3.2

Checked **2026-11-30**. This compares the v0.3 testnet scope in
[`logos-co/roadmap` `content/testnets/v03.md`](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/testnets/v03.md)
(branch `v5` @ `865e762`; the page itself is unchanged since `f6da798`, 2026-07-20) with Basecamp
[0.3.2](https://github.com/logos-co/logos-basecamp/releases/tag/0.3.2) (tag `f2fae63`, 2026-10-06),
still the latest release: its 6 bundled modules (`package_manager`, `package_downloader`,
`capability_module`, `modules_state`, `package_manager_ui`, `storage_module`) and the 70 packages in
[`logos-co/logos-modules-release`](https://github.com/logos-co/logos-modules-release)
([index](https://github.com/logos-co/logos-modules-release/releases/download/index/index.json),
2026-11-30T12:29:49Z, the index the registry was built from). The
[v0.3 release notes](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/testnets/v03-release.md)
(last changed 2026-09-29, no 0.3.2 section) are cited where they differ.

Two things are newer than that scope and are **not** compared here:

- Basecamp [0.4.0-rc.3](https://github.com/logos-co/logos-basecamp/releases/tag/0.4.0-rc.3)
  (pre-release, 2026-11-29, tag `5f8d831`). The atlas follows the latest release, so its bundled modules
  are not in the registry.
- A v0.4 testnet page now exists:
  [`v04.md`](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/testnets/v04.md)
  (scope, 2026-11-12) and
  [`v04-release.md`](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/testnets/v04-release.md)
  (release notes, 2026-11-16). Its "Basecamp and Apps" list names the Bitcoin and Zcash wallets with
  their nodes and a "Revamped Signer" (one keystore plus Keycard), all of which are now in the default
  catalog; its AnonComms list names a combined Mix and Delivery module, which is not.

The [dev catalog](https://github.com/logos-co/logos-modules-dev) (15 packages, index
2026-11-30T12:29:57Z) and [`logos-release-set`](https://github.com/logos-co/logos-release-set)
(`6f19129`, unchanged since 2026-10-14) have no Bitcoin, Zcash, signer or mix-node entry.

**Since the 2026-11-04 check:**

- **Bitcoin and Zcash ship.** [logos-modules-release#141](https://github.com/logos-co/logos-modules-release/pull/141)
  (merged 2026-11-28, `89362e3`) added 20 packages: the Bitcoin and Zcash wallet stacks (7 each), the
  signer manager and three Keycard packages, and `tor_module`/`tor_ui`. All are 0.2.x and built for
  darwin-arm64, linux-amd64, linux-arm64 and windows-x86_64. [§ Bitcoin](#bitcoin), [§ Zcash](#zcash)
- **The EVM and Monero wallets moved to 0.2.x** in the same PR. EVM signing now goes through the new
  keyless `signer_manager_module`, which the Bitcoin wallet shares; `keystore_module` 0.2.1 also holds
  Bitcoin wallets. `beacon_api_module` 0.2.0 joined the EVM stack: added in
  [#139](https://github.com/logos-co/logos-modules-release/pull/139) (merged 2026-11-27), first
  published 2026-11-28.
  See [stacks/evm-wallet.md](stacks/evm-wallet.md) and [stacks/key-custody.md](stacks/key-custody.md).
- **Mix:** `delivery_module` 0.4.0 was unpublished on 2026-11-04. The catalog's 0.3.3 is the same
  code. Chat 0.4.0 (2026-11-28) requires `delivery_module` 0.4.0 or later, so **the latest Chat will
  not load from the default catalog** (what Package Manager does on install is unverified), and it
  still does not opt into mix. [§ Mix](#mix)
- **RFP-003:** M2, the ZEC↔LEZ leg, was accepted on 2026-11-24. Gateway's swap desks are at 0.4.1
  (BTC, ZEC and now XMR against LEZ) in a catalog that moved to `gateway-fm`. [§ Bitcoin](#bitcoin)
- **LEZ:** `lez_core` 0.8.0 (LEZ v0.4.1) was merged into logos-modules-release on 2026-11-30
  ([#144](https://github.com/logos-co/logos-modules-release/pull/144)) but not yet published; the index
  still tops out at 0.5.1, and the Token/DEX/Oracle vs. LEZ wallet split stands. [§ Token](#token-lez-program)

## Summary

| Roadmap item | Status in 0.3.2 catalog | Where the work lives | Evidence |
|---|---|---|---|
| Chat, Delivery, LEZ, LEZ Indexer, Blockchain, Storage (modules) | Shipped. **Chat 0.4.0 will not load from the default catalog**: it needs a `delivery_module` the catalog no longer has (the older Chat 0.3.0 works) | `chat_module` 0.4.0, `delivery_module` 0.3.3, `lez_core` 0.5.1 + `logos_execution_zone` 1.0.0, `lez_indexer_module` 1.2.1, `blockchain_module` 0.4.0, `storage_module` 3.0.2 (bundled; the catalog has 3.1.0-rc1) | Catalog index 2026-11-30. [§ Mix](#mix) |
| RLN Membership | Shipped. Proof validation is still off | `liblogos_rln_module` 0.12.0, `liblogos_lez_rln_module` 5.1.0 | [§ RLN Membership](#rln-membership) |
| Service Discovery | **Partial**: inside `libp2p_module`, opt-in, not a standalone package | [logos-libp2p-module](https://github.com/logos-co/logos-libp2p-module), [logos-delivery-module](https://github.com/logos-co/logos-delivery-module) | [§ Service Discovery](#service-discovery) |
| Mix | **Partial**: `delivery_module` 0.3.3 (the code of the unpublished 0.4.0) ships mix routing and its presets mount mix, but Chat does not opt in. The standalone mix-node module is in no catalog | [logos-delivery-module](https://github.com/logos-co/logos-delivery-module), [logos-libp2p-mix-rln](https://github.com/logos-co/logos-libp2p-mix-rln) | [§ Mix](#mix) |
| Wallet: Ethereum | Shipped as its own app and stack, all 0.2.x since 2026-11-28 | `eth_wallet_ui`, `eth_wallet_backend`, plus 22 other packages: RPC, verified proxy and `beacon_api_module`, assets, fees, tx sender, token lists, Uniswap, and the signing layer (`keystore_module` 0.2.1, `signer_manager_module` 0.2.1, signer and keys apps, Keycard) | Catalog. [stacks/evm-wallet.md](stacks/evm-wallet.md) |
| Wallet: Monero | Shipped as its own app and stack | `monero_wallet_ui`, `monero_wallet_backend`, `monero_wallet_core_module`, `monero_wallet_cli`, `monero_node_module`, `monerod_module`, `monerod_ui` (all 0.2.0) | Catalog. [stacks/monero-wallet.md](stacks/monero-wallet.md) |
| Wallet: **Bitcoin** | **Shipped** 2026-11-28 as its own app and stack. Signs through the shared signer manager (keystore or Keycard). A BTC↔LEZ *swap* app is still only in a third-party catalog | `bitcoin_wallet_ui`, `bitcoin_wallet_backend`, `bitcoin_wallet_core_module`, `bitcoin_wallet_cli`, `bitcoin_node_module`, `bitcoind_ui` (all 0.2.0), `bitcoind_module` 0.2.1; [gateway-fm/lez-atomic-swaps](https://github.com/gateway-fm/lez-atomic-swaps) (RFP-003) | Catalog. [stacks/bitcoin-wallet.md](stacks/bitcoin-wallet.md), [§ Bitcoin](#bitcoin) |
| Wallet: **Zcash** | **Shipped** 2026-11-28 as its own app and stack. Keeps its own sealed keys | `zcash_wallet_ui`, `zcash_wallet_backend`, `zcash_wallet_core_module`, `zcash_wallet_cli`, `zcash_node_module`, `zebrad_module`, `zebrad_ui` (all 0.2.0) | Catalog. [stacks/zcash-wallet.md](stacks/zcash-wallet.md), [§ Zcash](#zcash) |
| One "Wallet" module/app covering all four chains | **Absent.** ETH, BTC, XMR and ZEC are four separate apps and stacks. ETH and BTC share the signer manager, the keys app and the signer app; BTC, XMR and ZEC share `tor_module` | — | Release notes list "Monero wallet" and "EVM wallets" separately. [stacks/key-custody.md](stacks/key-custody.md) |
| LEZ program: Token | **Shipped, for the legacy LEZ line**: `token_module` 0.1.0, `token_ui` 0.1.0. They need the legacy `lez_core`, which `lez_wallet_ui` 1.2.2 rules out. The programs are recorded only on the legacy testnet | lez-programs `lez-v0.2.x` (`543563a`), via [logos-token-module](https://github.com/logos-blockchain/logos-token-module) and [logos-token-ui-module](https://github.com/logos-blockchain/logos-token-ui-module) | [§ Token](#token-lez-program) |
| LEZ program: DEX / App: DEX | Shipped, for the legacy LEZ line | `amm_module` 0.3.0, `amm_ui` 0.3.0 ("Logos DEX App"), with the same legacy `lez_core` pin as Token | Catalog. [§ Token](#token-lez-program) |
| LEZ program: Oracle | **Module shipped, no app**: `oracle_module` 0.1.0, legacy LEZ line. RFP-019 M1, which asks for that module, is not accepted | lez-programs `twap_oracle`, via [logos-twap-oracle-module](https://github.com/logos-blockchain/logos-twap-oracle-module); [logos_oracle_network](https://github.com/logos-co/logos_oracle_network) | [§ Oracle](#oracle) |
| Apps: Blockchain Dashboard, LEZ Wallet, LEZ Explorer, Chat, Storage | Shipped (Chat's latest will not load; see the first row) | `blockchain_ui` 0.3.5, `lez_wallet_ui` 1.2.2, `lez_explorer_ui` 1.2.3, `chat_ui` 0.4.0, `storage_ui` 3.1.0-rc1 | Catalog. Release notes say Chat uses mix through Delivery; the source does not show that ([§ Mix](#mix)) |

## Bitcoin

**Shipped** in the default catalog on 2026-11-28, through
[logos-modules-release#141](https://github.com/logos-co/logos-modules-release/pull/141) (`89362e3`).
How the stack works, who holds keys and what is ungated: [stacks/bitcoin-wallet.md](stacks/bitcoin-wallet.md)
and [stacks/key-custody.md](stacks/key-custody.md). What the release does and does not include:

- **Wallet stack, in the catalog:** `bitcoin_wallet_core_module`, `bitcoin_wallet_backend`,
  `bitcoin_wallet_cli`, `bitcoin_wallet_ui`, `bitcoin_node_module`, `bitcoind_ui` (0.2.0) and
  `bitcoind_module` (0.2.1), each with no earlier catalog version, for all four platforms including
  windows-x86_64.
  - The core is a watch-only wallet that
    [holds no keys](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/README.md#L3-L7)
    and signs through `signer_manager_module`, on
    [`bdk_wallet` 3.2.1, `bdk_electrum` 0.24.1, `bdk_kyoto` 0.19.0 (vendored, patched) and `bdk_bitcoind_rpc` 0.22.1](https://github.com/logos-co/logos-bitcoin-wallet-core-module/blob/e80fa5e2b29a91320627333ed7e563a08f442f10/rust-lib/Cargo.toml#L17-L24).
    Networks are mainnet (the default), testnet4, signet and regtest.
  - `bitcoin_node_module` holds the sources per network (Kyoto peers, Electrum servers, a Bitcoin Core
    node in Logos or over RPC) and routes servers through Tor, by default the `tor_module` that comes
    with Logos, failing closed; under the default "Use Tor for" setting (`identifying`), Kyoto's
    headers and filters come directly from clearnet peers. Its
    [README](https://github.com/logos-co/logos-bitcoin-node-module/blob/680bda0/README.md#kyotos-peers)
    says the peer lists are compiled in, covered by the package's signature rather than signed
    themselves (the catalog's index entry for 0.2.0 carries no signature), and still "provisional".
  - `bitcoind_module` runs Bitcoin Core in-process. By default it syncs directly and broadcasts the
    node's own transactions over Tor, provided Tor's SOCKS port is up when it starts; otherwise it
    broadcasts the ordinary way.
- **Signer stack, in the catalog:** `signer_manager_module` 0.2.1 (keyless: shows each request in the
  signer app and has the account's signer sign), `keycard_module`, `keycard_shell_module` and
  `keycard_ui` 0.2.0. `keystore_module` 0.2.1 now holds Bitcoin wallets as well as EVM accounts
  (`import_bitcoin`, `account_descriptors`). All in [stacks/evm-wallet.md](stacks/evm-wallet.md).
- **Still in no catalog** (default, dev or release set), none tagged: the air-gapped QR signer
  ([`logos-qr-signer-module`](https://github.com/logos-co/logos-qr-signer-module), `logos-qr-signer-ui`,
  `logos-qr-scanner-module`), `logos-keycard-shell-ui`, [`logos-account-kit`](https://github.com/logos-co/logos-account-kit)
  and [`logos-signer-interface`](https://github.com/logos-co/logos-signer-interface). The other Bitcoin
  repos (`logos-bitcoin-core-nix`, `-peer-list`, `-privacy-tests`, `-windows-tests`) are build inputs
  and test harnesses, not packages.
- **[gateway-fm/lez-atomic-swaps](https://github.com/gateway-fm/lez-atomic-swaps)** is the RFP-003
  grantee Gateway's repo ([RFP](https://github.com/logos-co/rfp/blob/master/RFPs/RFP-003-atomic-swaps.md);
  proposal [rfp#112](https://github.com/logos-co/rfp/issues/112), accepted 2026-07-10). It does native
  swaps against LEZ with Taproot/MuSig2 adaptor signatures.
  - The latest release is [v0.4.1](https://github.com/gateway-fm/lez-atomic-swaps/releases/tag/v0.4.1)
    (2026-11-27), which adds XMR/LEZ next to BTC/LEZ and ZEC/LEZ.
  - Its swap desks are published only in a third-party catalog, now
    [gateway-fm/logos-modules-release-base](https://github.com/gateway-fm/logos-modules-release-base)
    ([#106](https://github.com/gateway-fm/lez-atomic-swaps/issues/106), closed 2026-11-11; the old
    `mandrigin` repo redirects there). The desks are at 0.4.1 and pin their own builds of `lez_core`,
    `chat_module` and `delivery_module`, not the default catalog's.
  - [#115](https://github.com/gateway-fm/lez-atomic-swaps/issues/115) (closed 2026-11-16): the swap
    services run as Logos modules since v0.3.0, but Bitcoin Core and Zebra still run outside Basecamp.
    Adopting the catalog's node modules is tracked in
    [#129](https://github.com/gateway-fm/lez-atomic-swaps/issues/129) (bitcoind) and
    [#128](https://github.com/gateway-fm/lez-atomic-swaps/issues/128) (zebrad), both open.
    [#107](https://github.com/gateway-fm/lez-atomic-swaps/issues/107) (LEZ 0.4 port) is open.
- **Milestones** (tracker [ecosystem#182](https://github.com/logos-co/ecosystem/issues/182), whose
  last update is still 15 October):
  - M1 ([rfp#121](https://github.com/logos-co/rfp/issues/121)): ["M1 is clear for payment"](https://github.com/logos-co/rfp/issues/121#issuecomment-6080097469) (2026-10-09).
  - M2, ZEC leg ([rfp#122](https://github.com/logos-co/rfp/issues/122)): ["M2 is accepted at v0.3.6"](https://github.com/logos-co/rfp/issues/122#issuecomment-7136329275) (2026-11-24). See [§ Zcash](#zcash).
  - M3 BTC leg ([rfp#123](https://github.com/logos-co/rfp/issues/123)): accepted at v0.2.6 on 2026-10-09.
    A [2026-11-23 note](https://github.com/logos-co/rfp/issues/123#issuecomment-7094284690) says an
    escrow bug affects BTC swaps under that program; the acceptance stands.
  - M4 ([rfp#124](https://github.com/logos-co/rfp/issues/124)): submitted at v0.4.1 on 2026-11-26.
    M5 ([rfp#125](https://github.com/logos-co/rfp/issues/125)): the reviewer added ZEC secret-handling
    scope on 2026-11-19.
  - M6 GUIs ([rfp#126](https://github.com/logos-co/rfp/issues/126)) and M7 audit
    ([rfp#127](https://github.com/logos-co/rfp/issues/127)): no change since the last check.
    [logos-blockchain#3643](https://github.com/logos-blockchain/logos-blockchain/issues/3643) (the local
    chain freezing) is still open.
- **Related:**
  - [ecosystem#206](https://github.com/logos-co/ecosystem/issues/206) "[RFP] Wrapped Bitcoin": still a
    one-line placeholder.
  - Draft maker-operator L-Prizes [lambda-prize#165](https://github.com/logos-co/lambda-prize/pull/165)
    and [#166](https://github.com/logos-co/lambda-prize/pull/166) are open; changes were requested on
    both on 2026-10-16, and #165 got review comments on 2026-11-30. LP-0018 BTC-LEZ swap
    ([lambda-prize#28](https://github.com/logos-co/lambda-prize/pull/28)): closed unmerged 2026-08-05.
  - [logos-co/atomic-swaps-poc](https://github.com/logos-co/atomic-swaps-poc): ETH↔LEZ only.
  - [ecosystem#254](https://github.com/logos-co/ecosystem/issues/254) (docs planning, which listed a
    "Bitcoin wallet module developer doc") was closed on 2026-11-24. No such doc was found in logos-docs.
  - [ecosystem#258](https://github.com/logos-co/ecosystem/issues/258) "Blockchain Wallet API" (open)
    is the Logos Blockchain (L1) wallet, not Bitcoin.
  - Adjacent: [corpetty/muster](https://github.com/corpetty/muster) (personal repo), a multisig
    coordination client. Its wallet layer has a Bitcoin Core adapter. It is in neither the default
    nor the dev catalog; it keeps its own (`catalog/index.json`).

## Zcash

**Shipped** in the default catalog on 2026-11-28, through the same
[logos-modules-release#141](https://github.com/logos-co/logos-modules-release/pull/141). How the stack
works: [stacks/zcash-wallet.md](stacks/zcash-wallet.md).

- **Wallet stack, in the catalog:** `zcash_wallet_core_module`, `zcash_wallet_backend`,
  `zcash_wallet_cli`, `zcash_wallet_ui`, `zcash_node_module` (the lightwalletd servers a wallet talks
  to), `zebrad_module` and `zebrad_ui`, all 0.2.0 with no earlier catalog version, for all four
  platforms including windows-x86_64. `logos-zebra-nix` is a build input, not a package.
  - The core is a light client on librustzcash's NU7 crates
    ([`zcash_client_backend` `=0.25.0`](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/75d8218d3d7778992bcd54eae42cef0961f55b98/rust-lib/Cargo.toml#L14-L29)).
    Unlike Bitcoin it does **not** use the signer manager or the keystore: it keeps its own recovery
    phrase and database key, sealed under the wallet password, and the password reaches it as a plain
    argument, as on Monero ([stacks/key-custody.md](stacks/key-custody.md)).
  - Lookups, sends and health checks go over Tor: by default the `tor_module` that comes with Logos,
    over IPC, or the user's own `socks5h` proxy. Under the default "Use Tor for" setting
    (`identifying`), block downloads and tip polls go direct. A route that needs a proxy when none is
    set is refused.
  - `zebrad_module` runs Zebra in-process and serves the wallet a lightwalletd service.
- **RFP-003 M2, the ZEC↔LEZ leg** ([rfp#122](https://github.com/logos-co/rfp/issues/122)): submitted
  on 2026-11-12 and ["accepted at v0.3.6"](https://github.com/logos-co/rfp/issues/122#issuecomment-7136329275)
  on 2026-11-24; the issue is still open. Scope: BIP-199 HTLCs on transparent `t1…` addresses;
  shielded swaps (Sapling/Orchard) are out of scope, see
  [appendix/zcash-atomic-swap-primitives.md](https://github.com/logos-co/rfp/blob/master/appendix/zcash-atomic-swap-primitives.md).
  The swap stack still runs its own Zebra outside Basecamp
  ([gateway-fm#128](https://github.com/gateway-fm/lez-atomic-swaps/issues/128)).

## Service Discovery

**Partial.** Shipped inside `libp2p_module` 1.1.0 (catalog pin `49f7743`), not as a separate package,
and off by default.

- `libp2p_module` has `mountServiceDiscovery`, [default `false`](https://github.com/logos-co/logos-libp2p-module/blob/49f77430fbe6cc8dbb8eee2361670d7396565e5b/src/config.h#L45),
  and `disco*` methods, added in logos-libp2p-module #40 (2026-04-27) and #53 (2026-06-16).
- `delivery_module` 0.3.3 lists `libp2p_module` as an [`optional_dependency`](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/metadata.json#L15).
  It installs the libp2p discovery plugin [only when the node asks for one](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.cpp#L810-L842)
  ([parsing of `externalServiceDiscovery`](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/discovery_config.h#L99-L140)).
  Wired in `ba4c5a7` (#97, 2026-09-27), building on [logos-delivery#4178](https://github.com/logos-messaging/logos-delivery/pull/4178).
- Both presets list "Kademlia discovery" as on in
  [networks.md](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/networks.md#L34-L38),
  which is Delivery's internal discovery, not the plugin. `libp2p_module` has
  [no build for Windows](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/flake.nix#L162).
- [logos-delivery-module#157](https://github.com/logos-co/logos-delivery-module/issues/157) (open,
  last comment 2026-10-07) proposes using the plugin in `logos.dev`.
- The v0.4 [discovery page](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/anoncomms/roadmap/testnet_v0.4/discovery_v0.4.md)
  starts with [anoncomms-pm#89](https://github.com/logos-co/anoncomms-pm/issues/89) "Simplify the
  service discovery module API" (open, no comments). The v0.4 release notes list Service Discovery as a
  Delivery plugin.
- [logos-libp2p-module v1.1.1](https://github.com/logos-co/logos-libp2p-module/releases/tag/v1.1.1)
  (2026-10-06, adds `kadWaitBootstrap`) is still its latest release. It reached the **dev** catalog on
  2026-11-27, not the default one. Also open:
  [logos-libp2p-module#113](https://github.com/logos-co/logos-libp2p-module/issues/113) (publish
  caller-provided records) and [logos-docs#561](https://github.com/logos-co/logos-docs/issues/561), a
  "run a Delivery node with service discovery" journey. #135 (merged 2026-11-26) stops a node
  publishing its own record when discovery is mounted.

## Mix

**Partial.** `delivery_module` 0.3.3 ships mix routing, and both network presets mount mix, but
Chat's sends do not use it. The newest Chat will not load from the default catalog at all.

- **0.4.0 is gone; 0.3.3 is the same code.** `delivery_module` 0.4.0 (2026-10-14) shipped
  [logos-delivery-module#148](https://github.com/logos-co/logos-delivery-module/pull/148), which
  reapplies mix routing with a shared RLN backend, and
  [#160](https://github.com/logos-co/logos-delivery-module/pull/160). 0.3.3 (2026-10-26) is that code
  under a lower version for the `logos.test` fleet
  ([logos-modules-release#118](https://github.com/logos-co/logos-modules-release/pull/118)): its pinned
  commit [`1d995bd`](https://github.com/logos-co/logos-delivery-module/commit/1d995bda3128e13f21ed17e0f925f4c04d2bd117)
  is 0.4.0's `1e1fb56` plus a `metadata.json` version change. 0.4.0 was unpublished from the default
  catalog on 2026-11-04 with the "Unpublish module / version" workflow
  ([run](https://github.com/logos-co/logos-modules-release/actions/runs/41908271628), which deleted the
  release and tag; there is no PR). 0.4.0 is still in the dev catalog.
- 0.3.3 has [`getLocalMixPeerRecord` and `addMixPeer`](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L297-L298),
  so a host can connect its node to standalone mix intermediates, and documents `anonymityLevel` in
  `createNode` ([contract](modules/delivery_module/delivery_module.lidl)).
- Mix routing is "on" for `logos.dev` and `logos.test` in
  [networks.md](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/docs/pages/networks.md#L34-L38)
  and in [`networks_config.nim`](https://github.com/logos-messaging/logos-delivery/blob/37b4b800acf18c7069c0de7beb61a8b91f274d10/logos_delivery/waku/factory/networks_config.nim#L89)
  ([L127](https://github.com/logos-messaging/logos-delivery/blob/37b4b800acf18c7069c0de7beb61a8b91f274d10/logos_delivery/waku/factory/networks_config.nim#L127)),
  at `37b4b80`, the logos-delivery revision the module locks. That revision includes
  [logos-delivery#4282](https://github.com/logos-messaging/logos-delivery/pull/4282), which is now in
  logos-delivery's v0.40.0 (2026-11-13) and v0.41.0 (2026-11-27) releases.
- **Chat 0.4.0 will not load from the default catalog.** `chat_module` 0.4.0 and `chat_ui` 0.4.0
  (2026-11-28) declare `delivery_module >=0.4.0` in the index, and the newest `delivery_module` there is
  0.3.3. liblogos's dependency gate refuses to load a module whose installed dependency is outside its
  declared range ([guides/compatibility.md](guides/compatibility.md), rule 7); what Package Manager
  does when asked to install them (refuse, or install and fail to load) is unverified. Chat 0.3.0
  (`delivery_module >=0.3.0`) still works. Forcing Chat 0.4.0 onto 0.3.3 would not work
  either: it is built against a newer Delivery whose `send` and events carry a message hash. Upstream
  Delivery's next line (`v0.4.0-rc.5`) needs an RLN package the default catalog doesn't have. Also,
  `delivery_module` 0.3.3 has no windows-x86_64 build, so the default catalog offers no messaging on
  Windows. **Inferred from the index, the source and the gate's rules, not tested in Basecamp.**
  Details: [stacks/messaging.md](stacks/messaging.md).
- **The release notes say "Chat uses RLN and mix through Delivery"; the source does not show it.**
  `chat_module` 0.4.0 creates its node with only
  [`mode`, `preset` and a log level](https://github.com/logos-co/logos-chat-module/blob/2d1bb98a1876b614df6601fe6182e83b0da943da/rust-lib/src/actions.rs#L393-L396)
  (an environment variable can supply a whole config instead). It sets no `anonymityLevel`, whose
  default is `None`, and only a higher level
  [routes sends through mix](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/delivery_module_plugin.h#L86-L90).
  The mix send processor is added only for
  [`Preferred` or `Required`](https://github.com/logos-messaging/logos-delivery/blob/37b4b800acf18c7069c0de7beb61a8b91f274d10/logos_delivery/messaging/delivery_service/send_service/send_service.nim#L117-L129).
  So Chat's sends take the plain path. Chat's `main` (`1e47ddc`, 2026-11-30) sets no level either.
  Chat's use of RLN was not checked.
- The release notes' "Mix module: Enables running mix middle nodes" is
  [logos-co/logos-libp2p-mix-rln](https://github.com/logos-co/logos-libp2p-mix-rln)
  (`libp2p_mix_rln_module` 0.1.0, last commit still `9ebf684`, 2026-10-12). It is in neither the default
  nor the dev catalog and has no releases or tags, so it must be built from source.
  [logos-modules-release#74](https://github.com/logos-co/logos-modules-release/pull/74), which would add
  it, is still an open draft.
- v0.4: [anoncomms-pm#91](https://github.com/logos-co/anoncomms-pm/issues/91) (open) plans one Logos
  Mix module that acts as intermediate, entry or exit node; see the
  [v0.4 mix page](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/anoncomms/roadmap/testnet_v0.4/mix_v0.4.md).
  The v0.4 release notes list a combined Mix and Delivery module.

## RLN Membership

**Shipped** as `liblogos_rln_module` 0.12.0 and `liblogos_lez_rln_module` 5.1.0, with validation off.

- [logos-modules-release#115](https://github.com/logos-co/logos-modules-release/pull/115) bumped them
  for LEZ v0.3.1, and both were published on 2026-10-14, built from logos-rln-modules `d9f8b3d`.
  `liblogos_lez_rln_module` 5.1.0 adds `check_registry`, which tells a caller whether a registry is
  deployed on the chain it is using. Its
  [`networks.json`](https://github.com/logos-co/logos-rln-modules/blob/d9f8b3d5ff93f6fd6fb363f5689098c07e81ac47/logos-lez-rln-module/rust-lib/networks.json#L21-L25)
  points the `logos.test` registry at deployment `testnet-v03-z3` on `testnet.lez.logos.co`.
- The release notes say "RLN proof validation: Activation is planned approximately two weeks after
  release" ([v03-release.md](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/testnets/v03-release.md),
  dated 2026-09-29). As of 2026-11-30, 62 days on, it is still off: the `logos.test` preset has
  `.enableValidation = false` in `delivery_module` 0.3.3
  ([`rln_presets.cpp`](https://github.com/logos-co/logos-delivery-module/blob/1d995bda3128e13f21ed17e0f925f4c04d2bd117/src/rln_presets.cpp#L57))
  and on `master` at [`7e38054`](https://github.com/logos-co/logos-delivery-module/blob/7e380543e7d491719ca9f2c329290dd7c22eb13e/src/rln_presets.cpp#L68)
  (2026-11-30). The networks page agrees. `master` has also turned RLN off for `logos.dev` and targets
  LEZ v0.4 registries.
- **Next generation, dev catalog only:** new repos `logos-rln-module`, `logos-rln-lez-module` and
  `logos-membership-allocation-{module,client-module,crates}` (created 2026-11-20). The dev catalog has
  `rln_module`, `rln_lez_module` and `membership_allocation_client_module`; the default catalog has none
  of them.
- v0.4: [anoncomms-pm#95](https://github.com/logos-co/anoncomms-pm/issues/95) (a standalone
  membership allocation service module) and [#96](https://github.com/logos-co/anoncomms-pm/issues/96)
  (on-chain memberships and accounting compatible with Logos zones and LEZ), both open, in the
  [v0.4 RLN page](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/anoncomms/roadmap/testnet_v0.4/rln_v0.4.md).

## Token (LEZ program)

**Shipped, for the legacy LEZ line.** `token_module` 0.1.0 and `token_ui` 0.1.0 were published on
2026-10-30. They target the legacy v0.2.4 testnet, not the reset v0.3 one, and their `lez_core`
requirement clashes with the LEZ wallet's.

- **Packaging.** [`logos-token-module`](https://github.com/logos-blockchain/logos-token-module) and
  [`logos-token-ui-module`](https://github.com/logos-blockchain/logos-token-ui-module) are thin
  wrappers. Each [`flake.nix`](https://github.com/logos-blockchain/logos-token-module/blob/2afe8a796a67b1a5ce807851b3f74660114e1ee2/flake.nix#L19)
  re-exports lez-programs at `543563a`, the merge of lez-programs#476 on branch `lez-v0.2.x`
  (2026-10-29). [logos-modules-release#126](https://github.com/logos-co/logos-modules-release/pull/126)
  released them together with the DEX and Oracle wrappers. The module's API (16 methods: reads,
  fungible and non-fungible creation, transfer, mint, burn, authorities) is on its
  [card](modules/token_module/README.md).
- **The LEZ split.**
  - [`token_module`](https://github.com/logos-blockchain/logos-token-module/blob/2afe8a796a67b1a5ce807851b3f74660114e1ee2/metadata.json#L9),
    [`token_ui`](https://github.com/logos-blockchain/logos-token-ui-module/blob/255f0cac9e530dc0e1587f83a4a2d57185b5f5eb/metadata.json#L11),
    [`oracle_module`](https://github.com/logos-blockchain/logos-twap-oracle-module/blob/a964dc4d32780adec3e6fa63ee549f151d3871b2/metadata.json#L9-L11)
    and [`amm_module`](https://github.com/logos-blockchain/logos-amm-module/blob/0efc26a6012e86f252c1b99a4964aac4a96d96c9/metadata.json#L11)
    (and `amm_ui`) declare `lez_core` version `"0.4.3"`, which allows only that version.
  - `lez_core` 0.4.3 (published 2026-10-16) builds LEZ at
    [`80a648a`](https://github.com/logos-blockchain/logos-execution-zone-module/blob/e02937cc9248dabc684c3b1d7daaa8431be27bff/flake.nix#L8-L9),
    the head of LEZ's `release/lez-legacy` branch and 12 commits past
    [v0.2.4-lez-legacy](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.2.4-lez-legacy)
    (2026-10-13). `lez_core` 0.5.1 builds
    [LEZ v0.3.1](https://github.com/logos-blockchain/logos-execution-zone-module/blob/51a6fee385eedfdc65ba71f01447c5411a54bdf7/flake.nix#L14-L15).
  - [`lez_wallet_ui` 1.2.2](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/486379ec41ea0bd4e59cf3c82632429b0fed393b/metadata.json#L12)
    declares `lez_core` `>=0.5.1`, and the RLN modules moved to LEZ v0.3.1 ([§ RLN Membership](#rln-membership)).
    The catalog offers `lez_core` 0.4.0 to 0.5.1, latest 0.5.1.
  - liblogos's [dependency gate](https://github.com/logos-co/logos-liblogos/blob/00f19ef8e2ffd54e2cf97616a960cd19232ad4ba/src/logos_core/dependency_gate.h#L8-L24)
    refuses to load a module whose installed dependency is outside its declared range
    ([guides/compatibility.md](guides/compatibility.md), rule 7). With one `lez_core` installed,
    either the Token, DEX and Oracle group or the LEZ wallet should then be refused. **This is
    inferred from the gate's rules, not tested in Basecamp.**
  - **Coming:** [logos-modules-release#144](https://github.com/logos-co/logos-modules-release/pull/144)
    (merged 2026-11-30) bumps `lez_core` to 0.8.0 for LEZ v0.4.1, but no `lez_core` 0.8.0 package was
    published by the time of this check. LEZ itself released
    [v0.4.0](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0) (2026-11-27)
    and [v0.4.1](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.1)
    (2026-11-30). A separate catalog,
    [`logos-blockchain/blockchain-modules-release`](https://github.com/logos-blockchain/blockchain-modules-release),
    offers `lez_core` 0.7.1 and `lez_wallet_ui` 1.3.0; it is not Basecamp's default.
- **Testnets.** [lez-programs#423](https://github.com/logos-blockchain/lez-programs/pull/423) (merged
  2026-10-19) says `testnet.lez.logos.co` now runs LEZ v0.3.0, so the v0.2.4 programs were redeployed
  to `testnet-legacy.lez.logos.co`. DEPLOYMENTS.md, unchanged on `main` since `61aa2d1` (2026-10-15),
  lists `token`, `amm`, `twap_oracle` and `token_mint_authority` only under "Testnet legacy (v0.2.4)".
  No deployment on the reset testnet is recorded.
  - The RFP-019 review on 2026-10-19 ([rfp#215](https://github.com/logos-co/rfp/issues/215#issuecomment-6262951133))
    found nothing from DEPLOYMENTS.md live on the legacy testnet that day. Whether the programs are
    live there now is **unverified**: this check did not query the chain.
- **`main` is a separate line.** lez-programs `main` builds against LEZ v0.2.5-rc2
  ([#385](https://github.com/logos-blockchain/lez-programs/pull/385)).
  [#478](https://github.com/logos-blockchain/lez-programs/pull/478), which ports the packaging fixes to
  `main`, merged on 2026-11-19; its module metadata there now declares `lez_core` `"0.4.2"` exactly.
- `stablecoin_module` (now 0.2.0 on lez-programs `main`) is still in no catalog.

## Oracle

**Module shipped, no app.** `oracle_module` 0.1.0 (2026-10-30) wraps the `twap_oracle` program from
lez-programs `lez-v0.2.x` @ `543563a`, through
[`logos-twap-oracle-module`](https://github.com/logos-blockchain/logos-twap-oracle-module) (created
2026-10-21). Like Token, it needs the legacy `lez_core` 0.4.3 and targets the legacy testnet
([§ Token](#token-lez-program)).

- It exposes [nine methods](https://github.com/logos-blockchain/lez-programs/blob/543563af88b5638e308a981106fd821690227011/modules/oracle/src/oracle_module_impl.h#L22-L57):
  program and feed lookups, creating the tick, observation and price accounts, `updateCurrentTick`,
  `recordTick` and `publishPrice`. The price-feed dashboard app that RFP-019 asks for does not exist.
- **RFP-019 M1** ([rfp#215](https://github.com/logos-co/rfp/issues/215), "LEZ testnet v0.2.4 target")
  is open and not accepted. Its second deliverable is a "Logos module wrapping the program".
  - The [2026-10-19 review](https://github.com/logos-co/rfp/issues/215#issuecomment-6262951133)
    requested changes, including M1-019-06: no Logos module wrapped the oracle.
  - A [2026-10-23 re-review](https://github.com/logos-co/rfp/issues/215#issuecomment-6361006305),
    against a local v0.2.5-rc2 chain, found M1-019-01 to -04 fixed. It still listed the module as
    partial, along with M1-019-05 (permissionless recording) and -07 (no decimals field).
  - On [2026-11-04](https://github.com/logos-co/rfp/issues/215#issuecomment-6629925757) the team
    replied that the module is implemented for the legacy testnet on `lez-v0.2.x`, the branch
    `oracle_module` 0.1.0 is built from, and argued that -05 and -07 are by design. As of 2026-11-30 no
    reviewer has answered. **Whether `oracle_module` 0.1.0 meets the deliverable is therefore not settled.**
  - lez-programs tracks the module's remaining work in
    [#436](https://github.com/logos-blockchain/lez-programs/issues/436) to
    [#444](https://github.com/logos-blockchain/lez-programs/issues/444) and further oracle fixes in
    [#481](https://github.com/logos-blockchain/lez-programs/issues/481) to
    [#484](https://github.com/logos-blockchain/lez-programs/issues/484); all are still open.
- RFP-019 M2 ([rfp#216](https://github.com/logos-co/rfp/issues/216), "LEZ testnet v0.4 target") is
  open with no comments. Tracker: [ecosystem#188](https://github.com/logos-co/ecosystem/issues/188)
  (no comments).
- [RFP-019](https://github.com/logos-co/rfp/blob/master/RFPs/RFP-019-twap-oracle.md) (TWAP) and
  [RFP-020](https://github.com/logos-co/rfp/blob/master/RFPs/RFP-020-redstone-oracle-adaptor.md)
  (RedStone) are still `status: closed` to proposals. RFP-020: M0
  ([rfp#146](https://github.com/logos-co/rfp/issues/146)) closed 2026-10-09; M1
  ([#147](https://github.com/logos-co/rfp/issues/147)) and M2 ([#148](https://github.com/logos-co/rfp/issues/148))
  were closed as completed on 2026-11-25 with no comment; M3 to M5
  ([#149](https://github.com/logos-co/rfp/issues/149) to [#151](https://github.com/logos-co/rfp/issues/151))
  are open.
- The AnonComms [Logos Oracle Network](https://github.com/logos-co/logos_oracle_network) still has no
  Logos module. In [logos_oracle_network#8](https://github.com/logos-co/logos_oracle_network/issues/8)
  "Few blockers on being a module" (open), the maintainers agreed on 2026-10-23 to wait for the next
  version of Logos modules rather than build on the current one.
- The v0.4 [oracle page](https://github.com/logos-co/roadmap/blob/865e76235ae22fc810859c896dbdef83dc354d78/content/anoncomms/roadmap/testnet_v0.4/oracle_v0.4.md)
  tracks [anoncomms-pm#92](https://github.com/logos-co/anoncomms-pm/issues/92) to
  [#94](https://github.com/logos-co/anoncomms-pm/issues/94) in
  [milestone 29](https://github.com/logos-co/anoncomms-pm/milestone/29), due 2026-11-23. The due date
  passed with all three open; each now links its implementation PRs. The v0.4 release notes list
  multi-source oracle prices.

## How this was checked

Every "none found" above comes from these searches. The 2026-11-30 re-run covers 2026-11-04 to 2026-11-30:

- **Orgs:** logos-co (298 repos), logos-blockchain (42), logos-storage (120), vacp2p (53), status-im
  (855) and logos-messaging (94), as `gh repo list` returns them: 1,462 in all, up from 1,442.
  New since 2026-11-04 and relevant here: the next-generation RLN and membership-allocation repos.
- **`gh search repos`:** bitcoin and zcash in logos-co and logos-blockchain. The hits are the same 11
  Bitcoin and 8 Zcash `logos-co` repos as on 2026-11-04; logos-blockchain has none.
- **`gh search code`:** bitcoin and zcash `filename:metadata.json` in logos-co and logos-blockchain
  (the same hits); `stablecoin_module` in logos-co (no hits).
- **Third-party catalogs:** `gh search code` for `logos-repo.json` found 28 files in 27 repos. This
  pass read 23 indexes, plus Gateway's catalog, which code search does not index yet. The only Bitcoin,
  Zcash or Monero packages outside the default catalog are Gateway's swap packages. `vpavlin`'s
  `keycard` (a smartcard-login package) and a third-party `keystore_signer` are not the signer stack.
  None lists an oracle package.
- **Also read:** the default and dev catalog indexes (2026-11-30), `release-set.json` at `6f19129`,
  logos-modules-release PRs #139, #141 and #144 and its Actions history, lez-programs `main`
  (DEPLOYMENTS.md and module metadata), LEZ releases (latest v0.4.1), the Basecamp releases (latest
  0.3.2; pre-release 0.4.0-rc.3), and the roadmap's v0.3 and v0.4 pages.
- **Code claims:** source reads for the catalog packages use the commits the registry pins (see each
  module's card); for repos without releases, links are permalinks at the commit `HEAD` pointed to on
  the day of the check. All issue and PR states, comments and milestones cited here were re-read on
  2026-11-30.
- **Roadmap revision read:** `logos-co/roadmap` branch `v5` (`865e762`).

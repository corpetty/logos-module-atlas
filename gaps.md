# Roadmap vs. what ships in Basecamp 0.4.2

Checked **2026-12-02**, brought up to Basecamp 0.4.1 on 2026-12-04, to Basecamp 0.4.2 on 2026-12-11 and to the catalog of 2026-12-19 on 2026-12-19. This compares the v0.4 testnet scope in
[`logos-co/roadmap` `content/testnets/v04.md`](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md)
(branch `v5` @ `20128da`; the page last changed in `473b8be`, 2026-11-12) with Basecamp 0.4.2 (`12e3506`,
[release](https://github.com/logos-co/logos-basecamp/releases/tag/0.4.2) published 2026-12-11, a week after 0.4.1): its 8 bundled modules
(`app_manager_ui`, `capability_module`, `intents_module`, `modules_state`, `package_downloader`, `package_manager`,
`package_manager_ui`, `storage_module`) and the 77 packages in
[`logos-co/logos-modules-release`](https://github.com/logos-co/logos-modules-release)
([index](https://github.com/logos-co/logos-modules-release/releases/download/index/index.json), 2026-12-19T10:20Z),
84 modules in all. The [v0.4 release notes](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04-release.md)
(`3ab0b12`, 2026-11-16, written before the release) and the per-track
[v0.4 deliverable pages](https://github.com/logos-co/roadmap/tree/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/testnet_v0.4)
are cited where they say more. The [dev catalog](https://github.com/logos-co/logos-modules-dev) (16 packages,
index 2026-12-02T12:37Z) has no Bitcoin, Zcash, mix or sequencer entry, and
[`logos-release-set`](https://github.com/logos-co/logos-release-set) (`0c317a2`) now holds only `CHANGE-ME`
version placeholders.

**Since the last check (2026-11-04):**

- **Basecamp 0.4.0 shipped** (rc.1 on 2026-11-05). App backends run as core modules, packages carry a
  publisher trust check, onboarding picks the download source, and `intents_module` is bundled. In-app
  Basecamp updates and the slow-unload prompt are not in it. [§ Basecamp](#basecamp-improvements)
- **Bitcoin, Zcash, the signer manager, Keycard and Tor joined the catalog** on 2026-11-28
  ([logos-modules-release#141](https://github.com/logos-co/logos-modules-release/pull/141)), 20 packages,
  with the EVM and Monero stacks moved to 0.2.x. [§ Bitcoin](#bitcoin), [§ Zcash](#zcash), [§ Signer](#signer-keystore-and-keycard)
- **Basecamp 0.4.1 (2026-12-04) revoked the Logos signing key, which had leaked.** The catalog's nine signed
  versions now count as failed signatures. The same day the DEX and token were re-released unchanged and
  unsigned (`amm_module`/`amm_ui` 0.3.1, `token_module`/`token_ui` 0.1.1), so they install again.
  `oracle_module` 0.1.0 can't be newly installed until it is re-released too. 0.4.1 also limits QML apps to
  allowlisted Qt modules. [§ Basecamp](#basecamp-improvements)
- **Signed releases resumed on 2026-12-08**, with the new key: `blockchain_ui` 0.4.2 and
  `membership_allocation_module` 0.1.0, then on 2026-12-10 `delivery_module`, `chat_module`, `chat_ui`
  and `delivery_demo` 0.4.1 and `openmetrics_ui` 0.1.1, on 2026-12-11 30 more, on 2026-12-14
  38, on 2026-12-15 five, on 2026-12-17 four and on 2026-12-18 13. Up to 2026-12-14 most were the same
  code under a new number. Everything else published from 2026-11-23 until then is unsigned, because releases fell back to
  GitHub Actions while Jenkins was down ([logos-modules-release#136](https://github.com/logos-co/logos-modules-release/pull/136)).
  [§ Basecamp](#basecamp-improvements)
- **Basecamp 0.4.2 (2026-12-11) installs a package under a Logos name only if Logos signed it**, and
  every dependency it pulls in. On 2026-12-11 that left 15 of the 75 packages. The catalog finished
  re-releasing its packages, signed, on 2026-12-14 ([#167](https://github.com/logos-co/logos-modules-release/pull/167)–[#170](https://github.com/logos-co/logos-modules-release/pull/170)), so
  by a reading of the index **74 of the 77 install on 0.4.2 now**. The three left out are unsigned
  (`liblogos_rln_module`, `liblogos_lez_rln_module`, `logos_execution_zone`) and nothing depends on them.
  [§ Basecamp](#basecamp-improvements)
- **23 of the catalog's 26 apps now run their backend as a core module**, and since 2026-12-17 every
  catalog app that asks or answers an intent does it through `intents_module`: the Blockchain app 0.4.4
  and the LEZ App 1.5.0 moved last. Only the archived LEZ explorer still asks, for Basecamp's own
  `basecamp.apps.launch`, on the QML path. [§ Basecamp](#basecamp-improvements)
- **The LEZ explorer is now part of the LEZ App** (2026-12-17): `lez_wallet_ui` 1.5.0 is named "LEZ App"
  and has an Explorer tab, and `lez_explorer_ui` 1.4.3 is its last release, archived.
  [§ Other v0.4 pages](#other-v04-deliverable-pages)
- **The RLN membership allocator joined the catalog** on 2026-12-08, so anyone can run one.
  [§ RLN](#rln-membership-allocation)
- **Chat now sends through Mix by default**, when the node holds a Mix membership. RLN proof validation
  is still off, 64 days after the v0.3 notes planned it for about two weeks out. [§ Mix](#mix), [§ RLN](#rln-membership-allocation)
- **LEZ v0.4.1** ships through `lez_core` 0.8.0: actors, private fees, atomic deposits, and the
  sequencer inside the module. The LEZ split is now `lez_core` 0.4.3 (Token, DEX, Oracle) against
  >=0.8.0 (wallet, explorer). [§ LEZ](#lez), [§ Token, DEX and Oracle](#token-dex-and-oracle-legacy-lez-line)
- **Eras** ship in node 0.4.0. The testnet's first era boundary is 2026-12-07T15:10Z. [§ Eras](#eras)
- **RFP-003:** M2 (ZEC) was accepted on 2026-11-24 and M4 (XMR) submitted on 2026-11-26. The swap
  desks still need Delivery ~0.2.0, so they cannot share an install with the catalog's Chat 0.4.1.
  [§ Atomic swaps](#atomic-swaps-rfp-003)

## Summary

| Roadmap item | Status in 0.4.0 | Where the work lives | Evidence |
|---|---|---|---|
| C3A Core PoC | **Partial**: a Nim PoC runs beside the current Core, outside Basecamp and every catalog. The specs are a draft, and the module ports live in personal forks | [logos-core-nim](https://github.com/logos-co/logos-core-nim), [logosd-nim](https://github.com/logos-co/logosd-nim), [logos-sdk-nim](https://github.com/logos-co/logos-sdk-nim), [logos-sdk-common](https://github.com/logos-co/logos-sdk-common), [logos-node-nim](https://github.com/logos-co/logos-node-nim) | [§ C3A](#c3a-core-poc) |
| Bitcoin Wallet and Node (`bitcoind`) | **Shipped** in the catalog, not bundled | `bitcoin_wallet_core_module` 0.2.2, `bitcoin_wallet_backend` 0.2.1, `bitcoin_wallet_ui` 0.2.1, `bitcoin_wallet_cli` 0.2.1, `bitcoin_node_module` 0.2.1, `bitcoind_module` 0.2.2, `bitcoind_ui` 0.2.1 | [§ Bitcoin](#bitcoin), [stacks/bitcoin-wallet.md](stacks/bitcoin-wallet.md) |
| Zcash Wallet and Node (`zebrad`) | **Shipped** in the catalog, not bundled, with a second node, Zakura, since 2026-12-18 | `zcash_wallet_core_module` 0.2.2, `zcash_wallet_backend` 0.2.2, `zcash_wallet_ui` 0.2.2, `zcash_wallet_cli` 0.2.2, `zcash_node_module` 0.2.2, `zebrad_module` 0.2.2, `zebrad_ui` 0.2.2, `zakurad_module` 0.1.0, `zakurad_ui` 0.1.0 | [§ Zcash](#zcash), [stacks/zcash-wallet.md](stacks/zcash-wallet.md) |
| Revamped Signer, unified Keystore, Keycard | **Shipped** for Ethereum and Bitcoin. Zcash and Monero keep their own keys, which the item does not ask for | `signer_manager_module` 0.2.2, `keystore_module` 0.2.2, `evm_signer_ui` 0.2.2, `keycard_module` 0.2.1, `keycard_shell_module` 0.2.1, `keycard_ui` 0.2.1 | [§ Signer](#signer-keystore-and-keycard), [stacks/key-custody.md](stacks/key-custody.md) |
| Basecamp: UI backends as core modules | **Shipped**. A QML-only builder path with a deprecation warning was **not found** | logos-basecamp, logos-module-builder | [§ Basecamp](#basecamp-improvements) |
| Basecamp: run apps standalone | **Shipped** as `--module`, a developer mode | logos-basecamp | [§ Basecamp](#basecamp-improvements) |
| Basecamp: download source chosen at onboarding, shown while downloading | **Shipped** | logos-basecamp #525, #509 | [§ Basecamp](#basecamp-improvements) |
| Basecamp: package signature checks, trusted keys | **Shipped, and enforced for Logos's names since 0.4.2**: a package under a name in Logos's catalogue installs only if Logos's current key signed it. 74 of the 77 latest releases are signed, so 74 packages install on 0.4.2 today; on 0.4.1 unsigned packages install after a warning, and the key behind the older signatures is revoked | `package_manager` 1.0.0 and basecamp-installer-common `b0b7c42`, bundled | [§ Basecamp](#basecamp-improvements) |
| Basecamp: in-app Basecamp updates | **Absent** | [logos-basecamp#319](https://github.com/logos-co/logos-basecamp/issues/319), [#523](https://github.com/logos-co/logos-basecamp/pull/523), both open | [§ Basecamp](#basecamp-improvements) |
| Basecamp: prompt to kill modules slow to unload | **Absent**. A UI plugin gets a 10 s grace and is then torn down without a prompt | logos-basecamp #532 | [§ Basecamp](#basecamp-improvements) |
| Blockchain: eras | **Shipped** in node 0.4.0 | `blockchain_module` 0.4.4, `blockchain_ui` 0.4.4 | [§ Eras](#eras) |
| LEZ: actors, private fees, atomic deposits | **Shipped** in LEZ v0.4.1. Deposits start on the base layer, through `blockchain_module` | `lez_core` 0.8.1, `lez_wallet_ui` 1.5.0, `blockchain_ui` 0.4.4 | [§ LEZ](#lez) |
| LEZ sequencer as a Core module | **Shipped inside `lez_core`**, not as its own package. Whether the public testnet's sequencers run this way is **unverified** | `lez_core` 0.8.1, `lez_wallet_ui` 1.5.0 (Explorer tab) | [§ LEZ](#lez) |
| Delivery: Messaging API GA | **Mostly shipped**: `send` returns the hash and fails fast; no Store backfill; GA and the tech-debt target closed. The target architecture is still open, and the module locks an untagged logos-delivery commit, not a release | `delivery_module` 0.4.2 | [§ Delivery](#delivery-ga) |
| Chat: self-healing groups, fork tools | **Partial**: SDS and fork detection are in libchat, but `chat_module` drops the sync events and never asks to re-add. No Ordering Policy | `chat_module` 0.4.1, `chat_ui` 0.4.1 | [§ Chat](#chat-self-healing-groups) |
| RLN membership allocation service | **Partial**: the client, the allocator (since 2026-12-08) and a separate Mix registry ship. Whether an allocator serves the testnet is unverified. Proof validation is still off | `rln_module` 0.20.3, `rln_lez_module` 6.3.2, `membership_allocation_client_module` 0.3.5, `membership_allocation_module` 0.1.3 | [§ RLN](#rln-membership-allocation) |
| Mix and Delivery as one module | **Partial**: Mix runs inside `delivery_module` and Chat uses it by default. Key rotation is on only for `logos.dev`. Cover traffic is absent (moved to v0.5) | `delivery_module` 0.4.2 | [§ Mix](#mix) |
| Service Discovery as a Delivery plugin | **Partial**: on by default since `delivery_module` 0.4.2, except on Windows. The simplified API is only on libp2p-module `master` | `libp2p_module` 1.1.2 (optional for Delivery), `delivery_module` 0.4.2 | [§ Service Discovery](#service-discovery) |
| De-MLS hardening, Oracle network, Zerokit | De-MLS: **shipped** in Chat's libchat. Oracle network: **in its repo, no module**. Zerokit: **released, in no shipped module** | `chat_module` 0.4.1 | [§ Other AnonComms](#other-anoncomms-items) |
| Storage: naming service | **Shipped** | `storage_module` 3.1.1 bundled, 3.2.0 in the catalog | [§ Storage](#storage) |
| Storage: Service Discovery for Mix and DHT-proxy pools | **Shipped**, used only with Mix on, which is off by default | `storage_module` 3.1.1 bundled, 3.2.0 in the catalog | [§ Storage](#storage) |
| Storage: faster downloads over Mix | **Unverified**: code changed, no measurement published | `storage_module` 3.1.1 bundled, 3.2.0 in the catalog | [§ Storage](#storage) |
| Not on the v0.4 page: LEZ programs Token, DEX, Oracle | **Shipped, for the legacy LEZ line only**. They exclude the current LEZ wallet (they need `lez_core` 0.4.3, which was re-published signed on 2026-12-14) | `token_module` 0.1.2, `token_ui` 0.1.2, `amm_module` 0.3.2, `amm_ui` 0.3.2, `oracle_module` 0.1.1; v0.4 port open as [lez-programs#494](https://github.com/logos-blockchain/lez-programs/pull/494) | [§ Token, DEX and Oracle](#token-dex-and-oracle-legacy-lez-line) |
| Not on the v0.4 page: atomic swaps (RFP-003) | **Not in the default catalog.** BTC, ZEC and XMR legs exist in Gateway's own catalog | [gateway-fm/lez-atomic-swaps](https://github.com/gateway-fm/lez-atomic-swaps) | [§ Atomic swaps](#atomic-swaps-rfp-003) |

## C3A Core PoC

**Partial.** A proof of concept of the new Core exists and runs beside the current one, as the
[scope page](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L8-L10)
asks. It is not in Basecamp 0.4.0 or any catalog, and two of the three
[deliverables](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/testnet_v0.4/core-c3a_v0.4.md#L9-L14)
are not met as written.

- **The PoC, in Nim:** [`logos-core-nim`](https://github.com/logos-co/logos-core-nim) (created 2026-11-11;
  runtime, module loader, capability authority, module host, package manager), with
  [`logosd-nim`](https://github.com/logos-co/logosd-nim) (the `logosd` daemon and `logosctl`),
  [`logos-sdk-nim`](https://github.com/logos-co/logos-sdk-nim) and
  [`logos-sdk-common`](https://github.com/logos-co/logos-sdk-common) (CBOR, CDDL, commitments). They
  have tags (logos-core-nim v0.3.0 to v0.5.0, all 2026-12-01 to 2026-12-02) but no GitHub releases.
- **"Finalized specs": not met.** logos-core-nim's
  [SPEC-STATUS.md](https://github.com/logos-co/logos-core-nim/blob/64e127a02a6b8c50bfa47b71db91af0dde038990/docs/SPEC-STATUS.md#L3)
  builds against logos-lips `draft/logos-core-module-specs` at `6cac8335`, and lists spec items still
  without an answer.
- **"Blockchain, Delivery, Storage migrated": done outside the official repos.**
  [`logos-node-nim`](https://github.com/logos-co/logos-node-nim) v0.4.1 (`3933501`, 2026-12-01)
  [runs seven Testnet v0.4 modules under one `logosd`](https://github.com/logos-co/logos-node-nim/blob/39335015838720344ecde1b9f670004dea7ae701/README.md#L3-L5),
  each in its own host process: storage, both RLN modules, the membership allocation client, delivery,
  blockchain and openmetrics. Every one is built from a `logos-core-module` branch of a personal fork
  (`dlipicar/…`), not from the module's own repo
  ([flake.nix](https://github.com/logos-co/logos-node-nim/blob/39335015838720344ecde1b9f670004dea7ae701/flake.nix#L33-L76)).
- The track page says the two Cores [cannot load each other's modules](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/core-c3a.md#L12).
  So nothing in the catalog runs on the PoC, and nothing in the PoC runs in Basecamp.

## Bitcoin

**Shipped.** Seven packages entered the default catalog on 2026-11-28
([logos-modules-release#141](https://github.com/logos-co/logos-modules-release/pull/141), merge `89362e3`).
They are the first catalog release of each repo, and all four variants are built, Windows included.
None is bundled. Design, keys, sources and Tor routing are in
[stacks/bitcoin-wallet.md](stacks/bitcoin-wallet.md); this section keeps only what affects the roadmap
item.

- The wallet core is watch-only and depends on `signer_manager_module` ~0.2.0. Keys are in
  `keystore_module` or a Keycard ([§ Signer](#signer-keystore-and-keycard)).
- `bitcoind_module` 0.2.2 runs Bitcoin Core 31.3 in-process
  ([logos-bitcoind-module#8](https://github.com/logos-co/logos-bitcoind-module/pull/8); 0.2.2, `b791c5b`, only changes the version).
- Networks: [mainnet, testnet4 and signet](https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L9),
  plus regtest for test harnesses.
- **The peer lists rely on a package signature that is missing.** The node module's README
  [says the compiled-in peer lists are not signed](https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L209-L220)
  because "Jenkins signs the package, which covers them". It still calls them "provisional". No
  Bitcoin package in the 2026-12-02 index carries a `signature`
  ([logos-modules-release#136](https://github.com/logos-co/logos-modules-release/pull/136)), so at
  present nothing covers them.
- [logos-bitcoind-module#5](https://github.com/logos-co/logos-bitcoind-module/issues/5) (after an
  unclean exit the node won't start) is still open. #6 and #7, which restart a killed node and move a
  damaged chain aside, are in 0.2.1. Whether they close #5's case is **unverified**.
- Uncatalogued neighbours: `logos-qr-signer-module`, `logos-qr-signer-ui` and `logos-qr-scanner-module`
  (metadata 0.2.0, no tags), `logos-keycard-shell-ui` (0.1.0, untouched since 2026-10-10),
  `logos-signer-interface` and `logos-account-kit`. The air-gapped QR signer is therefore not
  installable.
- Open follow-ups: [ecosystem#295](https://github.com/logos-co/ecosystem/issues/295) (Bitcoin wallet UX)
  and [ecosystem#281](https://github.com/logos-co/ecosystem/issues/281) (dogfooding the BTC, ZEC,
  signer, Tor and Monero stacks).
- [ecosystem#206](https://github.com/logos-co/ecosystem/issues/206) "[RFP] Wrapped Bitcoin" is
  unchanged since 2026-10-28.

## Zcash

**Shipped.** Seven packages, all 0.2.0, entered the catalog in the same PR on 2026-11-28, and all seven
are at 0.2.2 since 2026-12-18. The same day brought a second local node, Zakura: `zakurad_module` and
its app `zakurad_ui`, both 0.1.0. None is bundled. Details are in
[stacks/zcash-wallet.md](stacks/zcash-wallet.md).

- The wallet core is a librustzcash light client, ready for NU8 since 0.2.2 (mainnet block 3,685,000),
  that syncs over `tor_module`. It
  [holds its own keys](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L10)
  and does not use the signer manager. Its only dependency is `tor_module` ~0.2.0; `zebrad_module` and,
  since 0.2.2, `zakurad_module` are optional.
- `zebrad_module` runs Zebra in-process. 0.2.2 (`f3a086d`) moves from Zebra 7.1.0 to 8.0.0 and knows NU8;
  0.2.1 (`adc9bce`) was the code of 0.2.0 (`ab43ad3`). Gateway's swap devnet builds its Zcash node
  from `ab43ad3`, but not from the catalog package ([§ Atomic swaps](#atomic-swaps-rfp-003)).
- [ecosystem#254](https://github.com/logos-co/ecosystem/issues/254) (docs planning), which noted that
  the v0.3 release notes left out Zcash, was closed on 2026-11-24.

## Signer, Keystore and Keycard

**Shipped** for the two wallets the item names
([v04.md L16](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L16);
[signers page](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/testnet_v0.4/signers_v0.4.md#L9-L10):
"Unified Keystore for Ethereum and Bitcoin", "Keycard as signer device"). Who holds what, and how
approval works, is in [stacks/key-custody.md](stacks/key-custody.md).

- `signer_manager_module` 0.2.2 holds no keys and depends on `keystore_module` ~0.2.0. `tx_sender_module`,
  `eth_wallet_backend`, `evm_signer_ui` and `bitcoin_wallet_core_module` all depend on it.
- **The signer manager closed the last gap on 2026-12-14.** `signer_manager_module` 0.2.2
  ([`8ed1bd9`](https://github.com/logos-co/logos-signer-manager-module/commit/8ed1bd953ef41e16d28b247d8c9e673267d79412))
  names the Signer and Keys apps' backends as its default approver and custodian, which their releases
  for 0.4.2 need (`~0.2.2`). It was the one package of the stack still unsigned on 2026-12-11, so until
  then nothing that depends on it installed on 0.4.2. The stack's apps answer intents only through
  `intents_module`, and since 2026-12-14 so do the apps that ask them ([stacks/key-custody.md](stacks/key-custody.md)).
- `keystore_module` 0.2.2 holds EVM and Bitcoin keys. Its contract has `import_bitcoin`, `delete_bitcoin_account`
  and `database_key` ([keystore_module.lidl](modules/keystore_module/keystore_module.lidl)).
  [logos-evm-keystore-module#40](https://github.com/logos-co/logos-evm-keystore-module/pull/40) "Bitcoin
  removal" (2026-11-05) adds that Remove action for Bitcoin accounts. It does not take Bitcoin out.
- `keycard_module` (a Keycard in a reader) and `keycard_shell_module` (a Keycard Shell over USB), both
  0.2.1, are managed in `keycard_ui` 0.2.1.
- Not covered by the item, and still separate: Zcash and Monero hold their own keys, and LEZ keeps its
  wallet in `lez_core`.

## Basecamp improvements

The scope page lists five items
([v04.md L17-L22](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L17-L22));
the [Basecamp deliverables page](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/testnet_v0.4/basecamp_v0.4.md#L12-L25)
splits them further. Every logos-basecamp PR below is in `0.3.2...0.4.0` (79 commits).

- **UI backends as core modules: Shipped.** [logos-basecamp#529](https://github.com/logos-co/logos-basecamp/pull/529)
  (2026-10-28) runs an app's backend as its own core module, and
  [logos-module-builder#281](https://github.com/logos-co/logos-module-builder/pull/281) builds a
  `ui_qml` app's `.rep` backend that way (the manifest's `backend` key,
  [logos-package#49](https://github.com/logos-co/logos-package/pull/49)). The reference port is the
  Package Manager UI ([#530](https://github.com/logos-co/logos-basecamp/pull/530)); the release notes
  say the App Manager works the same way.
  - The deliverables page also asks for a QML-only UI path in the module builder with a deprecation
    warning on the old path. No such warning or PR was found. **Unverified.**
- **Standalone apps: Shipped, as a developer mode.** `--module <root>` makes Basecamp host exactly the
  apps passed to it ([README](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L152-L222);
  `cf16f9d`, [#506](https://github.com/logos-co/logos-basecamp/pull/506), [#528](https://github.com/logos-co/logos-basecamp/pull/528)).
  Whether this replaces the per-app standalone builds is **unverified**:
  [`logos-standalone-app`](https://github.com/logos-co/logos-standalone-app) still has open work.
- **Download source: Shipped.** Onboarding picks Logos Storage or GitHub
  ([#525](https://github.com/logos-co/logos-basecamp/pull/525)). The app list shows the source
  ([#509](https://github.com/logos-co/logos-basecamp/pull/509)).
- **Signature checks and trusted keys: Shipped in Basecamp, not yet usable.**
  - [#536](https://github.com/logos-co/logos-basecamp/pull/536) adds the trust flows,
    [#561](https://github.com/logos-co/logos-basecamp/pull/561) trusts a key only once it reads back,
    and [#533](https://github.com/logos-co/logos-basecamp/pull/533) refuses installed packages whose
    files changed after install.
  - The bundled `package_manager` exposes `verifyPackage`, `setSignaturePolicy`, `addTrustedKey`,
    `removeTrustedKey` and `listTrustedKeys` ([contract](modules/package_manager/package_manager.lidl)).
  - A new keyring [starts with the Logos key](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/PublisherKeyring.h#L15-L19).
  - **Nearly all of the catalog is signed now.** Of the 77 packages' latest versions, 74 carry a
    `signature`, all with the new key (four from 2026-12-10, 27 from 2026-12-11, 21 from 2026-12-14, five
    from 2026-12-15, four from 2026-12-17 and 13 from 2026-12-18). `lez_core` 0.4.3, which the DEX pins, was re-published signed on 2026-12-14
    under the same number. The three unsigned are `liblogos_rln_module`, `liblogos_lez_rln_module` and
    `logos_execution_zone`. [logos-modules-release#136](https://github.com/logos-co/logos-modules-release/pull/136) (merged
    2026-11-23) published unsigned through GitHub Actions while Jenkins was down; every release since
    2026-12-08 is signed.
  - **Basecamp 0.4.1 revoked the key behind the catalog's nine older signatures.** It leaked; `basecamp-installer-common`
    `2d471bf` lists a new Logos key and revokes the old one, and a package signed with a revoked key is
    refused unless already installed ([#615](https://github.com/logos-co/logos-basecamp/pull/615)). The catalog's `logos-repo.json` trusts only the
    new key since 2026-12-03, and the first packages signed with it came on 2026-12-08. The revocation blocked a fresh install of
    `oracle_module` until 0.1.1 (2026-12-14), while unsigned packages install after a warning. The DEX and token were re-released unsigned for exactly that reason
    ([lez-programs#500](https://github.com/logos-blockchain/lez-programs/pull/500)). Read from the source,
    **not run** ([stacks/platform.md](stacks/platform.md)).
  - **Basecamp 0.4.2 makes signing required for Logos's names** (released 2026-12-11). A package under the name of any package in Logos's catalogue, or of an app's
    `<name>_backend`, installs only if a Logos key signed it, unsigned releases in Logos's own catalogue
    included ([#643](https://github.com/logos-co/logos-basecamp/pull/643),
    [installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). The
    releases of 2026-12-10 to 2026-12-14 were re-releases for it. A signed package whose dependency is unsigned is
    refused too, so on 2026-12-11 only 15 of the 75 packages installed on 0.4.2, and 74 of 77 do since the
    releases of 2026-12-14 ([stacks/platform.md](stacks/platform.md)). On 2026-12-10 the catalog merged
    new versions of 63 packages for Jenkins to sign, all published by 2026-12-14
    ([logos-modules-release#167](https://github.com/logos-co/logos-modules-release/pull/167)–[#170](https://github.com/logos-co/logos-modules-release/pull/170)).
- **In-app Basecamp updates: Absent.** No update code is at `4ae39f3`.
  [logos-basecamp#319](https://github.com/logos-co/logos-basecamp/issues/319) (auto-update, open,
  updated 2026-12-01) and [#523](https://github.com/logos-co/logos-basecamp/pull/523) (an update
  button, open since 2026-10-25) carry it. The v0.4 release notes list in-app updates anyway
  ([L56](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04-release.md#L56)).
- **Prompt to kill modules slow to unload: Absent.**
  [#532](https://github.com/logos-co/logos-basecamp/pull/532) raised an in-process UI plugin's
  `aboutToUnload()` grace from 3 s to 10 s. When it runs out, Basecamp
  [tears the widget down anyway](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/UIPluginManager.cpp#L36-L48),
  with no prompt. The out-of-process host kills a module after its 12 s window.
- **Shipped but not on the scope page:** themes and a responsive layout
  ([#537](https://github.com/logos-co/logos-basecamp/pull/537), [#567](https://github.com/logos-co/logos-basecamp/pull/567)),
  a built-in Package Manager ([#564](https://github.com/logos-co/logos-basecamp/pull/564)), the App
  Manager as its own app ([#578](https://github.com/logos-co/logos-basecamp/pull/578)), and app-to-app
  intents with `intents_module` 0.1.0 bundled ([#573](https://github.com/logos-co/logos-basecamp/pull/573)).
  See [§ Other deliverable pages](#other-v04-deliverable-pages).

## Eras

**Shipped.** The catalog's `blockchain_module` 0.4.2 (2026-12-04) builds node 0.4.2 (`db43fdf`), whose
release notes do not describe its consensus and ledger changes. `blockchain_module` 0.4.0 built node 0.4.0
([flake.lock](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/flake.lock#L199),
`445493b`). [Node 0.4.0](https://github.com/logos-blockchain/logos-blockchain/releases/tag/0.4.0)
(2026-11-30) carries the era work:

- era support in every service ([#3774](https://github.com/logos-blockchain/logos-blockchain/pull/3774)) and multiple eras ([#3928](https://github.com/logos-blockchain/logos-blockchain/pull/3928));
- a fork digest in transactions ([#3954](https://github.com/logos-blockchain/logos-blockchain/pull/3954)) and era-boundary tests ([#4026](https://github.com/logos-blockchain/logos-blockchain/pull/4026));
- testnet era 1 at epoch 17 ([#4309](https://github.com/logos-blockchain/logos-blockchain/pull/4309)).

Notes:

- **The testnet hard-forks on 2026-12-07T15:10Z** (slot 5,100,000), and
  [nodes of releases 0.3.1 to 0.3.6 do not follow the chain past it](https://github.com/logos-blockchain/logos-blockchain/blob/445493b010c45601f4f38fb99e4b124f0668aa1c/nodes/node/binary/src/config/deployment/testnet/era/schedule/17.yaml#L1-L12).
  The catalog still offers older `blockchain_module` versions. Whether 0.3.7 follows the fork is **unverified**.
- The module's only era surface is `get_time_info`, which now returns `era_timings`
  ([header](https://github.com/logos-blockchain/logos-blockchain-module/blob/91967ec1ab9954e839fa539a7eb3dd9ad3fa3457/src/logos_blockchain_module.h#L214-L218)).
  `blockchain_ui` 0.4.2 shows it.

## LEZ

**Shipped.** `lez_core` 0.8.0 builds
[LEZ v0.4.1](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/flake.nix#L16-L19)
([release](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.1), 2026-11-30).
[logos-modules-release#144](https://github.com/logos-co/logos-modules-release/pull/144) says a 0.8.0
node does not interoperate with older LEZ networks.

- **Actors:** [LEZ#935](https://github.com/logos-blockchain/logos-execution-zone/pull/935). The
  `lez_core` send methods take `actor_state_program_account_ids_hex`.
- **Private fees and dry runs:** [LEZ#985](https://github.com/logos-blockchain/logos-execution-zone/pull/985)
  and [#1035](https://github.com/logos-blockchain/logos-execution-zone/pull/1035). `lez_core` has
  `get_fee_state`, and every send takes `fee_params_json` and `dry_run`
  ([header](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L84-L91)).
  `lez_wallet_ui` prices a send with a dry run, since 1.5.0 from its backend
  ([LEZWalletBackend.cpp](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/LEZWalletBackend.cpp#L696-L700)).
- **Atomic deposits:** [LEZ#994](https://github.com/logos-blockchain/logos-execution-zone/pull/994)
  mints a deposit in the block pinned to it, and falls back to finality if the pin's signatures miss.
  - `lez_core` has only `bridge_withdraw`, and LEZ v0.4.1's bridge program refuses withdrawals, so the LEZ
    App 1.5.0 [greys them out](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/qml/views/WithdrawPanel.qml#L34-L38)
    (read from the source, not run). A deposit starts in `blockchain_module` (`channel_deposit`),
    through `blockchain_ui`'s
    [deposit wizard](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/src/qml/views/ChannelDepositView.qml#L11-L15).
  - Its LEZ preset is channel [`0404…04`](https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/metadata.json#L30),
    while LEZ v0.4.1's `networks/testnet.json` says `0101…01`. Which one the live testnet uses is
    **unverified**.
- **Sequencer as a Core module: inside `lez_core`.**
  - It has `setup_sequencer`, `start_sequencer`, `stop_sequencer` and `sequencer_is_healthy`
    ([header](https://github.com/logos-blockchain/logos-execution-zone-module/blob/6f12c2528ac9c113fbc40853dcde10f4eb12dbb2/src/lez_core_module.h#L42-L52)),
    and the LEZ App's Explorer tab (1.5.0) [runs it as a follower](https://github.com/logos-blockchain/logos-execution-zone-wallet-ui/blob/1ec8b74cc7328f4ac2d012f21d59fea2a1fcd038/src/explorer/ExplorerService.cpp#L424-L448)
    to read the chain, as `lez_explorer_ui` did before it was archived.
  - [LEZ#1170](https://github.com/logos-blockchain/logos-execution-zone/pull/1170) (2026-11-30) adds a
    Docker image that runs it through `logosctl`, and reports a daemon segfault under investigation.
  - Open: [lez_core#80](https://github.com/logos-blockchain/logos-execution-zone-module/issues/80) (a
    follower can't start) and [#81](https://github.com/logos-blockchain/logos-execution-zone-module/issues/81)
    (promote a follower). No catalog has a separate sequencer package.
- The roadmap's own v0.4 blockchain pages still show these as not released
  ([index](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/blockchain/roadmap/index.md#L77-L84),
  last changed 2026-11-05).

## Delivery GA

**Mostly shipped** ([v04.md L41-L46](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L41-L46)).

- **What the catalog's 0.4.x is.** 0.4.2 (`c35b100`, 2026-12-14) moves to a newer logos-delivery and
  runs Kademlia on `libp2p_module` by default ([§ Service Discovery](#service-discovery)). 0.4.1
  (`087f04a`, 2026-12-10) was 0.4.0's code re-released so it could be signed. 0.4.0 is a new build under an old number.
  - The first 0.4.0 (`1e1fb56`) was withdrawn in October
    ([logos-modules-release#118](https://github.com/logos-co/logos-modules-release/pull/118)), and its
    release and tag were deleted on 2026-11-04.
  - [logos-modules-release#152](https://github.com/logos-co/logos-modules-release/pull/152) (merged
    2026-12-01) reused the tag for a build from `acfe102`. It now needs `rln_module`, not
    `liblogos_rln_module`. The 0.3.x line stays in the catalog.
  - 0.4.2 locks logos-delivery `7c44233`, an untagged `master` commit of 2026-12-11
    ([flake.nix](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/flake.nix#L14)). It contains v0.41.1, and v0.42.0-rc.0 (2026-12-15) is six
    commits past it. 0.4.0 and 0.4.1 locked `686d3b7` (2026-11-28), which had diverged from v0.41.0 and v0.41.1.
- **`send` returns the hash and fails fast: Shipped.**
  - The module [returns the `0x` hash and refuses a rate-limited send](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L166-L183)
    with an error, no event and no retry.
  - In the library, `send` returns `Result[WakuMessageHash, SendError]`
    ([send.nim](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/messaging/api/send.nim#L22-L24)),
    from [logos-delivery#4800](https://github.com/logos-messaging/logos-delivery/pull/4800) (2026-11-20).
  - The limit applies only when configured or when RLN is mounted
    ([rate_limit_manager.nim](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/messaging/rate_limit_manager/rate_limit_manager.nim#L178-L179)),
    which means `logos.test`, not `logos.dev`.
- **No Store backfill for new topics: Shipped.** A first subscribe
  [records a point 20 s before itself](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/messaging/delivery_service/recv_service/backfill.nim#L78-L91).
- **Monthly releases: Partial.** logos-delivery released v0.39.1 and v0.39.2 (October), v0.40.0
  (2026-11-13), v0.41.0 (2026-11-27) and v0.41.1 (2026-11-30), and v0.42.0-rc.0 on 2026-12-15. The
  module followed on 2026-12-01 and 2026-12-14, each time with a `master` commit, not a release.
- **GA, tech debt, Store Sync: closed in the PM repo.**
  - Messaging API GA: [pm#490](https://github.com/logos-messaging/pm/issues/490) closed 2026-11-23.
  - Tech debt: [pm#479](https://github.com/logos-messaging/pm/issues/479) closed 2026-11-18.
    [pm#505](https://github.com/logos-messaging/pm/issues/505) counts 188 of 207 baseline issues closed,
    100 of them as "not planned".
  - Store Sync: [pm#470](https://github.com/logos-messaging/pm/issues/470) closed 2026-11-23.
  - **Open:** "target architecture agreed", [pm#492](https://github.com/logos-messaging/pm/issues/492).

## Chat: self-healing groups

**Partial** ([v04.md L50-L51](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L50-L51)).
`chat_module` 0.4.1 locks libchat (`logos-messaging/logos-chat`) `25f062a`.

- **SDS is in libchat.** GroupV3
  [uses SDS for message ordering](https://github.com/logos-messaging/logos-chat/blob/25f062ab564a81684315aabdde09dd80be50bc0d/core/conversations/src/conversation/group_v3.rs#L1-L37).
  libchat also fetches what SDS reports missing, detects forks, and can re-add a forked member.
- **Recovery is not wired into the module.** libchat emits `Event::GroupSyncChanged` and offers
  `request_readd` ([event.rs](https://github.com/logos-messaging/logos-chat/blob/25f062ab564a81684315aabdde09dd80be50bc0d/crates/generic-chat/src/event.rs#L77-L90)).
  `chat_module` [drops those events](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/inbound.rs#L368-L408)
  and never calls `request_readd`.
- **Ordering Policy: absent.** No occurrence in libchat.
- **Diagnosis: partial.** `get_debug_data` reports the epoch, an `epoch_fingerprint` and each member's
  sync state ([chat_module.lidl](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/chat_module.lidl#L230-L236)),
  and `chat_ui` 0.4.1 shows it in a DevTools panel. A tool to measure reliability was not found (**unverified**).
- The PM epic [pm#482](https://github.com/logos-messaging/pm/issues/482) and its sub-issues for fork
  tools, recovery, SDS and Ordering Policy (#511 to #514) are all open.

## RLN membership allocation

**Partial**, and **proof validation is still off**
([v04.md L55-L56](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L55-L56)).

- **Validation.** The `logos.test` preset in `delivery_module` 0.4.1 still has
  [`.enableValidation = false`](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/rln_presets.cpp#L66-L68).
  The [v0.3 release notes](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v03-release.md)
  (2026-09-29) planned it for about two weeks after release. The v0.4 notes do not mention it.
- **Separate Mix registry: Shipped.** The same preset has its own
  [`mixRegistryId`](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/rln_presets.cpp#L73-L75).
  The registries take rates 100 to 600 for relay and 20 to 100 for Mix. `logos.dev` runs with RLN off.
- **Three new modules on the node's side** (all first published 2026-12-01 with Delivery 0.4.0; the
  versions below are of 2026-12-15):
  - `rln_module` 0.20.3: memberships, proofs and checks, on zerokit `rln` 3.0.0
    ([README](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/README.md)).
    To provision, it asks the network's allocators first and pays for itself otherwise, for at most four
    live memberships per registry since 0.20.3. Since 0.20.3 only `delivery_module` (or the host) may
    [`start` and `stop` it](https://github.com/logos-co/logos-rln-module/blob/8eea90c292f65417793c2db83f72ba3ec49724b9/rust-lib/src/lib.rs#L645-L652).
  - `rln_lez_module` 6.3.2: chain access, registration and the faucet, on LEZ v0.4.1. Its
    [registries](https://github.com/logos-co/logos-rln-lez-module/blob/6690cc604743ae0df5038a48c378556c43105d8d/rust-lib/networks.json#L1-L27)
    are `devnet-0.4-relay` and `devnet-0.4-mix` on `testnet.lez.logos.co`. 6.3.2 checks who calls
    `register_member` and `use_network`, and pays only from its own payer.
  - `membership_allocation_client_module` 0.3.5: **the client only.** It asks an allocator over its own
    libp2p node, with pluggable `auth_vector` providers
    ([README](https://github.com/logos-co/logos-membership-allocation-client-module/blob/a03a55c0cf3a23824f6b067ed16d500ea9711889/README.md)).
  - Read from the source, not run ([stacks/messaging.md](stacks/messaging.md)).
- **The allocator service: Shipped on 2026-12-08** as `membership_allocation_module` 0.1.0
  ([`677b965`](https://github.com/logos-co/logos-membership-allocation-module/tree/677b965f89172282db289536d63271d75c617f74),
  [logos-modules-release#156](https://github.com/logos-co/logos-modules-release/pull/156)), now 0.1.3. `serve` registers memberships for
  nodes that ask, with twelve built-in auth types, and pays from `rln_lez_module`'s wallet
  ([stacks/messaging.md](stacks/messaging.md#membership_allocation_module)). How to run one is written up in
  [logos-docs#659](https://github.com/logos-co/logos-docs/issues/659) (open). Whether a live allocator
  serves `logos.test`, so that a fresh install gets a membership, is **unverified**.
- [anoncomms-pm#95](https://github.com/logos-co/anoncomms-pm/issues/95) and
  [#96](https://github.com/logos-co/anoncomms-pm/issues/96) were closed on 2026-12-01; #96 is a spec.
- `liblogos_rln_module` 0.12.0 and `liblogos_lez_rln_module` 5.1.0 (LEZ v0.3.1) are still in the
  catalog, for the Delivery 0.3.x line.

## Mix

**Partial** ([v04.md L57-L59](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L57-L59)).
This reverses the last check: **Chat's sends now try Mix first.**

- **How Chat gets Mix.** `chat_module` 0.4.1 still sets only
  [`mode`, `preset` and a log level](https://github.com/logos-co/logos-chat-module/blob/164f51092824ae5a3b06a6496b199cbeae7a13d1/rust-lib/src/actions.rs#L385-L398),
  and its preset defaults to `logos.test`. The library now gives a node on a preset that runs Mix the
  level [`Preferred`](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/api/conf/modes.nim#L101-L107)
  when it sets none ([logos-delivery#4821](https://github.com/logos-messaging/logos-delivery/pull/4821)),
  and the module [mirrors that](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L660-L693).
  So a send tries Mix and falls back to the plain path.
- **Mix needs a second membership.** On `logos.test` a node sends through Mix only with
  [a membership on the Mix registry](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/docs/pages/networks.md#L43-L50)
  ([logos-delivery#4806](https://github.com/logos-messaging/logos-delivery/pull/4806)).
- The module's own header still calls `"None"` the
  [default](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.h#L101-L105),
  which is out of date.
- **One combined module: in design.** [logos-delivery-module#183](https://github.com/logos-co/logos-delivery-module/issues/183)
  (open) puts Mix inside `delivery_module`: Core mode is the intermediate and exit node, Edge sends.
  [anoncomms-pm#91](https://github.com/logos-co/anoncomms-pm/issues/91) is open.
- **Key rotation: in the library, on only for `logos.dev`.**
  [`mixKeyRotation`](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/api/conf/messaging_conf.nim#L106-L109)
  is set in the [`logos.dev` preset](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/waku/factory/networks_config.nim#L117-L132)
  but not in `logos.test`, the preset Chat uses.
- **Poisson cover traffic: Absent.** There is no cover-traffic code in the locked library.
  [anoncomms-pm#87](https://github.com/logos-co/anoncomms-pm/issues/87) moved to v0.5 on 2026-12-01.
  The v0.4 release notes list it anyway
  ([L43-L45](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04-release.md#L43-L45)).
- **Standalone mix node: not installable.** [`logos-libp2p-mix-rln`](https://github.com/logos-co/logos-libp2p-mix-rln)
  is still at `9ebf684` (2026-10-12) and in no catalog.
  [logos-modules-release#74](https://github.com/logos-co/logos-modules-release/pull/74) is a draft,
  unchanged since 2026-09-29.

## Service Discovery

**Partial** ([v04.md L60](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L60)).

- `libp2p_module` 1.1.2 (1.1.1 re-released to be signed) still has
  [`mountServiceDiscovery = false`](https://github.com/logos-co/logos-libp2p-module/blob/8c21539f6e4a1692f1f04abc483d0a0e61868d74/src/config.h#L45),
  and `delivery_module` 0.4.2 lists it only as an optional dependency.
- **The Delivery plugin is on by default since `delivery_module` 0.4.2** (2026-12-14), except on Windows.
  The library still defaults to off ([`DefaultPluginKadEnabled = false`](https://github.com/logos-messaging/logos-delivery/blob/7c442339141a5e8b4a058e440812bcec3806b55a/logos_delivery/waku/factory/conf_builder/external_discovery_conf_builder.nim#L9)),
  but the module [sets `plugin-kad-discovery` unless the config does](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/delivery_module_plugin.cpp#L855-L860),
  so Kademlia runs on `libp2p_module`. A node whose host doesn't load `libp2p_module` then
  [fails to start](https://github.com/logos-co/logos-delivery-module/blob/c35b100c7837d4ba4b4b324097fd28bbe70ac2ca/src/service_discovery_plugin.cpp#L28-L33) unless its config sets
  `plugin-kad-discovery` to false. Read from the source, not run. On Windows, and in 0.4.1, the presets use
  Delivery's in-process Kademlia discovery, which also carries Mix keys.
- **The simplified API is not released.** [anoncomms-pm#89](https://github.com/logos-co/anoncomms-pm/issues/89)
  closed on 2026-12-01, citing logos-libp2p-module #131 and #135. Both are only on `master` (metadata
  2.0.0). The latest release is v1.1.2 (2026-12-11), v1.1.1 under a new number so it could be signed.
- Still open: [logos-libp2p-module#113](https://github.com/logos-co/logos-libp2p-module/issues/113),
  [logos-delivery-module#157](https://github.com/logos-co/logos-delivery-module/issues/157) and
  [logos-docs#561](https://github.com/logos-co/logos-docs/issues/561).

## Other AnonComms items

- **De-MLS hardening: Shipped** in the libchat Chat locks (logos-chat #338 and #343).
  [anoncomms-pm#88](https://github.com/logos-co/anoncomms-pm/issues/88) closed on 2026-12-01.
- **Oracle network: in its repo, no module.** [logos_oracle_network](https://github.com/logos-co/logos_oracle_network)
  has multi-source prices ([#19](https://github.com/logos-co/logos_oracle_network/pull/19)) and a
  dispute window (#26). anoncomms-pm #92 to #94 closed on 2026-12-01. It has no releases and no Logos
  module; [logos_oracle_network#8](https://github.com/logos-co/logos_oracle_network/issues/8) is open.
- **Zerokit: released, unused.** [zerokit v3.1.0](https://github.com/vacp2p/zerokit/releases/tag/v3.1.0)
  (2026-11-11) adds Poseidon2. `delivery_module` bundles an older zerokit, and `rln_module` uses `rln`
  3.0.0, so no shipped module has Poseidon2. The static analysis of the circuits is **unverified**.

## Storage

**Partial.** `storage_module` 3.1.1, the copy Basecamp 0.4.2 bundles, builds logos-storage-nim v0.6.0
([v04.md L67-L69](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/testnets/v04.md#L67-L69)).

- **Naming service: Shipped.** `namePublish`, `nameStopPublishing`, `nameRefresh`, `nameResolve`
  and `nameResolveKey` ([header](https://github.com/logos-co/logos-storage-module/blob/4ec6b55e89a1156ba2b4cc92a8a3e41ae003f3f0/src/storage_module_plugin.h#L427-L451)).
- **The catalog's 3.2.0 (2026-12-15) breaks names across versions.** It builds v0.6.1, which hashes
  a name key differently ([logos-storage-nim#1615](https://github.com/logos-storage/logos-storage-nim/pull/1615)),
  so 3.1.1 and 3.2.0 nodes can't resolve each other's names, and the first start of 3.2.0 deletes the
  names 3.1.1 published, to be published again under new keys. It also adds `nameList` and changes
  `nameRefresh` to take a signed record ([stacks/storage.md](stacks/storage.md)). Read from the source, not run.
- **Service Discovery for Mix and DHT proxies: Shipped, with Mix on.** With `mix-enabled`, the node
  [finds Mix relays and proxies through service discovery](https://github.com/logos-co/logos-storage-module/blob/4ec6b55e89a1156ba2b4cc92a8a3e41ae003f3f0/src/storage_module_plugin.h#L92-L93).
  `mix-enabled` defaults to false.
- **Faster downloads over Mix: Unverified.** The transport changed (swarms, MixTransport DHT-proxy
  streams), but no measurement of the 20 % target is published.
  [storage-pm#33](https://github.com/logos-storage/logos-storage-pm/issues/33) to #35 are open.

## Token, DEX and Oracle (legacy LEZ line)

Not on the v0.4 page; carried from the last check. **Unchanged packages, wider split.**

- The catalog's `token_module` and `token_ui` 0.1.2, `amm_module` and `amm_ui` 0.3.2 and `oracle_module`
  0.1.1 are all built from lez-programs `lez-v0.2.x` @ `d0db0a2`, which is `543563a` plus version bumps
  in the five `metadata.json` files, released signed on 2026-12-11 (the DEX) and 2026-12-14
  ([#506](https://github.com/logos-blockchain/lez-programs/pull/506)). The unsigned re-releases of
  2026-12-04 ([#500](https://github.com/logos-blockchain/lez-programs/pull/500)) were built from
  `42deec6`, the same code. All declare `lez_core` `"0.4.3"` exactly. The LEZ App (`lez_wallet_ui` 1.5.0) and the archived `lez_explorer_ui` declare `>=0.8.0`. One install
  cannot satisfy both groups, so liblogos's dependency gate should refuse one of them
  ([guides/compatibility.md](guides/compatibility.md)). This is inferred from the gate's rules, not
  tested in Basecamp.
- `DEPLOYMENTS.md` still lists `token`, `amm`, `twap_oracle` and `token_mint_authority` only under
  ["Testnet legacy (v0.2.4)"](https://github.com/logos-blockchain/lez-programs/blob/d0db0a27bd5955343ae464af3f7e161391aaf32d/DEPLOYMENTS.md#L5-L21),
  and the LEZ wallet defaults to `testnet.lez.logos.co`. Live chain state was not queried.
- **The v0.4 port is open.** [lez-programs#494](https://github.com/logos-blockchain/lez-programs/pull/494)
  ("LEZ v0.4.x upgrade branch", updated 2026-12-01) ports token, NFT and `twap_oracle` to actors, with
  the module FFIs [not yet ported](https://github.com/logos-blockchain/lez-programs/blob/472ea4125ba0950c42c6db399942b960e977e3fd/Cargo.toml#L15-L22).
  [#478](https://github.com/logos-blockchain/lez-programs/pull/478) merged on 2026-11-19, so `main` now
  declares `lez_core` `"0.4.2"` exactly. No catalog PR since 2026-11-04 touches these packages.
  `stablecoin_module` is still in no catalog.
- **A related risk:** `accounts_ui` 0.4.1 declares `lez_core` with no range, so it gets 0.8.0, but it
  was built against the 0.5.1 client
  ([flake.nix](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/flake.nix#L10-L11)).
  It calls `send_generic_public_transaction` with
  [six arguments](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L334-L340).
  0.8.0's [takes eight](modules/lez_core/lez_core.lidl), adding `root_mention`, `fee_params_json` and
  `dry_run`. Its writes are likely to fail. This is inferred, not tested.
- **Oracle RFPs.**
  - RFP-019 M1 ([rfp#215](https://github.com/logos-co/rfp/issues/215)) is still unanswered since the
    team's 2026-11-04 reply. M2 ([rfp#216](https://github.com/logos-co/rfp/issues/216)) and
    lez-programs #436 to #444 and #481 to #484 are open with no comments.
  - RFP-020 moved: M1 ([rfp#147](https://github.com/logos-co/rfp/issues/147)) and M2
    ([#148](https://github.com/logos-co/rfp/issues/148)) were approved and closed on 2026-11-25. Its
    modules (`kanon_relayer`, `kanon_ui` 0.1.0 in [equilibriumco/kanon](https://github.com/equilibriumco/kanon),
    branch `m5-preview`) are in no catalog.

## Atomic swaps (RFP-003)

Not on the v0.4 page; carried from the last check. Grantee Gateway,
[gateway-fm/lez-atomic-swaps](https://github.com/gateway-fm/lez-atomic-swaps), tracker
[ecosystem#182](https://github.com/logos-co/ecosystem/issues/182).

- **Releases.** Nine versioned releases since v0.2.6, plus a build-inputs pre-release. The latest is
  [v0.4.1](https://github.com/gateway-fm/lez-atomic-swaps/releases/tag/v0.4.1) (2026-11-27, `2373e28`).
  - v0.3.0 to v0.3.6 (2026-11-12 to 2026-11-23) added the ZEC pair. v0.3.0 to v0.3.4 are marked
    "Do not use"; v0.3.3 fixed a ZEC flow where a Maker could claim LEZ without funding Zcash.
  - v0.4.0 (2026-11-26) added XMR, one direction only, and runs Zebra as `zebrad_module`.
- **The README still says** public-network operation, production key management and an independent
  audit [are in progress](https://github.com/gateway-fm/lez-atomic-swaps/blob/2373e28735b732d2183bb4ce2b494c95ff8d42a1/README.md#L41-L44).
  Only Monero Stagenet is a [public network](https://github.com/gateway-fm/lez-atomic-swaps/blob/2373e28735b732d2183bb4ce2b494c95ff8d42a1/README.md#L250-L257);
  LEZ is a v0.2.4 devnet.
- **Catalog.** `lez_atomic_swap_maker` and `lez_atomic_swap_taker` 0.4.1 are published only in
  [gateway-fm/logos-modules-release-base](https://github.com/gateway-fm/logos-modules-release-base)
  (9 packages, index 2026-12-02T12:33Z). The `mandrigin` repo was transferred there
  ([#106](https://github.com/gateway-fm/lez-atomic-swaps/issues/106) closed 2026-11-11).
- **The desks cannot share an install with the default catalog.** Their published manifests need
  `chat_module` 0.2.2-delivery.1 (Gateway's own build), `delivery_module` ~0.2.0 and `lez_core`
  0.4.1-sign.4. The default `chat_module` and `chat_ui` 0.4.1 need `delivery_module` >=0.4.0, and the LEZ
  wallet needs `lez_core` >=0.8.0. Gateway tested on Basecamp 0.3.2; whether the desks load in 0.4.0 is
  **unverified**.
- **They do not use the catalog's chain nodes.** Bitcoin is still Bitcoin Core regtest in Docker.
  [#115](https://github.com/gateway-fm/lez-atomic-swaps/issues/115) closed on 2026-11-16 with
  everything moved to modules except Bitcoin, and Gateway
  [explained on 2026-11-11](https://github.com/gateway-fm/lez-atomic-swaps/issues/115#issuecomment-6809052920)
  why `bitcoind_module` doesn't fit yet. The migration left the milestones in
  [#129](https://github.com/gateway-fm/lez-atomic-swaps/issues/129) (open). Zebra runs as
  `zebrad_module` built from `ab43ad3`, the code of the catalog's 0.2.0 and 0.2.1 (0.2.2 moved to Zebra
  8.0.0 on 2026-12-18), through a host desk `lez_zcash_node` that
  is in no catalog.
- **Milestones.**
  - M2, the ZEC leg ([rfp#122](https://github.com/logos-co/rfp/issues/122)), was
    [accepted at v0.3.6](https://github.com/logos-co/rfp/issues/122#issuecomment-7136329275) on 2026-11-24.
  - M4, the XMR leg ([rfp#124](https://github.com/logos-co/rfp/issues/124)), was
    [submitted at v0.4.1](https://github.com/logos-co/rfp/issues/124#issuecomment-7200127066) on
    2026-11-26, with no review yet.
  - M3 ([rfp#123](https://github.com/logos-co/rfp/issues/123)) has a 2026-11-23 note that an escrow
    fix (#185) also touches the accepted BTC escrow.
  - M1, M5, M6 and M7 (rfp#121, #125, #126, #127) are open.
  - The tracker has no comment after its status post (last edited 2026-10-15), which still calls M2 and
    M4 unsubmitted.
- **Independent QA:** [iftech/qa-audits#64](https://github.com/iftech/qa-audits/issues/64)
  (2026-11-27, at `5cea5f4`) finds the delivery "does not yet meet RFP-003 in full", with 29 problems,
  3 of them high.
- [gateway-fm#107](https://github.com/gateway-fm/lez-atomic-swaps/issues/107) (the LEZ 0.4 port) is open.
  [logos-blockchain#3643](https://github.com/logos-blockchain/logos-blockchain/issues/3643) is
  unchanged since 2026-10-15.
- **Maker L-Prizes.** [lambda-prize#165](https://github.com/logos-co/lambda-prize/pull/165) and
  [#166](https://github.com/logos-co/lambda-prize/pull/166) are open and were revised on 2026-12-01.
  The last check missed the change-request reviews both got on 2026-10-16.

## Other v0.4 deliverable pages

The per-track pages under `content/logoscore/roadmap/testnet_v0.4/` and `content/blockchain/roadmap/`
name work that `v04.md` does not.

- **Generic intents: Shipped.** `intents_module` 0.1.0 is bundled, with Basecamp as its presenter
  ([logos-basecamp#573](https://github.com/logos-co/logos-basecamp/pull/573)).
- **Default apps: Partial.** The Package Manager is built in, and the App Manager is its own app. The
  QML sandbox allowlist is still an open PR ([logos-basecamp#609](https://github.com/logos-co/logos-basecamp/pull/609)).
- **Design system, theming: Shipped** ([#537](https://github.com/logos-co/logos-basecamp/pull/537),
  [#567](https://github.com/logos-co/logos-basecamp/pull/567)).
- **Uplink referral app: Absent.** [logos-uplink-app](https://github.com/logos-co/logos-uplink-app)
  calls itself early development, with its backend not released
  ([README](https://github.com/logos-co/logos-uplink-app/blob/bb4d4e18f3db1142fd8135cd26333e0c657561be/README.md)).
  It is in no catalog.
- **"Merge Explorer into the LEZ app": Shipped on 2026-12-17.**
  [lez_v0.4.md](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/logoscore/roadmap/testnet_v0.4/lez_v0.4.md#L15-L16)
  asks for it. `lez_wallet_ui` 1.5.0 is now named "LEZ App" and has an Explorer tab, and
  `lez_explorer_ui` 1.4.3 is the last release of the standalone explorer, which only says it is archived
  and offers to open the LEZ App ([README](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/README.md#L3)).
- **EmPoWering analysis and the ASIC-resistant puzzle** are research items with no module surface;
  every box is unchecked ([blockchain_empowering.md](https://github.com/logos-co/roadmap/blob/20128da453d216b822ffc743854d8cc3a65de1af/content/blockchain/roadmap/blockchain_empowering.md#L78-L110)).
  Status **unverified**.

## How this was checked

Every "none found" and "absent" above comes from these searches. The 2026-12-02 run covers 2026-11-04
to 2026-12-02:

- **Orgs:** logos-co (306 repos), logos-blockchain (42), logos-storage (120), vacp2p (53), status-im
  (857) and logos-messaging (94), as `gh repo list` returns them: 1,472 in all, up from 1,442. 33
  were created since 2026-11-04. Names grepped for
  btc|bitcoin|zec|zcash|zebra|bdk|electrum|wallet|signer|keycard|swap|mix|discover|oracle|twap|token|stablecoin|tor|c3a|cddl|sequencer|era|qr|account.
  Relevant new repos: the C3A Nim repos, `logos-membership-allocation-module`, `logos-intents-module` and
  `logos-messaging/account-registry-lez`. No sequencer, referral-module or mix-module repo appeared.
- **`gh search repos`:** bitcoin, btc, zcash and zec in each org (logos-co 11/0/8/0, others 0). On
  all of GitHub, updated since 2026-11-04: "lez atomic swap" (2 hits), "logos bitcoin" (10),
  "logos zcash" (5) and "logos monero" (8). The only hits outside the logos-co stacks are Gateway and
  a new [Monero-Merchant](https://github.com/Monero-Merchant/logos-monero-merchant-module) module.
- **`gh search issues --include-prs`,** updated since 2026-11-04:
  - bitcoin, zcash and "atomic swap" in all six orgs (logos-co 92/40/19, logos-blockchain 2/0/0,
    the rest 0 or spam);
  - unload, self-update, auto-update, "in-app update" and ui_qml in logos-co;
  - "sequencer module" in logos-co and logos-blockchain;
  - backfill, "rate limit", "fail fast", "cover traffic", "tech debt", "membership allocation",
    allocator and "mix download" in the messaging and storage orgs.
  All issue and PR states, comments and labels cited here were re-read on 2026-12-02.
- **`gh search code`:** bitcoin and zcash `filename:metadata.json` in logos-co (10, 7) and
  logos-blockchain (0, 0).
- **Third-party catalogs:** `gh search code --filename logos-repo.json` found 29 files in 27 repos,
  pointing to 25 published indexes; 24 were read. Gateway's catalog is a fork that code search misses,
  so it was read directly. Its swap desks are the only Bitcoin, Zcash or XMR packages.
  - `Monero-Merchant` lists `monero_merchant` 0.4.0 on Delivery 0.3.3.
  - `atomic-swaps-poc` lists `swap` and `swap_ui` 0.5.0, ETH↔LEZ only.
  - No third-party catalog lists an oracle or LEZ-program package.
- **Also read:**
  - the default and dev catalog indexes, the release-set at `0c317a2`, and Basecamp `0.3.2...0.4.0`;
  - the 0.4.0 tree at `4ae39f3` (the self-update, unload and trust code);
  - logos-delivery, LEZ, logos-blockchain, logos-storage-module and zerokit release lists;
  - lez-programs on `lez-v0.2.x`, `main` and #494;
  - the roadmap's v0.4 scope, release-notes and deliverable pages.
- **Signatures:** the `signature` field of every version in the 2026-12-19 default index (107 versions
  carry one: nine from 2026-10-26 to 2026-11-01 with the revoked key, 98 with the new one, from
  2026-12-08 to 2026-12-18, `lez_core` 0.4.3's re-publication included). What installs on 0.4.2 applies the dependency ranges to the newest matching
  version of each package; it was not run.
- **Code claims:** catalog modules were read at the commits `registry.json` pins, never `HEAD`. For
  repos with no catalog pin, links are permalinks at the commit `HEAD` pointed to on 2026-12-02.
- **Roadmap revision read:** `logos-co/roadmap` branch `v5` (`20128da`).

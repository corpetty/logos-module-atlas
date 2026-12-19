# Compatibility: loading a third-party module next to the Basecamp 0.4.2 catalog

What has to line up for your module to build, load and be callable in **Logos Basecamp 0.4.2** (tag `0.4.2` = [`12e3506`][bc], published 2026-12-11) alongside the eight bundled modules and the 77 catalog packages. It also covers how to check what generation a module was built on, how to pin one, and how to install a local build for testing.

Companion guide: [`calling-official-modules.md`](calling-official-modules.md), which covers how to call a module once it loads.

**Verified against** (2026-12-19): Basecamp 0.4.2 (`12e3506`; its SDK set is 0.4.1's), logos-module-builder `0.4.0` (`c1572d8f`), logos-protocol `0.9.0` (`9d59f5de`), logos-cpp-sdk `05e14426` in Basecamp and `3bf5365c` in the builder, logos-plugin-qt `98519c78` and `2d36a088`, logos-view-module-runtime `9b8201cc` and `fd902f81`, liblogos `af19e519`, logos-package-manager `88fd48e9`, corpetty/logos-nim-sdk `70c586e7`, and the bundled capability_module 1.0.0 (`0edae0e`), intents_module 0.1.0 (`76b1901`), modules_state 0.1.0 (`726c4b7`), package_downloader 1.0.0 (`7a0131e`), package_manager 1.0.0 (`a1a5cab`), package_manager_ui 1.0.0 (`11ab473`) and storage_module 3.1.1 (bundled, `4ec6b55`). Catalog figures are from the live index (`generatedAt` 2026-12-19T10:20:16Z: 77 packages, 317 published versions) and `registry.json` of the same day.

Everything marked **unverified** was not checked. The Muster observations in §2, §3 and §6 date from 2026-10-01, except where they name Muster's `feeb09ae` (2026-12-01). This guide was first written against Basecamp 0.3.1 (`aeb8192`) and revised for 0.3.2 (`f2fae63`). Where 0.4.0, 0.4.1 or 0.4.2 changed something, the text says so. 0.4.1 (eight commits on 0.4.0) added rule 10 and revoked the Logos key that signed the catalog's signed packages (§5). 0.4.2 added rule 11 and refuses `Qt.openUrlExternally` (rule 10); everything else here held for 0.4.0 too.

---

## 0. The rules, in the order they bite

| # | Rule | Enforced by | Failure mode |
|---|---|---|---|
| 1 | Same logos-protocol **MAJOR** as the host | liblogos load gate ([module_manager.cpp][ll-gate]) | "Refusing to load module … incompatible protocol majors". Everything is `0.x` today, so **this gate passes everything and protects nobody** |
| 2 | Your language backend **defines every module-impl export the generated glue calls**. The glue calls exports conditionally on the protocol MINOR it was generated for | Nothing at build time. Linux `dlopen` with `-z now` | `undefined symbol: logos_module_…` and "Module process crashed" on **Linux only**. macOS links with `-undefined dynamic_lookup` and hides it ([logos_module_impl.h][abi-teardown]) |
| 3 | **One** logos-protocol and **one** logos-qt-host on every link line | `follows` in the flakes | Two protocols on one link line give an 8-byte heap overrun on every `getClient()`: silent on macOS, fatal on glibc ([Basecamp flake.nix][bc-one-proto]). A plugin-qt older than the protocol fails to **compile**, because `logos_consumer.h` upper-bounds the MINOR ([builder flake.nix][b-upper]) |
| 4 | A `ui_qml` view plugin is built on the **same SDK generation** as Basecamp's `ui-host` and view-module runtime | Nothing | `std::bad_alloc` in `ui-host`, or "Timeout waiting for ui-host" ([muster labbook][m-lab-ui]) |
| 5 | Your builder's **LIDL parser understands your dependencies' contracts** | Build | Parse error on e.g. `optional_depends` (logos-lidl ≥ [`c0d9f9c`][lidl-optdeps], 2026-09-07) |
| 6 | The package **variant** matches the host build (`linux-amd64` for the release AppImage, `linux-amd64-dev` for a nix dev build) | lgpm / logos-module variant lists | "has no variant matching this platform: tried […], package provides […]" ([lgpm][lgpm-mismatch]). New in 0.4.0's lgpm: a dev build says it is one and names the portable variant the package has |
| 7 | Each declared dependency `version` range is satisfied by the installed version | liblogos dependency gate ([dependency_gate.h][dep-gate]) | Load refused, failing closed |
| 8 | **New in 0.4.0.** An installed package's files still match the `manifest.json` beside them, and a signed package's `manifest.sig` still matches that manifest | Basecamp's integrity preflight, before every load ([#533][bc-533], [CoreModuleManager.cpp][bc-loadpolicy]) | Not loaded, and the load-failure dialog says why. A failing optional dependency is skipped. Bundled modules, `--module`/`--modules-dir` roots and standalone mode are never checked |
| 9 | **New in 0.4.0.** Your package name is not one Basecamp reserves: its bundled modules and apps, each app's `<app>_backend`, `intents_module`, and the caller names `core`, `core_service`, `main_ui`, `logos_link` | The install trust judge ([CLAUDE.md "Trust at install"][bc-claude-trust]) | Install refused. A bundled name installs only if a Logos key signed it, except `storage_module`. A copy of Package Manager or App Manager in the user directories is moved to `set-aside/` |

| 10 | **New in 0.4.1.** A `ui_qml` view imports only the Qt QML modules Basecamp allows: `QtQuick`, `QtQml`, `QtCore` (with submodules), `QML`, `Qt.labs.folderlistmodel`, `Qt.labs.qmlmodels` | The view sandbox's URL interceptor ([AllowedQtModules.h][bc-qtallow], [#609](https://github.com/logos-co/logos-basecamp/pull/609)) | The import fails as "not installed", from a file or from `Qt.createQmlObject`, and the log names the allowlist. QtWebView, QtWebEngine, QtMultimedia, QtCharts, `Qt5Compat.GraphicalEffects` and the rest are all out. Every catalog app's latest release passes. `openmetrics_ui` 0.1.0's optional embedded browser did not, and 0.1.1 drops it ([platform.md](../stacks/platform.md)) In 0.4.2 `Qt.openUrlExternally` is refused too, so an app can't hand a file or link to the OS ([#639](https://github.com/logos-co/logos-basecamp/pull/639)), and a `qmldir` can't name a native plugin by way of Unicode spaces or links ([#642](https://github.com/logos-co/logos-basecamp/pull/642)) |
| 11 | **New in 0.4.2.** A package under the name of any package in Logos's catalogue, or whose `<name>_backend` is one, is signed by Logos's current key, and so is every dependency it pulls in | Basecamp's install gate on basecamp-installer-common's `LogosNames` ([LogosNames.cpp][bic-names], [#643](https://github.com/logos-co/logos-basecamp/pull/643)), from any catalogue or a local file | Refused: "Uses the name of a Logos package but isn't signed by Logos", or for Logos's own unsigned release "In Logos's catalogue, but Logos hasn't signed this release yet". Your own build of a Logos module or app (a fork, a patched copy) does not install in release Basecamp: rename it, or use the developer build (`nix run .#bin-bundle-dir-dev-portable` at tag `0.4.2`). It also refuses Logos's own unsigned releases: in the 2026-12-19 index that is three of the catalog's 77 packages (`liblogos_rln_module`, `liblogos_lez_rln_module`, `logos_execution_zone`), and on 2026-12-11, before the re-releases, it was 60 of 75 ([platform.md](../stacks/platform.md)). Read from the source, **not run** |

Rule 2 is the one that broke Muster, and the protocol header says it has broken the platform twice: `grant_host_services` at 0.3 and the teardown pair at 0.5. 0.4.0 does not add a third, because the protocol did not move.

---

## 1. What Basecamp 0.4.1 and the builder release are built from

**Basecamp 0.4.1 root pins** (`git show 0.4.1:flake.lock`). Against 0.4.0 only four inputs moved: the two installer apps, `basecamp-installer-common` and the design system. The 0.3.2 rev is in the notes where it moved:

| Input | Rev | Notes |
|---|---|---|
| logos-protocol | `9d59f5de` | **0.9.0**, 12 module-impl exports. Unchanged since 0.3.2, and still the protocol's HEAD |
| logos-cpp-sdk | `05e14426` | Three commits past builder `0.4.0`'s `3bf5365c`: a doctest move, then a feature (#181) and its revert (#182). The diff from `3bf5365c` touches only `doctests/` and CI, so the code is `3bf5365c`'s |
| logos-plugin-qt | `98519c78` | One commit past `2d36a088`, a comment in `logos_plugin_unload.h`: both hosts now give a module 10 s of a 12 s unload window |
| logos-qt-sdk | `b0c57af8` | Unchanged |
| logos-liblogos | `af19e519` | 0.3.2: `00f19ef8`. Logs an absent optional dependency at info (#242). The rest is a logos-module relock, CI, doctests and docs |
| logos-module | `a6ac9bd1` | 0.3.2: `f71d16dd`. Module directory and variant resolution, `lm` |
| logos-module-loader-qt | `3eee8553` | 0.3.2: `dc2b3dfa` |
| logos-view-module-runtime | `9b8201cc` | `ui-host`, `LogosQmlBridge`, the QML intents surface. 0.3.2: `4c429723`. Connects a view to a backend that runs as a core module (`"backend": "module"`), gives `aboutToUnload()` 10 s, passes `callModuleAsync`'s deadline to the remote call, and deprecates `ui-host` and QML's direct core access (§1, "What 0.4.0 changes") |
| logos-package-manager | `88fd48e9` | lgpm library. 0.3.2: `4771a648`. Hash-checks every install whatever the signature policy (`5136169`), and names the dev build in the variant error (`7e92976`) |
| logos-package | `4bdd9041` | lgx library. 0.3.2: `c25a1167`. Hashes installed files in 1 MiB chunks, for the integrity check |
| logos-intents-module | `76b1901b` | **New.** The intent broker for app backends and core modules (§1) |
| logos-app-manager-ui | `84d5546c` | **New** in 0.4.0 (`ae5a7c0d`). App Manager, now an app of its own. 0.4.1 says why a version can't be installed |
| basecamp-installer-common | `2d471bfa` | **New** in 0.4.0 (`bd00a22e`). The install pipeline and trust words App Manager and Package Manager share. 0.4.1 trusts the new Logos key and revokes the old one |
| logos-nix | `7c1eb8bc` | Unchanged, so nixpkgs, which follows it, and Qt are unchanged |
| nix-bundle-logos-module-install | `4ebf721f` | Unchanged |

**Bundled modules** (`installedDev` for the dev `app`, `installedDistributed` for `appDistributed`, which is what the AppImage is built from; [flake.nix][bc-installed]):

| Module | Repo@rev | Builder | Protocol |
|---|---|---|---|
| package_manager | logos-package-manager-module@`a1a5caba` | `62861b94` | 0.9.0 (`46386344`) |
| package_downloader | logos-package-downloader-module@`cd3a5049` | `3a64943f` (`0.3.3`) | 0.9.0 (`9d59f5de`) |
| capability_module | logos-capability-module@`0edae0ee` | `de169fd4` | 0.9.0 (`8bbc027c`) |
| intents_module | logos-intents-module@`76b1901b` | `c1572d8f` (`0.4.0`) | 0.9.0 (`9d59f5de`) |
| modules_state | logos-modules-state-module@`726c4b75` | `3818566d` | 0.9.0 (`d8389858`) |
| package_manager_ui | logos-package-manager-ui@`ce1e3c61` | `c1572d8f` (`0.4.0`) | 0.9.0 (`9d59f5de`) |
| app_manager_ui | logos-app-manager-ui@`84d5546c` | `c1572d8f` (`0.4.0`) | 0.9.0 (`9d59f5de`) |
| storage_module | logos-storage-module@`bded2b23` (v3.1.0) | `c1572d8f` (`0.4.0`) | 0.9.0 (`9d59f5de`) |

`registry.json` lists all eight bundled modules. Both installer apps are `ui_qml` with `"backend": "module"`: each runs a `<app>_backend` core module beside its view.

Since 0.3.2:

- intents_module and app_manager_ui are new.
- package_manager_ui moved to builder `0.4.0` and now runs its backend as a core module (`package_manager_ui_backend`). Basecamp builds it in, and "Package Manager comes with Basecamp and updates only with it" ([README][bc-builtin]).
- storage_module moved from v3.0.2 to v3.1.0, on builder `0.4.0`.
- package_downloader moved to `cd3a5049` on the same builder. It gained a download source (`setDownloadSource`: Logos Storage, HTTP or both) and `startStorage()`.
- package_manager and modules_state moved with the same builders. capability_module moved from `1a1b8b5a` to `0edae0ee`, which changes only doctests and CI.

The eight modules span four protocol revisions, all 0.9.0.

**logos-module-builder release tags:**

| Tag | Commit | cpp-sdk | protocol | plugin-qt | qt-sdk | rust-sdk | view-module-runtime |
|---|---|---|---|---|---|---|---|
| `0.3.1` | `16e2f6bd` | `3f34c0b2` | `8bbc027c` (0.9.0) | `3a471be1` | `03e489b1` | `b572e817` | `42d91408` |
| `0.3.2` | `4b799827` | `3f34c0b2` | `8bbc027c` (0.9.0) | `3a471be1` | `03e489b1` | `569ecc5e` | `42d91408` |
| `0.3.3` | `3a64943f` | `3bf5365c` | `9d59f5de` (0.9.0) | `2d36a088` | `b0c57af8` | `040e94e8` | `fd902f81` |
| `0.4.0` | `c1572d8f` | `3bf5365c` | `9d59f5de` (0.9.0) | `2d36a088` | `b0c57af8` | `040e94e8` | `fd902f81` |

Builder `0.4.0` (commit of 2026-11-24, released 2026-12-01) locks **the same SDK set as `0.3.3`**. What it adds is build features, not a new generation ([release notes][b-040]):

- `"backend": "module"`: build a `ui_qml` app's `.rep` backend as a core module named `<name>_backend` ([configuration.md][cfg-backend]).
- `provides`/`uses` for app backends and core modules, through intents_module ([configuration.md][cfg-provides]).
- UI modules run in Basecamp's standalone mode, and logos-standalone-app is dropped (#274). `nix run .` and `.#ui-dev` launch Basecamp's `dev`, and `ui-dev-portable` runs in the portable build.
- `postFixup`, design-system templates, and nix-bundle-lgx `55e4c99f`.

Against Basecamp 0.4.0 it matches protocol, qt-sdk and logos-nix exactly, and cpp-sdk and plugin-qt in code (above). Only view-module-runtime differs: `fd902f81` against Basecamp's `9b8201cc`, seven commits that are host-side bridge and `ui-host` changes. **Builders `0.3.3` and `0.4.0` are "the 0.4.0 generation".** No builder release is newer than `0.4.0`.

**What 0.4.0 changes for a third-party module:**

- **Loading: nothing in the protocol.** The protocol MAJOR is still 0 and the version still 0.9.0 at the same commit, so rule 1 admits what it admitted before. The glue a builder generates calls the same 12 exports as at 0.3.2, so rule 2 asks nothing new. A module built for 0.3.x loads in 0.4.0. Rules 8 and 9 above are new, and they apply to every installed package.
- **`package_manager` and `package_downloader` are closed to modules.** At startup Basecamp registers a restriction with capability_module, so only `core`, `package_manager_ui_backend` and `app_manager_ui_backend` may call them ([main.cpp][bc-restrict]). The comment says why: a module "installed 'anyway' could otherwise trust its own key, or install with no dialog". A module that wants something installed asks for an intent instead ([calling guide §6][calling-6]).
- **intents_module runs in every build.** App backends and core modules ask and answer through it. Apps' screens keep the QML intent path beside it until 0.5, and each side reaches only its own providers ([intents doc §9][int-9]).
- **`ui-host` and QML core access are deprecated.** A view's `logos.callModule`, `callModuleAsync` and `onModuleEvent` log "DEPRECATED: … QML access to logos core is removed in the next breaking release" once per app ([LogosQmlBridge.cpp][qml-deprecated]). `ui-host` carries a `[[deprecated]]` that Basecamp silences with `LOGOS_UI_HOST_ALLOWED`. Both still work in 0.4.0. The way forward is `"backend": "module"`, which needs builder `0.4.0` and a 0.4.0 host. What a 0.3.2 host does with such a package is **unverified**.
- **No more logos-standalone-app.** Test an app with Basecamp's standalone mode (`--module <install root>`, §5). It loads a dependency outside its declared range "anyway" and logs it, where the real Basecamp refuses it (rule 7), so a standalone run does not prove your ranges.

### The catalog is not one generation

Resolved at the 2026-12-02 catalog, with the packages released since then added from the 2026-12-19 index, from each package's pinned source (`registry.json` → `.modules[].source`, including its `subdir`): each one's `flake.lock` → its builder → that builder's SDK inputs, following `follows`. [`data/catalog-pins.tsv`](../data/catalog-pins.tsv) is the 2026-10-01 snapshot and is now far out of date.

| Generation | protocol (rev) | cpp-sdk | Catalog modules (builder rev) | Count |
|---|---|---|---|---|
| 0.9, Oct 3 wave (builder `0.3.3` to `0.4.0`) | 0.9.0 (`9d59f5de`) | `3bf5365c` | `0.4.0` `c1572d8f`: accounts_ui (0.4.2), bitcoin_wallet_ui and bitcoind_ui (0.2.1), chat_ui and delivery_demo (0.4.1), eth_rpc_module, eth_rpc_ui, eth_wallet_ui, evm_keystore_ui and keycard_ui (0.2.1), evm_signer_ui (0.2.2), keycard_shell_module, lez_wallet_ui, blockchain_ui (0.4.4), monero_node_module, monero_wallet_backend, monero_wallet_ui and monerod_ui (0.2.1), openmetrics_ui (0.1.1), storage_module, storage_ui (3.2.0), token_list_ui, tor_ui, uniswap_ui, verified_proxy_ui, zcash_wallet_ui and zebrad_ui (0.2.2), zakurad_ui (0.1.0). Master `5f74cdb3` (Oct 30): lez_core, lez_explorer_ui. `a99b32a4` (Oct 27): eth_wallet_backend, evm_assets_module, evm_keystore_cli, evm_signer_cli, fee_module, monero_wallet_cli, monero_wallet_core_module, tx_sender_module, uniswap_backend, uniswap_module. `76f0a7e1` (Oct 8): bitcoind_module, bitcoin_node_module, bitcoin_wallet_backend, bitcoin_wallet_cli, bitcoin_wallet_core_module, keycard_module, signer_manager_module, zakurad_module, zcash_wallet_core_module, zebrad_module. `0.3.3` `3a64943f`: the five `lez-programs` packages (amm module+ui, token module+ui, oracle_module; see "Wrapper packages"), tor_module, zcash_node_module, zcash_wallet_backend, zcash_wallet_cli. | **59** |
| 0.9, Sept 17–23 | 0.9.0 (`8bbc027c`) | `3f34c0b2` | `0.3.1` `16e2f6bd`: blockchain_module, chat_module, delivery_module, membership_allocation_client_module, membership_allocation_module. `0.3.2` `4b799827`: openmetrics. `c99a5f82`: libp2p_module. `de169fd4`: monerod_module | 8 |
| 0.9, Sept 8–16 | 0.9.0 (`46386344`, `fdc09ff5`) | `e1d6bf20`, `7e29573e`, `fb88c7d5` | `9f420c29`: keystore_module, token_list_module, and the four RLN modules (liblogos_rln_module, liblogos_lez_rln_module, rln_module, rln_lez_module). `a57dc7fd`: beacon_api_module, verified_proxy_module | 8 |
| 0.1 | 0.1.0 (`9de4165a`) | `1bc101df` | `02101345`: lez_indexer_module | 1 |
| Pre-protocol | None. Builder `d5ac0dce` (2026-06-10) has no logos-protocol input | `40e76314` | logos_execution_zone 1.0.0 | 1 |

The builder revs `76f0a7e1`, `a99b32a4` and `5f74cdb3` are unreleased master commits between `0.3.3` and `0.4.0`. All three lock the `0.3.3` SDK set, so they are the same generation.

**Wrapper packages.** `amm_module`, `amm_ui`, `token_module`, `token_ui` and `oracle_module` are published from wrapper repos in `logos-blockchain` (`logos-amm-module`, `logos-amm-ui-module`, `logos-token-module`, `logos-token-ui-module`, `logos-twap-oracle-module`). A wrapper holds a `metadata.json` and a `flake.nix` that re-exports one output of `logos-blockchain/lez-programs`, e.g. `lgx = lez_programs.packages.${system}.token-module-lgx` ([logos-token-module flake.nix][w-token]). It has no builder input of its own. So the source, the contract and the builder generation live in lez-programs, at the subdir in `registry.json` → `source.subdir`. The wrapper pin is in `source.wrapper`, and each module card has a "Wrapper" row. All five now pin lez-programs [`d0db0a2`][lp-d0d]: the DEX since 0.3.2 (2026-12-11), the token and oracle since 0.1.2 and 0.1.1 (2026-12-14). It changes only the five `metadata.json` versions, so the releases can be signed, and no lock ([lez-programs#506][lp-500]). Their root lock and five subdir locks resolve builder `0.3.3`. That the published `.lgx` is the build of that pin follows from the wrapper's `flake.nix`. Nothing was rebuilt or extracted to confirm it, so it is **unverified**. `oracle_module` 0.1.1 is signed with the current key, so no current release carries the revoked one any more (below).

**blockchain_ui built on an unreleased builder branch until 0.4.3.** Its flake input was `logos-module-builder/feat/systems-opt-out`, locked at `a648b359` (2026-11-01), waiting for [logos-module-builder#284][b-284] ([flake.nix][bui-flake]), whose `excludeSystems` argument left out the Windows build. 0.4.4 (2026-12-17) builds on the default branch, at `0.4.0` `c1572d8f`, and drops the Windows outputs in its own flake ([flake.nix L40-L43][bui-flake-044]). #284 is still open.

Consequences:

- Rule 1 admits all of these. The gate loads a module with no protocol stamp "permissively with a warning". Whether logos_execution_zone's plugin carries a stamp is **unverified**.
- 59 of the 77 catalog packages, and five of the eight bundled modules, are on the 0.4.0 generation. A C++ or Rust callee there answers an unknown method name with the `unknown_method` error object. The rest answer a bare null ([calling guide §3][calling-3]). modules_state's builder `3818566d` is a pre-tag commit named "relock onto the unknown-method wave". Whether it answers `unknown_method` is **unverified**.
- **The official signing path straddles generations.** signer_manager_module and tx_sender_module are on the Oct 3 wave, but keystore_module 0.2.2 (`9b92401`) still locks builder `9f420c29` of Sept 8.
- Whether each package has been exercised against the 0.4.0 host is **unverified**.
- A 0.2-generation caller worked against a 0.9-generation callee in one tested case: Muster (0.2 glue) → `delivery_module` v0.3.0 passed Muster's `scripts/ui-parity.sh` 8/8 in the standalone runner on 2026-10-01. The catalog now ships delivery_module 0.4.2 (`c35b100`, released 2026-12-14), still on builder `0.3.1`, the 0.4 line since 0.4.0 (2026-12-01) with changed event signatures ([calling guide §1][calling-range]).
- **UI modules sit on 0.9 builders from Sept 8 to Nov 24.** Their view-module-runtime is `fd902f81`, `42d91408`, `da1069ae`, `3ab072ea` or `db31d118`, never Basecamp's exact `9b8201cc`. Rule 4 is therefore "same generation", not "same hash". 23 of the 26 catalog apps set `"backend": "module"`, and each manifest names its `<name>_backend`: blockchain_ui since 0.4.2 (2026-12-08); chat_ui 0.4.1, delivery_demo 0.4.1 and openmetrics_ui 0.1.1 (2026-12-10); bitcoin_wallet_ui, bitcoind_ui, eth_rpc_ui, eth_wallet_ui, evm_keystore_ui and keycard_ui 0.2.1, and evm_signer_ui 0.2.2 (2026-12-11); accounts_ui 0.4.2, monero_wallet_ui, monerod_ui, token_list_ui, tor_ui, uniswap_ui, verified_proxy_ui, zcash_wallet_ui and zebrad_ui 0.2.1, and storage_ui 3.2.0 (2026-12-14); lez_wallet_ui 1.5.0 (2026-12-17); zakurad_ui from its first release, 0.1.0 (2026-12-18). The other three, lez_explorer_ui (archived in 1.4.3), token_ui and amm_ui, run their backend in the deprecated `ui-host`, or have none.

---

## 2. The "unload-callback crash": what actually happened

Muster's labbook ([`basecamp-sdk-skew-unload-callback.md`][m-lab-unload]) describes it as a host/module disagreement over who exports `logos_module_set_unload_done_callback`. The protocol sources show a more precise mechanism.

1. A `cdylib` module's `.so` holds two halves:
   - The **generated Qt glue**, emitted by `logos-plugin-qt`'s `qt-host-generator` from your `.lidl`.
   - Your **language backend's** module-impl C ABI: the cpp-sdk scaffold, the rust-sdk scaffold, or logos-nim-sdk's `lidl-gen provider`.
2. The glue makes **direct calls**, with no `dlsym` and no null check, guarded on the protocol MINOR it was compiled against ([glue generator][glue-guards]):

   | Export(s) | Glue calls it from MINOR |
   |---|---|
   | `grant_host_services` | ≥ 0.3 |
   | `set_unload_done_callback`, `about_to_unload` | ≥ 0.5 |
   | `set_call_caller` | ≥ 0.6 |
   | `accept_inbound_token` | ≥ 0.8 |

3. At 0.9.0 the ABI has **12** exports ([logos_module_impl.h][abi], list via `#module-impl-abi`, §3). The C++ and Rust backends define all of them, and each runs a CI diff against the protocol's export list.
4. **logos-nim-sdk defines 7.** These are the 0.2 set ([gen.nim][nim-gen-provider]). It also hard-codes `get_protocol_version` to `"0.1.0"`.
5. Muster's module builder at the time was the fork `720ac2f` (PR #226), which is **protocol 0.9.0** (`48afc01c`, checked). Its glue therefore called `logos_module_set_unload_done_callback`, the Nim backend did not define it, and the `.so` linked with `U logos_module_set_unload_done_callback`. On Linux, `dlopen` failed.
6. The fix that shipped was to rebuild on a **protocol 0.2.0** builder: `corpetty/logos-module-builder@c10a94c` with every SDK input overridden to `cpp-sdk c3fa1b5a`, `protocol 6401e30a`, and so on. That glue calls only the 7 exports, so the module loads.

**The general rule.** Pick the builder generation by **what your language backend can define**, not by what the host runs. The host accepts any `0.x` module (rule 1). The two cpp-sdk revisions named in the comment, `58c65737` and `8554ecd7`, both have the C++ backend *defining* the symbol ([lidl_gen_cdylib.cpp][cpp-unload-def]). The ABI declares it a **module** export, so the host is never meant to provide it. "Make the host export it" is therefore not a fix.

**On 0.4.0 it is still there**, for any backend that does not define the pair. Nothing in the mechanism moved:

- Protocol `9d59f5de` declares the same 12 exports.
- The glue at plugin-qt `2d36a088` (builder `0.4.0`) still calls `logos_module_set_unload_done_callback` directly under MINOR ≥ 5 ([glue][glue-unload]). Basecamp's `98519c78` changes only a comment.
- logos-nim-sdk is now at [`70c586e7`][nim-head] (2026-11-24). It added async client twins and turns a handler's `Defect` into an error reply, but the provider still defines 7 exports and still answers `"0.1.0"`.
- The C++ backend at cpp-sdk `3bf5365c` defines the symbol ([lidl_gen_cdylib.cpp][cpp-unload-def-032]), and so does Basecamp's `05e14426`, which has the same code.

The fix is still on the module side (§6). One related behaviour: when a backend's dispatch returns NULL, glue from `0.3.3` on checks `logos_module_get_methods`, one of the 7. If the name is not listed, it answers `unknown_method`; otherwise it returns null as before. The glue's own comment names a hand-written Nim backend as the case it covers. A protocol-0.2 builder like Muster's does not get this.

---

## 3. How to check a module's generation

**From source (`flake.lock`).** Follow `root → logos-module-builder → logos-protocol`:

```bash
jq -r '.nodes as $n | $n[$n.root.inputs["logos-module-builder"]].inputs["logos-protocol"] as $p
       | if ($p|type)=="string" then $n[$p].locked.rev else "follows: \($p)" end' flake.lock
# then map rev → version:
gh api "repos/logos-co/logos-protocol/contents/cpp/logos_protocol.h?ref=<rev>" \
   -H 'Accept: application/vnd.github.raw' | grep '#define LOGOS_PROTOCOL_VERSION_STRING'
```

- Repeat the same walk for `logos-cpp-sdk`, `logos-plugin-qt`, `logos-qt-sdk`, `logos-rust-sdk` and `logos-view-module-runtime`. A `follows` is a path from the root: resolve it there.
- `nix flake metadata --json` shows the same graph.
- A builder with no `logos-protocol` input at all is pre-protocol (logos_execution_zone's `d5ac0dce`, above).
- In a monorepo the package's lock is the one in its `subdir` (the RLN modules), not the root one. For a wrapper package, use `source.repo`, `source.commit` and `source.subdir` (lez-programs), not `source.wrapper`: the wrapper's own lock has no builder.
- A gitignored `flake.lock` (Muster's `module/` ignores it) means the effective set is whatever `flake.nix` pins by rev, plus each input's own lock for everything not overridden.

The §1 table was made this way for all 80 modules in `registry.json`, with `gh api …/contents/<subdir>/flake.lock?ref=<commit>`.

**From a built plugin:**

```bash
nix build github:logos-co/logos-module#lm && ./result/bin/lm metadata <plugin.so> --json      # embedded metadata
strings <plugin.so> | grep -o 'logos_protocol_version.\{0,7\}'   # e.g. "logos_protocol_versione0.2.0" (CBOR; 'e' is a length byte)
nm -D --undefined-only <plugin.so> | grep logos_module_           # MUST print nothing — any line here is a dlopen failure on Linux
nm <plugin.so> | grep -c ' [Tt] logos_module_'                    # 7 = 0.2 set, 10 = 0.5, 12 = 0.8+ (static symtab; not present if stripped)
```

**Authoritative export list for a protocol revision** (Basecamp 0.4.0's, the same as 0.3.2's):

```bash
nix build 'github:logos-co/logos-protocol/9d59f5de526624b120d42f4c422a3d83c0b9d64f#module-impl-abi'
cat result/version result/exports.txt   # 0.9.0 + the 12 names; result/bin/logos-module-impl-diff <declared> <defined> <label>
```

**Observed values** (checked 2026-10-01):

| Plugin | Protocol stamp | `logos_module_*` defined |
|---|---|---|
| Muster's `muster_module_plugin.so` (Sept 4 build) | `0.2.0` | 7 (`t`, local) |
| The `package_manager_plugin.so` baked into the Sept 4 Basecamp | `0.5.0` | 10 (`T`) |

---

## 4. Variants: portable vs dev

| | Dev | Portable |
|---|---|---|
| Builder output | `.#lgx`, `.#install` (nix-bundle-lgx default, nix-bundle-logos-module-install `.dev`) | `.#lgx-portable`, `.#install-portable` ([mkLogosModule][mk-outputs]) |
| Variant key in `manifest.json#main` | `linux-amd64-dev` (`darwin-arm64-dev`, …) | `linux-amd64`, `darwin-arm64`, `linux-arm64`, `windows-x86_64` |
| Runtime deps | `/nix/store` paths: runs only where that store exists | Self-contained: `nix-bundle-dir` co-locates the libraries |
| Host that accepts it | A nix-built **dev** Basecamp (`nix build` → `app`, `.#app-standalone`, `nix run .#dev`), dev `lgpm`, dev `logoscore` | The **release AppImage/DMG/installer** (`appDistributed`), `.#bin-bundle-dir`, `.#app-standalone-portable`, `nix run .#dev-portable`, portable `lgpm` (`cli-portable`), `logoscore`'s default resolver |
| What the catalog ships | — | Portable only (checked against the 2026-12-19 index, all 317 published versions: no `-dev` keys) |

**Why a dev-built module is rejected by the release AppImage.**

1. lgpm builds its candidate variant list from the host platform. In a non-portable build it **appends `-dev`** to every spelling ([package_manager_lib.cpp][lgpm-dev]). A portable host therefore tries `linux-amd64` and its arch aliases only.
2. A dev `.lgx` contains only `linux-amd64-dev`, so the install fails. The message is "package '…' has no variant matching this platform: tried [linux-amd64, …], package provides [linux-amd64-dev]" ([lgpm][lgpm-mismatch]). In the other direction, 0.4.0's dev lgpm now says "This is a dev build, which installs only '-dev' variants; the package has the portable variant …".
3. A hand-placed dev module is "present-but-rejected" ("variant linux-amd64-dev not supported"). Observed when baking a dev-keyed module into the AppImage set.
4. A dev host reports a portable module as "Module not found in known modules" ([muster labbook][m-lab-ui]).
5. Even with the key forced, a dev plugin's `/nix/store` RUNPATH does not exist on a user's machine.

Ship and test against the AppImage with **`.#lgx-portable`**. Test against a nix-built Basecamp with **`.#lgx`**. Basecamp's standalone mode follows the same rule: "a dev build loads its `#install` output (`-dev` variants), a portable one its `#install-portable` output" ([README][bc-standalone]).

**Windows.**

- Basecamp 0.4.0 ships `logos-basecamp-0.4.0-x86_64-setup.exe` next to the two AppImages and an unsigned macOS `.app.tar.gz`. The release notes say "Some apps aren't built for Windows yet."
- 61 of the 77 catalog packages ship a `windows-x86_64` variant (each package's latest version, 2026-12-19), the two new Zakura packages included. delivery_module has one again since 0.4.1 (0.3.2 had one; 0.3.3 and 0.4.0 did not), lez_explorer_ui has one since 1.4.2, though the `lez_core` it needs has none, so on Windows its dependency can't install (inferred from the index, not run). lez_wallet_ui had one in 1.4.1 only; 1.5.0 drops it again. accounts_ui 0.4.2 drops its Windows build for good: the LEZ crates its registry client uses pull in risc0-zkvm, whose prover client is Unix-only. The 16 without one: accounts_ui, blockchain_module, blockchain_ui, lez_core, lez_indexer_module, lez_wallet_ui, logos_execution_zone (no `darwin-arm64` either), libp2p_module, liblogos_lez_rln_module, rln_lez_module, membership_allocation_client_module, and the five `lez-programs` packages.
- **Seven packages ship a Windows variant that cannot resolve there**, because a required dependency, directly or through another, has none: delivery_module (→ rln_module → rln_lez_module, membership_allocation_client_module), chat_module, chat_ui and delivery_demo (→ delivery_module), liblogos_rln_module (→ liblogos_lez_rln_module), rln_module (→ rln_lez_module, membership_allocation_client_module), and membership_allocation_module (→ libp2p_module, rln_lez_module). This was read from the manifests. Installing one on Windows was not tried, so what the user sees is **unverified**.
- Whether a third-party module's `windows-x86_64` variant installs and loads in the Windows build is **unverified**.

---

## 5. `.lgx` packaging and installing a local package

- **Build:**
  - `nix build .#lgx-portable` (or `.#lgx`).
  - `nix build github:logos-co/logos-package#lgx` provides the CLI. `lgx manifest X.lgx` prints name, version, manifest version, **variants** and dependencies. `lgx extract X.lgx --assets-only` gives `assets/lidl/<name>.lidl` on current bundlers ([lgx README][lgx-readme]).
  - Of the catalog's 77 current releases, 34 are manifest `0.6.0`, 41 are `0.7.0`, and lez_indexer_module and logos_execution_zone are `0.2.0`. With manifest `0.7.0`, an app built with `"backend": "module"` carries `backend` and its backend's `main` in the manifest ([configuration.md][cfg-backend]).
  - Example check of Muster's portable `.lgx` (built 2026-09-23): manifest `0.3.0`, variant `linux-amd64`, deps `delivery_module`, `lez_core`, unsigned, no root assets.
- **Signatures.** 107 published versions in the index carry a `signature` (ed25519, signer "Logos"), from two keys. 98 use the current Logos key: every version published since 2026-12-08 (blockchain_ui 0.4.2 and membership_allocation_module 0.1.0, five on 2026-12-10, 30 on 2026-12-11, 38 on 2026-12-14, five on 2026-12-15, four on 2026-12-17 and 13 on 2026-12-18), and `lez_core` 0.4.3, re-published signed on 2026-12-14 under the same number with a new archive. 74 packages' latest releases are signed, all with the current key, and three are not: `liblogos_rln_module` 0.12.0, `liblogos_lez_rln_module` 5.1.0 and `logos_execution_zone` 1.0.0. Nine versions use the key before it, none of them a current release since `oracle_module` 0.1.1. Basecamp shows who signed each package in its install dialog, asks before trusting a new key, and warns that an unsigned package "isn't signed by anyone". The installer's signature policy stays WARN, so for an unsigned package this is the user's gate, not enforcement ([CLAUDE.md][bc-claude-trust]). **In 0.4.1 the key behind those nine is revoked** (it leaked), and a package signed with a revoked key is refused like one whose signature fails, unless it is already installed. That is why the DEX and token were re-released unsigned on 2026-12-04, and why a fresh install of `oracle_module` was blocked until 0.1.1 ([platform.md](../stacks/platform.md)). Read from the source, **not run**. Basecamp 0.4.2 (2026-12-11) goes further: it installs a package under a name in Logos's catalogue only if Logos's current key signed it, unsigned releases in Logos's own catalogue included (rule 11). On 0.4.2 the WARN policy matters only for packages under other names. By a reading of the index, 74 of the 77 packages install on 0.4.2 today: the three unsigned ones are the only exceptions, and nothing else depends on them. On 2026-12-11, before the re-releases of 2026-12-14, it was 15 ([platform.md](../stacks/platform.md)).
- **Install into Basecamp, GUI (release AppImage or dev build):**
  1. Install every dependency first, from the catalog. **A local `.lgx` install still installs only that file.** Basecamp's answer to a local file is "a file approval installs that file or nothing" ([PMUI README][pmui-approved]). This was read from the source and not exercised.
  2. In Package Manager, use the "install local" action. It opens a file dialog titled "Select LGX Package to Install" ([PackageManager.qml][pmui-dialog], [PackageManagerBackend.cpp][pmui-local]).
  3. Package Manager copies the file into a directory only this user can write, and asks Basecamp with `basecamp.packages.confirm_install`. Basecamp's dialog shows the package and its signer, then the copy is checked again and installed.
- **A dependency only Basecamp ships.** If your package depends on a bundled module, such as storage_module, that no enabled catalog lists, the App Manager keeps the installed copy if it satisfies the range ([#472][bc-472], since 0.3.2).
- **Version decides which copy loads.** When the same package name is in the app's embedded directory and the user directory, the scan keeps the **newest version**, and takes the user copy only on a tie ([package_manager_lib.cpp][lgpm-scan], since 0.3.2). 0.4.0 adds a second limit: a package named like a bundled one installs only if a Logos key signed it, except storage_module (rule 9). So a local replacement for capability_module, package_manager, package_downloader, modules_state or intents_module cannot be installed through the dialog. For storage_module it needs a version of at least 3.1.0. Replace the others with `--module`/`--modules-dir` in standalone mode instead.
- **Edits after install are refused.** Before loading an installed package, Basecamp re-hashes its files against the `manifest.json` beside them (rule 8, [#533][bc-533]). Patch your module by reinstalling it, not by copying a new `.so` over the installed one.
- **Install into Basecamp, CLI:** run lgpm against the session directories. On Linux these are `~/.local/share/Logos/LogosBasecamp/{modules,plugins}`. A dev build adds a `Dev` suffix, and `--user-dir` or `LOGOS_USER_DIR` moves them ([README][bc-dirs]).
  ```bash
  lgpm --modules-dir ~/.local/share/Logos/LogosBasecamp/modules \
       --ui-plugins-dir ~/.local/share/Logos/LogosBasecamp/plugins install --file ./muster-module.lgx
  ```
  - Use **portable** lgpm for an AppImage's directories and dev lgpm for a dev build's.
  - Basecamp 0.4.0 pins lgpm `88fd48e9`: `nix build github:logos-co/logos-package-manager/88fd48e985fb566b2dfd50b1a5b69b3264a7125e#cli-portable`. The newest prebuilt [lgpm release is still `0.3.1`][lgpm-rel] (2026-10-06), which is Basecamp 0.3.2's pin. Whether a package installed by lgpm 0.3.1 passes 0.4.0's integrity check is **unverified**.
  - `--allow-unsigned` silences the unsigned-package warning.
  - Whether a running Basecamp picks up a CLI install without a restart is **unverified**. Restart it.
- **Standalone mode (replaces logos-standalone-app).** `LogosBasecamp --module <install root> [--modules-dir <deps root>] [--qml-source <app>=<dir>]` opens only the apps you pass, each in a tab, in the real runtime ([README][bc-standalone]). It starts no downloader, Package Manager, App Manager or catalogue, ignores the user directory, and installs nothing: every dependency comes in through `--modules-dir`. `nix run github:logos-co/logos-basecamp#dev -- --module …` resolves dependencies for you, and builder 0.4.0's `nix run .` and `.#ui-dev` launch that. Use `.#dev-portable` / `.#ui-dev-portable` to test the portable build. Remember that it loads out-of-range dependencies "anyway".
- **Isolated test instance:** `LogosBasecamp --user-dir /tmp/bc-a` gives an instance with its own `plugins/`, `modules/`, `module_data/` and `logs/`. One Basecamp runs per data directory; `--new-instance` skips that guard ([README][bc-dirs]).
- **Baking into a Basecamp build (dev only):** add the module's flake as an input and put its `.install` output (dev set) or `.install-portable` output (AppImage set) into `installedDev` or `installedDistributed` ([flake.nix][bc-installed]). Pair each module's `.install` with the dev set and `.install-portable` with the AppImage set. Mixing them gives the variant rejection above. Keep such bakes out of upstream commits.

---

## 6. Pinning a third-party module to the 0.4.0 generation

**C++ (`universal`) or Rust (`cdylib` + `codegen.rust`): do not override anything.**

```nix
inputs.logos-module-builder.url = "github:logos-co/logos-module-builder/0.4.0";   # c1572d8f
# no inputs.logos-module-builder.inputs.* overrides — the tag's own lock IS the generation
```

1. Run `nix flake lock`.
2. Check (§3) that you resolved `protocol 9d59f5de`, `cpp-sdk 3bf5365c`, `plugin-qt 2d36a088`, `qt-sdk b0c57af8`, `rust-sdk 040e94e8`. These are `0.3.3`'s too.
3. If you override anything, override a full coherent set, never a single input (rule 3).
4. Pin dependency module flakes by commit. The current pins are in `registry.json` → `.modules[].source`.

Staying on builder `0.3.3` loads exactly as `0.4.0` does, because the SDK set is the same. You give up `"backend": "module"`, intents for backends and core modules, and Basecamp's standalone mode from `nix run .`. Builders `0.3.1` and `0.3.2` still load in 0.4.0 as well (same protocol and exports). They lose `unknown_method` answers and per-instance call ids.

**Nim (`codegen.nim`): blocked today.** Muster would need all of the following.

| Step | Where | What |
|---|---|---|
| 1 | logos-nim-sdk `lidl-gen/gen.nim` `providerExports` + `src/logos_sdk/ffi.nim` | Define the 5 missing exports:<br>• `logos_module_grant_host_services(json)` → forward to `lp_grant_host_services`<br>• `logos_module_set_unload_done_callback(cb, ud)` and `logos_module_about_to_unload()` → store `cb`, return `0`<br>• `logos_module_set_call_caller(json)` → a per-thread push/pop stack, plus a `currentCaller()` accessor<br>• `logos_module_accept_inbound_token(caller, token)` → forward to `lp_token_save_inbound`<br>Return `$lp_protocol_version()` from `get_protocol_version` instead of the hard-coded `"0.1.0"`. Bind `lp_grant_host_services` and `lp_token_save_inbound` ([logos_protocol.h][lp-h]). Answer an unknown name from `logos_module_dispatch` with the `unknown_method` error object: at protocol `9d59f5de`, NULL means a structural failure ([logos_module_impl.h][abi]). Still undone at `70c586e7` |
| 2 | logos-nim-sdk CI | Diff the generated provider against `#module-impl-abi`'s `exports.txt`, as the C++ and Rust SDKs do |
| 3 | logos-module-builder | Rebase PR #226's `nim.packages` and RUNPATH commits (`165839f`, `720ac2f`) onto tag `0.4.0`. #226 is still open. `codegen.nim` itself (#202) is upstream, stdlib only ([mkLogosModule nim][mk-nim]) |
| 4 | Muster `module/flake.nix` | Point at the rebased builder, **drop every `inputs.logos-module-builder.inputs.*` override**, and drop `deliveryForModule`, because the `0.4.0` parser reads `optional_depends`. At `feeb09ae` it still pins the fork `c10a94c` with the protocol-0.2 overrides ([module/flake.nix][m-flake-head]) |
| 5 | Muster `ui/flake.nix` | Builder `4717b9af` → `0.4.0` (tracked as muster `exo-817`; still `4717b9af` at `feeb09ae`). Rebuild and test in Basecamp's standalone mode, since builder 0.4.0 has no logos-standalone-app |
| 6 | Verify | `nm -D --undefined-only muster_module_plugin.so \| grep logos_module_` is empty. Load in the release AppImage from `.#lgx-portable` |

**Until then**, Muster stays on its protocol-0.2 module builder. It is loadable (rule 1) and has been shown to call a 0.9 module (delivery v0.3.0, runner). Its UI should still move to a 0.9-generation builder for rule 4. Moving the UI is independent of the Nim module, because the UI is C++ (`universal` + `.rep`). Moving it to `0.4.0` also allows `"backend": "module"`, which is where 0.5 is going.

---

## 7. Checklist before you ship a module next to 0.4.1

- [ ] `protocol` resolves to `0.9.0` (`9d59f5de`, builder `0.4.0` or `0.3.3`), **or** you have a reason to stay older and know which exports your backend defines.
- [ ] `nm -D --undefined-only <plugin> | grep logos_module_` is empty, checked on **Linux**.
- [ ] One protocol and one qt-host in the closure: no partial SDK overrides.
- [ ] `ui_qml`: built on builder `0.4.0` (or `0.3.3`). The view renders in the release AppImage, not only in standalone mode, which loads out-of-range dependencies anyway.
- [ ] `ui_qml`: every Qt QML import is on 0.4.1's allowlist (rule 10), including any built with `Qt.createQmlObject`.
- [ ] `ui_qml`: if your view calls core modules from QML, you know it logs a deprecation in 0.4.0 and stops working in the next breaking release. Plan the move to `"backend": "module"`.
- [ ] Every dependency's `.lidl` parses with your builder, and every dependency has a `version` range that admits the catalog version you tested with.
- [ ] Your package name is not a bundled module's, a bundled app's, any app's `<app>_backend`, or `intents_module` (rule 9).
- [ ] `.#lgx-portable` installs through Package Manager's "install local" after its dependencies are installed from the catalog, and loads after a restart (rule 8).
- [ ] If it replaces storage_module, its version is at least 3.1.0. Other bundled modules cannot be replaced by an install.
- [ ] It does not call `package_manager` or `package_downloader`: Basecamp refuses that. Ask for `packages.install` or `apps.install` instead.
- [ ] Callers handle an `unknown_method` error object, and do not count on one from an older-generation callee, which still answers null.
- [ ] It works under `--access-policy enforce`: every module you call is in `dependencies`. If it uses intents_module, it does **not** work under `enforce` (calling guide §6).
- [ ] Outbound calls are attributed to your module name: callee `caller_identity()` or `current_caller()` shows `module/<you>`, not `host` or `unknown`.
- [ ] If you ship a `windows-x86_64` variant, every required dependency ships one too.

---

[bc]: https://github.com/logos-co/logos-basecamp/tree/12e35064e0342d8be94341efe8768a4fcddb9f19
[bc-472]: https://github.com/logos-co/logos-basecamp/commit/6b6f2e89e67c2f0dff5bf51726e03aa96dd95f26
[bc-533]: https://github.com/logos-co/logos-basecamp/pull/533
[bc-qtallow]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/restricted/AllowedQtModules.h#L6-L29
[bc-one-proto]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/flake.nix#L15-L29
[bc-installed]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/flake.nix#L242-L277
[bc-restrict]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L103-L130
[bc-loadpolicy]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/CoreModuleManager.cpp#L96-L142
[bic-names]: https://github.com/logos-co/basecamp-installer-common/blob/b0b7c42cbedb4509339d99f98f433968b91987b6/src/LogosNames.cpp#L35-L53
[bc-claude-trust]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/CLAUDE.md#L134
[bc-standalone]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L152-L288
[bc-builtin]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L303-L318
[bc-dirs]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L321-L393
[int-9]: https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L355
[calling-3]: calling-official-modules.md#3-calling-a-dependency-per-language
[calling-6]: calling-official-modules.md#6-app-to-app-intents-handing-the-user-to-another-app
[calling-range]: calling-official-modules.md#1-metadatajson-fields-that-matter
[w-token]: https://github.com/logos-blockchain/logos-token-module/blob/b6bc57a36470cc60b4423145a9152940dd37a40a/flake.nix
[lp-d0d]: https://github.com/logos-blockchain/lez-programs/tree/d0db0a27bd5955343ae464af3f7e161391aaf32d
[lp-500]: https://github.com/logos-blockchain/lez-programs/pull/506
[b-040]: https://github.com/logos-co/logos-module-builder/releases/tag/0.4.0
[b-284]: https://github.com/logos-co/logos-module-builder/pull/284
[bui-flake]: https://github.com/logos-blockchain/logos-blockchain-ui/blob/98a371064f8fb7efcb4c3cc81e6454d5825d0ac3/flake.nix#L11-L13
[bui-flake-044]: https://github.com/logos-blockchain/logos-blockchain-ui/blob/d97e77a1da261eec5730ae6dbe26884628397163/flake.nix#L40-L43
[b-upper]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/flake.nix#L53-L62
[cfg-backend]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L251-L268
[cfg-provides]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/docs/configuration.md#L388-L522
[mk-outputs]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/mkLogosModule.nix#L1185-L1200
[mk-nim]: https://github.com/logos-co/logos-module-builder/blob/c1572d8fab858151e2547c752a856dc96215c290/lib/mkLogosModule.nix#L665-L712
[ll-gate]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L837-L898
[dep-gate]: https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/dependency_gate.h#L8-L24
[abi]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L52-L297
[abi-teardown]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_module_impl.h#L162-L190
[lp-h]: https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L739-L899
[glue-guards]: https://github.com/logos-co/logos-plugin-qt/blob/2d36a08819b8df36094036d02d130aa4bd3a6132/qt-host-generator/lidl_gen_cdylib_glue.cpp#L165-L195
[glue-unload]: https://github.com/logos-co/logos-plugin-qt/blob/2d36a08819b8df36094036d02d130aa4bd3a6132/qt-host-generator/lidl_gen_cdylib_glue.cpp#L670-L690
[cpp-unload-def]: https://github.com/logos-co/logos-cpp-sdk/blob/58c657375185b2768239d495ea8defab237b608e/cpp-generator/experimental/lidl_gen_cdylib.cpp#L1023
[cpp-unload-def-032]: https://github.com/logos-co/logos-cpp-sdk/blob/3bf5365c5412f89bbbf30e3f46237cd68cff0599/cpp-generator/experimental/lidl_gen_cdylib.cpp#L1055-L1062
[qml-deprecated]: https://github.com/logos-co/logos-view-module-runtime/blob/9b8201cc0f516c3b836e2099e6ba2b001023932d/src/LogosQmlBridge.cpp#L129-L144
[nim-gen-provider]: https://github.com/corpetty/logos-nim-sdk/blob/70c586e74acf33766a906b11e112ff103d0464eb/lidl-gen/gen.nim#L135-L185
[nim-head]: https://github.com/corpetty/logos-nim-sdk/tree/70c586e74acf33766a906b11e112ff103d0464eb
[lidl-optdeps]: https://github.com/logos-co/logos-lidl/commit/c0d9f9c
[lgpm-dev]: https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L1485-L1494
[lgpm-mismatch]: https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L1588-L1621
[lgpm-scan]: https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L777-L790
[lgpm-rel]: https://github.com/logos-co/logos-package-manager/releases/tag/0.3.1
[lgx-readme]: https://github.com/logos-co/logos-package/blob/4bdd9041ebfbd06c2b22134afdcd27fce8a43f3c/README.md
[pmui-local]: https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/PackageManagerBackend.cpp#L238-L245
[pmui-dialog]: https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/qml/PackageManager.qml#L425-L433
[pmui-approved]: https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/README.md#L62-L80
[m-lab-unload]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/docs/labbook/basecamp-sdk-skew-unload-callback.md
[m-lab-ui]: https://github.com/corpetty/muster/blob/fff01afa45c5a0ff1bd18a533e0a7bd90f51b65a/docs/labbook/nim-cdylib-modules-cannot-load-in-basecamp-sdk-skew.md
[m-flake-head]: https://github.com/corpetty/muster/blob/feeb09ae41575dba411f0a9be42255881c819d98/module/flake.nix#L24-L51

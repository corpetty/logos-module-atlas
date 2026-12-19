# Stack: Platform modules (bundled in Basecamp 0.4.2) + catalog utilities

**Pinned at:** Basecamp 0.4.2 (`12e3506`); accounts_ui 0.4.2 (`eac75c2`), app_manager_ui 1.0.0 (`7433d51`), capability_module 1.0.0 (`0edae0e`), intents_module 0.1.0 (`76b1901`), modules_state 0.1.0 (`726c4b7`), openmetrics 0.1.3 (`f32ba0b`), openmetrics_ui 0.1.1 (`70cf40c`), package_downloader 1.0.0 (`7a0131e`), package_manager 1.0.0 (`a1a5cab`), package_manager_ui 1.0.0 (`11ab473`), tor_module 0.2.2 (`eeee075`), tor_ui 0.2.1 (`1620103`).

What every Logos module runs next to. Basecamp 0.4.2 (tag `0.4.2` = `12e3506`, published 2026-12-11)
bakes eight packages into the app image. This doc covers seven of them, plus five catalog packages.
The eighth, `storage_module` (3.1.1 bundled, 3.2.0 in the catalog), is covered in `stacks/storage.md`.

- **package_manager** installs and uninstalls `.lgx` files locally and scans what is installed.
- **package_downloader** federates catalogs (`logos-repo.json` → `index.json`), resolves
  dependencies, and downloads and verifies `.lgx` files over HTTPS or Logos Storage. It does nothing
  until a consumer calls `start()`. Since `cd3a504`, `start()` no longer brings up the storage node.
  Since 0.4.2 (`7a0131e`) it also reports the names only Logos may publish under (`getLogosNames()`).
- **capability_module** mints the per-(caller, target) tokens that every inter-module call needs,
  and holds the access rules.
- **intents_module** (new in 0.4.0) routes requests that need a person (approve, choose, open) from
  the module that asks to the module that provides. Basecamp is its presenter.
- **modules_state** is the read-only, subscribable registry of module lifecycle state, fed by liblogos.
- **package_manager_ui** is the "Package Manager" app. Its backend now runs as a core module,
  `package_manager_ui_backend`. It provides `packages.show` and `packages.install` through
  `intents_module`.
- Catalog utilities:
  - **openmetrics**: Prometheus scrape endpoint.
  - **openmetrics_ui**: local Prometheus and Grafana.
  - **accounts_ui**: AccountLog identity app with its own key vault. It now publishes on LEZ.
  - **tor_module** and **tor_ui**: Arti in-process, new.

**Changes in Basecamp 0.4.2** (published 2026-12-11, [release notes](https://github.com/logos-co/logos-basecamp/releases/tag/0.4.2),
[compare](https://github.com/logos-co/logos-basecamp/compare/eb28eda...12e3506)). The SDK set is unchanged; the two installer apps,
package_downloader, `basecamp-installer-common` (`b0b7c42`) and `storage_module` (3.1.1) moved.
- **Only Logos may install under Logos's package names.** package_downloader's new `getLogosNames()`
  lists every package with a release in Logos's own index, and each of its apps' `<name>_backend`. The
  names are saved with the repositories and only grow
  ([package_downloader_impl.h#L54-L59](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L54-L59)).
  A package under one of those names, or whose `<name>_backend` is one, installs only if Logos's current
  key signed it. That holds from any catalogue or a local file, and for dependencies too
  ([LogosNames.cpp#L35-L53](https://github.com/logos-co/basecamp-installer-common/blob/b0b7c42cbedb4509339d99f98f433968b91987b6/src/LogosNames.cpp#L35-L53),
  [InstallTrust.cpp#L29-L33](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.cpp#L29-L33),
  [#643](https://github.com/logos-co/logos-basecamp/pull/643)). An unsigned release in Logos's own
  catalogue is refused like any other, as "In Logos's catalogue, but Logos hasn't signed this release
  yet", and a revoked signature as "Signed with an old Logos key that's no longer valid"
  ([installer-common#23](https://github.com/logos-co/basecamp-installer-common/pull/23)). A copy already
  installed is not removed. `storage_module` is no longer open to any publisher where Logos's
  catalogue lists it, as it does in every build Logos publishes
  ([InstallTrust.h#L89-L92](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.h#L89-L92)).
- **What installs today.** In the 2026-12-19 index, 74 of the 77 packages have a latest release signed
  with the current key, and so does every dependency they resolve to, so by this reading **74** install
  on 0.4.2. The other three are unsigned (`liblogos_rln_module` 0.12.0, `liblogos_lez_rln_module` 5.1.0
  and `logos_execution_zone` 1.0.0), and nothing else depends on them. On 2026-12-11 only 15 did: the
  signed re-releases of the rest, `signer_manager_module` 0.2.2 among them, came on 2026-12-14
  ([#167](https://github.com/logos-co/logos-modules-release/pull/167)–[#170](https://github.com/logos-co/logos-modules-release/pull/170)). `lez_core` 0.4.3, which the DEX pins exactly, was
  re-published signed that day under the same number, as a new archive with a different sha256. Worked
  out from the index and the source, **not run**.
- **A developer build for your own builds of Logos's apps.** At tag `0.4.2`,
  `nix run .#bin-bundle-dir-dev-portable` builds a Basecamp that installs packages under these names
  whoever signed them, with its own data folder; Settings → Dashboard says which build runs
  ([release notes](https://github.com/logos-co/logos-basecamp/releases/tag/0.4.2)).
- **Sandbox.** Apps can no longer hand a file or link to the operating system: `Qt.openUrlExternally`
  is refused for every QML engine in Basecamp's process ([#639](https://github.com/logos-co/logos-basecamp/pull/639)).
  Two ways for an app's `qmldir` to get a native plugin loaded, Unicode spaces and links, are closed
  ([#642](https://github.com/logos-co/logos-basecamp/pull/642)).
- **Installer apps.** App Manager marks what an app would install under Logos's names, as the install
  dialog does. Both apps retry a first catalogue load that fails, and wait up to 130 s for it (60 s over
  Logos Storage, then 60 s over HTTP). Package Manager says "Couldn't reach the repositories" and shows
  each index's source. A fresh Windows install can read the catalogue (libcurl with Schannel). A download
  over Logos Storage now waits 10 s for the storage node, not 90 s.
- Smaller fixes: dialogs open centred and scroll in a short window, the first install's dialog waits for
  the catalogue, switching apps no longer rebuilds the sidebar, and an app's details open at the top.

**Changes in Basecamp 0.4.1** (eight commits on 0.4.0, [compare](https://github.com/logos-co/logos-basecamp/compare/4ae39f3...eb28eda)).
Of the bundled modules only the two installer apps moved. The rest is in the app:
- **A new Logos signing key, and the old one is revoked because it leaked.** Basecamp now locks
  `basecamp-installer-common` `2d471bf`, whose `logosKeys()` lists the new key and revokes the old one
  ([Trust.cpp#L16-L26](https://github.com/logos-co/basecamp-installer-common/blob/2d471bfa94e1f4a82e48cb4f568c627563c8942e/src/Trust.cpp#L16-L26), [#615](https://github.com/logos-co/logos-basecamp/pull/615)). A package signed with the
  revoked key counts as a failed signature: the install dialog marks it invalid and offers only Cancel,
  unless the package is already installed ([Trust.cpp#L436-L472](https://github.com/logos-co/basecamp-installer-common/blob/2d471bfa94e1f4a82e48cb4f568c627563c8942e/src/Trust.cpp#L436-L472)).
  Nine versions in the catalog (index 2026-12-19T10:20Z) carry the revoked key. On 0.4.1 that blocked a
  fresh install of the DEX, token and oracle packages, whose latest
  releases were signed. On 2026-12-04, the day 0.4.1 shipped, the DEX and token were re-released unchanged and unsigned
  (`amm_module`/`amm_ui` 0.3.1, `token_module`/`token_ui` 0.1.1,
  [lez-programs#500](https://github.com/logos-blockchain/lez-programs/pull/500)), so they install after the
  unsigned warning. `oracle_module` could not be newly installed until 0.1.1 (2026-12-14), signed with the new key. The first releases signed with the
  new key came on 2026-12-08 (`blockchain_ui` 0.4.2, `membership_allocation_module` 0.1.0) and 2026-12-10
  (`delivery_module`, `chat_module`, `chat_ui` and `delivery_demo` 0.4.1, `openmetrics_ui` 0.1.1). 0.4.1 trusts
  that key, unless the user deleted Logos from the keyring. Basecamp 0.4.0 knows only the old key, so there the same packages should
  show as an untrusted publisher copying Logos's name ([0.4.0's Trust.cpp#L16-L23](https://github.com/logos-co/basecamp-installer-common/blob/bd00a22e549a1bac940ee5e3c3b4830f1ad09774/src/Trust.cpp#L16-L23)). All of this was read from the source and
  **not run**. The catalog's `logos-repo.json` now trusts only the new key
  ([e960992](https://github.com/logos-co/logos-modules-release/commit/e960992cd4347d3ee847dcbb789884aae0c6bf8f)).
- **Apps may import only allowlisted Qt QML modules:** `QtQuick`, `QtQml` and `QtCore` (with their
  submodules), `QML`, `Qt.labs.folderlistmodel` and `Qt.labs.qmlmodels`
  ([AllowedQtModules.h#L18-L29](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/restricted/AllowedQtModules.h#L18-L29), [#609](https://github.com/logos-co/logos-basecamp/pull/609)).
  Any other Qt module is "not installed", whether a file imports it or `Qt.createQmlObject` does, and
  the app no longer ships QtWebView or QtWebEngine. Of the release's 27 `ui_qml` apps (25 in the
  catalog, two bundled) only `openmetrics_ui` 0.1.0 was affected: its embedded browser builds a
  `WebView` at run time, so on 0.4.1 it falls back to "embedded browser unavailable"
  ([Main.qml#L110-L116](https://github.com/logos-co/openmetrics-ui/blob/d21264d0acd6b698957f4a9e161e78d66d0d4e1e/src/qml/Main.qml#L110-L116)).
  0.1.1 drops the embedded view. The others import only allowlisted modules outside their tests
  (checked by grep at each pinned commit).
- **App Manager and Package Manager say why a version can't be installed** ("Can't upgrade", "Not
  available", and the reason) instead of offering an action that Basecamp's dialog then refused
  ([app_manager_ui 0affd87](https://github.com/logos-co/logos-app-manager-ui/commit/0affd87),
  [package_manager_ui ce1e3c6](https://github.com/logos-co/logos-package-manager-ui/commit/ce1e3c6),
  [#595](https://github.com/logos-co/logos-basecamp/issues/595)). Links below at their 0.4.0 commits point at files 0.4.1 did not change.
- Smaller fixes: the welcome page says when an app can't upgrade ([#604](https://github.com/logos-co/logos-basecamp/pull/604)), and a dragged
  tab lands where it is dropped ([#607](https://github.com/logos-co/logos-basecamp/pull/607)).

**Changes since Basecamp 0.3.2** (`f2fae63`), in 0.4.0:
- **Source changes.** `capability_module` (`1a1b8b5` → `0edae0e`) and `modules_state` (`c70da49` →
  `726c4b7`) changed only CI and doctests. `package_manager` (`4c5fa07` → `a1a5cab`) only relocked
  lgpm. The behaviour changes are in four places:
  - lgpm (`4771a64` → `88fd48e`): integrity is checked under every policy.
  - lgpd (`a539fbb` → `a1ba781`): `usableSources`, concurrent fetches, and only the package asked
    for is downloaded.
  - `package_downloader` (`7b0ca8b` → `cd3a504`): storage-node gating, `startStorage()`, storage
    state.
  - Basecamp itself.
- **What Basecamp 0.4.0 adds:**
  - It loads and claims `intents_module` first.
  - Only Basecamp and its two installer backends may call `package_manager` and
    `package_downloader`.
  - It confirms every install itself and the backend installs only what was approved. The gated
    `request*` flow is unused.
  - It keeps a publisher keyring seeded with the Logos key.
  - It re-hashes installed packages before loading them.
  - Its own names are reserved.
  - The download source is chosen at onboarding.
  - Whatever an update stopped is started again afterwards.
  - App backends can run as core modules: `"backend": "module"` gives `<app>_backend`, restricted
    to its view.
  - App Manager is now an app of its own.

Revs: bundled modules come from Basecamp's 0.4.0 `flake.lock`, catalog modules from `registry.json`
(generated 2026-12-02 from the default-catalog index). Libraries followed, as Basecamp 0.4.0 locks
them:
- `logos-package-downloader@a1ba781` (lgpd, inside `package_downloader`)
- `logos-package-manager@88fd48e` (lgpm, inside liblogos and `package_manager`)
- `logos-liblogos@af19e51`
- `logos-protocol@9d59f5d`, liblogos's pin, unchanged
- `basecamp-installer-common@bd00a22`, the install pipeline and trust judge that Package Manager,
  App Manager and Basecamp share

## Modules

| module | type | role | holds keys? | depends on | version / rev |
|---|---|---|---|---|---|
| `package_manager` | core | local install, scan, dependency walks, signature policy + keyring; integrity check on every install | trusted *public* signer keys (keyring dir) | — | 1.0.0, bundled `logos-package-manager-module@a1a5cab` |
| `package_downloader` | core (`concurrency: multi`) | repositories, merged catalog, resolve, verified download; storage node on demand; idle until `start()` | no | optional: `storage_module`, `modules_state` | 1.0.0, bundled `logos-package-downloader-module@7a0131e` |
| `capability_module` | core | token broker; access-rule store | per-module auth tokens (via host services) | — | 1.0.0, bundled `logos-capability-module@0edae0e` |
| `intents_module` | core (single dispatch) | broker for person-mediated requests: registry of `uses`/`provides`, pending → chooser → delivery → result for the requester alone | no (a presenter secret in memory) | — (apps bind its contract, never depend on it) | 0.1.0, bundled `logos-intents-module@76b1901` |
| `modules_state` | core (`concurrency: single`) | lifecycle registry + `module_state_changed` | no | — | 0.1.0, bundled `logos-modules-state-module@726c4b7` |
| `package_manager_ui` | ui_qml, `"backend": "module"` | Package Manager app; backend `package_manager_ui_backend` | no | `package_manager`, `package_downloader` | 1.0.0, bundled `logos-package-manager-ui@11ab473` |
| `app_manager_ui` | ui_qml, `"backend": "module"` | App Manager app (apps: install, upgrade, remove); provides `apps.install`, `apps.search` | no | `package_manager`, `package_downloader` | 1.0.0, bundled `logos-app-manager-ui@7433d51` |
| `openmetrics` | core | OpenMetrics `/metrics` HTTP endpoint scraping listed modules | no | interface dep `metrics_source` | catalog 0.1.3 (`openmetrics-module@f32ba0b`) |
| `openmetrics_ui` | ui_qml, `"backend": "module"` | "Metrics": finds every module with metrics, runs local Prometheus + Grafana; backend `openmetrics_ui_backend` | no (Grafana `admin`/`admin`) | `openmetrics` | catalog 0.1.1 (`openmetrics-ui@70cf40c`), released 2026-12-10 |
| `accounts_ui` | ui_qml, `"backend": "module"` | create/import/observe Logos accounts, publish AccountLogs to the LEZ account registry; backend `accounts_ui_backend` | **yes**: scrypt-sealed vault, one file per account | `lez_core`, `libp2p_module` | catalog 0.4.2 (`logos-accounts-ui@eac75c2`); darwin-arm64, linux-amd64, linux-arm64 only |
| `tor_module` | core (rust cdylib, `concurrency: single`) | Arti in-process: HTTP over IPC per caller, loopback SOCKS port (on by default, 127.0.0.1:9250); management gated to the Tor app's backend, `tor_ui_backend` | no keys (Arti guard state + directory cache only) | — | catalog 0.2.2 (`logos-tor-module@eeee075`) |
| `tor_ui` | ui_qml, `"backend": "module"` | Tor app: status, apps using Tor, usage, SOCKS toggle, Reconnect, Forget Tor's data, log; provides `tor.manage` through intents_module; backend `tor_ui_backend` | no | `tor_module ~0.2.1` | catalog 0.2.1 (`logos-tor-ui@1620103`) |

Bundled list: [flake.nix#L268-L277](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/flake.nix#L268-L277)
(`installedDistributed`: package_manager, package_downloader, capability_module, intents_module,
modules_state, package_manager_ui, app_manager_ui, storage_module). The standalone (`--module`) build
bundles only package_manager, capability_module, intents_module and modules_state
([L289-L298](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/flake.nix#L289-L298)).
`json_rpc_bridge` is gone from the catalog repo (see Gotchas).

## Where things live (Basecamp 0.4.0)

| path | contents | source |
|---|---|---|
| `<app>/../modules`, `<app>/../plugins` | **embedded** (read-only) core modules / UI plugins: the bundled eight | [LogosBasecampPaths.h#L114-L127](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/LogosBasecampPaths.h#L114-L127) |
| `<base>/modules`, `<base>/plugins` | **user**-installed packages | [L70-L79](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/LogosBasecampPaths.h#L70-L79) |
| `<base>/set-aside/` | copies of Basecamp's own apps found in the user dirs, moved out before anything loads | [L81-L86](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/LogosBasecampPaths.h#L81-L86) |
| `<base>/keyring/` | the trusted publishers (package_manager's keyring), seeded with the Logos key (the new one since 0.4.1) | [PackageCoordinator.cpp#L2704-L2711](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L2704-L2711) |
| `<base>/module_data/<module>/<instanceId>/` | each module's `instancePersistencePath()` (e.g. `repositories.json`, Tor's `arti/`) | [app/main.cpp#L538-L540](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L538-L540) |
| `<base>/onboarding.ini`, `<base>/themes/` | first-run state (the download source choice), installed themes | [OnboardingState.cpp#L13](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/OnboardingState.cpp#L13) |
| `<base>/logs/`, `<base>/config.yaml` | session logs (module hosts' stderr included) | README |

`<base>` is Qt `AppDataLocation`: `~/.local/share/Logos/LogosBasecamp` on Linux,
`~/Library/Application Support/Logos/LogosBasecamp` on macOS. Non-portable builds append `Dev`, and
0.4.2's developer build `DevPortable`. `LOGOS_USER_DIR` or `--user-dir` overrides it ([L40-L68](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/LogosBasecampPaths.h#L40-L68)).
Standalone mode (`--module`) defaults to `./.logos-basecamp-dev` instead.
On startup Basecamp gives `package_manager` the user directories and sets its keyring folder
([PackageCoordinator.cpp#L200-L204](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L200-L204)).

```mermaid
flowchart TB
  subgraph Host["Basecamp process (liblogos + shell)"]
    CORE["liblogos core<br/>module_manager"]
    SHELL["PackageCoordinator<br/>+ IntentsModuleHost (presenter)<br/>+ QML IntentBroker"]
  end
  CORE -->|"loads first, grants host services"| CAP["capability_module"]
  CORE -->|"snapshot + note_transition"| MS["modules_state"]
  SHELL -->|"registerRestriction: package_* only to core + installer backends; app backends only to their view"| CAP
  ANY["any module"] -->|"requestModule (automatic in SDK)"| CAP
  CAP -->|"push token"| TGT["target module"]
  SHELL -->|"claim, declare_shell, set_installed, next_work/answer"| INT["intents_module"]
  PMB["package_manager_ui_backend"] -->|"request basecamp.packages.confirm_*"| INT
  INT -.->|"deliver work item: confirm dialog"| SHELL
  INT -->|"deliver packages.show / packages.install"| PMB
  PMB -->|"start / getCatalog / resolve / downloadPinned"| PD["package_downloader"]
  PMB -->|"verifyPackage / inspectPackage / installPlugin / uninstallPackage"| PM["package_manager"]
  SHELL -->|"dirs, keyring, events"| PM
  SHELL -->|"start(), startStorage() once onboarding chose"| PD
  PD -->|"HTTPS"| GH[("logos-repo.json<br/>index.json<br/>.lgx releases")]
  PD -->|"logos:network:cid"| ST["storage_module"]
  PD -->|"is_ready(storage_module)"| MS
  MS -.->|"module_state_changed"| ANY
```

---

## Catalog / repository model

**Identity card.** A repository *is* the URL of its `logos-repo.json`, which holds
`{schemaVersion, name, displayName, description, homepage, indexUrl, trustedSigners[], includesUrl?}`.
The default catalog's card ([logos-repo.json](https://github.com/logos-co/logos-modules-release/blob/e960992cd4347d3ee847dcbb789884aae0c6bf8f/logos-repo.json#L1-L11)):
name `logos-modules-official`, `indexUrl`
`https://github.com/logos-co/logos-modules-release/releases/download/index/index.json`.
`trustedSigners` holds one DID, the official Logos release key. Since `e960992` (2026-12-03) that is
the new key. From `ecf12ae` (2026-10-20) until then it was the key that leaked, now revoked. Basecamp
0.4.1 and 0.4.2 ship the same pair: the new key as "Logos" and the old one revoked
([installer-common Trust.cpp#L16-L26](https://github.com/logos-co/basecamp-installer-common/blob/b0b7c42cbedb4509339d99f98f433968b91987b6/src/Trust.cpp#L16-L26)).

**The default repo URL is compiled into lgpd**:
`https://raw.githubusercontent.com/logos-co/logos-modules-release/refs/heads/main/logos-repo.json`
([package_downloader_lib.cpp#L61-L62](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/src/package_downloader_lib.cpp#L61-L62)).
It is always present unless the user disables it (`defaultDisabled`) or removes it (`defaultRemoved`).
It is never written to the config ([spec.md#L77-L124](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/docs/spec.md#L77-L124)).

**Index** (`index.json`, schemaVersion 2): `{schemaVersion, repositoryName, generatedAt,
packages: [{name, versions: [...]}]}`. Each version is `{releasedAt, publisherRef, url, urls[],
size, sha256, rootHash, manifest, icon?, signature?}`. `manifest` is the package's `manifest.json`
(`name, version, type, category, main{variant: file}, dependencies, hashes{root, variants,
variants/<v>}, manifestVersion, view?, provides?…`).

The 2026-12-19T10:20Z snapshot has 77 packages and 317 versions:
- 164 versions add `logos:<network>:<cid>` URLs: 160 on `logos.dev` and 147 on `logos.test`.
- 107 versions carry a `signature`. 98 are by the new Logos key: every version published from
  2026-12-08 on (blockchain_ui 0.4.2, membership_allocation_module 0.1.0, the five of 2026-12-10, the 30
  of 2026-12-11, the 38 of 2026-12-14, the five of 2026-12-15, the four of 2026-12-17 and the 13 of 2026-12-18), and `lez_core` 0.4.3, re-published signed on 2026-12-14. Nine
  are by the revoked one: delivery_module 0.3.3, blockchain_module 0.3.4, blockchain_ui 0.3.5, eth_rpc_ui
  0.1.1, token_module and token_ui 0.1.0, oracle_module 0.1.0, and amm_module and amm_ui 0.3.0.
- 72 packages' latest releases are signed, all with the new key. The other three are unsigned:
  `liblogos_rln_module` 0.12.0, `liblogos_lez_rln_module` 5.1.0 and `logos_execution_zone` 1.0.0.
  Basecamp 0.4.0's release notes acknowledged unsigned packages ("Packages aren't signed yet"). The AMM
  and token packages' latest releases were re-released unsigned on 2026-12-04, because Basecamp 0.4.1
  treats the revoked signatures as failed (above), and signed again on 2026-12-11 and 2026-12-14.
- **Basecamp 0.4.2 refuses unsigned and revoked releases** under a Logos name (above), so 72 packages
  install there today. That is why the releases since 2026-12-10 exist: on 2026-12-10 the catalog merged
  new versions of 63 packages for Jenkins to build and sign, "for Basecamp 0.4.2", and all of them are
  now published ([#167](https://github.com/logos-co/logos-modules-release/pull/167), [#168](https://github.com/logos-co/logos-modules-release/pull/168),
  [#169](https://github.com/logos-co/logos-modules-release/pull/169), [#170](https://github.com/logos-co/logos-modules-release/pull/170)).

**Publishing pipeline** (`logos-co/logos-modules-release`, [README#L143-L181](https://github.com/logos-co/logos-modules-release/blob/23241a0c9721534c652a91b0ef2ae2e3ee0ec0bb/README.md#L143-L181)):
each module is a git submodule. On every merge to `main` a Jenkins pipeline releases any
`metadata.json` version not yet published, so **the version bump is the trigger**. It builds
linux-amd64, linux-arm64, darwin-arm64 and, for modules whose flake targets it, windows-x86_64
([combined.Jenkinsfile#L7-L16](https://github.com/logos-co/logos-modules-release/blob/23241a0c9721534c652a91b0ef2ae2e3ee0ec0bb/ci/combined.Jenkinsfile#L7-L16)), merges them into one `.lgx`, signs it with the Logos
key, and publishes release `<name>-v<version>` with the `.lgx` and a `sidecar.json`.

While Jenkins is down, a "temporary" GitHub Actions fallback publishes the same release
**unsigned**, because the key exists only in Jenkins. A version already published is skipped, so an
unsigned fallback release stays unsigned until someone re-releases it. Jenkins is running again:
the releases of 2026-12-08 and 2026-12-10 are signed and were published by `logos-infra-bot`, where the
fallback's are by `github-actions[bot]`. The README says to re-release every fallback version once Jenkins
is back. Because a published version is skipped, a re-release needs a new version number: on 2026-12-10
`delivery_module` 0.4.1 republished 0.4.0's code, signed, and `chat_module` 0.4.1 did the same for its
0.4.0. Most of the 30 versions of 2026-12-11 are the same kind of re-release.

The rolling `index` release is regenerated on each published release, by dispatch, and every 6 h
([rebuild-index.yml#L14-L26](https://github.com/logos-co/logos-modules-release/blob/7e2acd3e696c93e54dd0ba29849e3792b61e92d6/.github/workflows/rebuild-index.yml#L14-L26)).
The index still lists every release that exists: the snapshot carries `blockchain_module` 0.0.999.
A version disappears only if its GitHub release is deleted.

**Merging** ([spec.md#L125-L272](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/docs/spec.md#L125-L272)):
- A failure in one repo is recorded as `resolveError` and that repo is skipped.
- `includesUrl` lets a catalog draw from others: depth ≤ 4, ≤ 32 catalogs, cycle-checked.
- Merging happens within a configured repo, never across two.
- Versions sort newest-first by SemVer.
- Since lgpd `a1ba781`, repositories and their indexes are fetched concurrently, at most 8 at a time.

**Download source**: `any` (Logos Storage first, then HTTPS; the default), `logos`, or `http`,
persisted with the repositories.
- Each catalog version now carries `usableSources`, which keeps `logos` only when the storage node
  runs on the network of one of the version's `logos:` URLs (lgpd `5c9ed0f`). The catalog follows
  the node's network, and `catalogChanged` fires when `storage_module` comes or goes.
- At `cd3a504`, `package_downloader.start()` loads the config and watches `storage_module`, but
  **does not start the node**. The node starts in two ways:
  - The first download from a `logos:` URL starts it and waits up to 10 s (90 s before 0.4.2).
  - `startStorage()` starts it now, or once `storage_module` is ready, and again whenever it comes
    back, until `stop()`.
- Under `http` the node is never started, and `startStorage()` is refused. A source set before
  `start()` is held and saved by `start()`
  ([impl.h#L61-L118](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L61-L118),
  [impl.cpp#L316-L449](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.cpp#L316-L449)).
- The node start is still `isRunning` → `loadConfigOrDefault` → `init` → `start`, and treats
  `init == false` with a successful `start` as "someone else's node"
  ([storage_node.cpp#L23-L77](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/storage_node.cpp#L23-L77)).

**What Basecamp 0.4.0 does with the download source:**
- It starts the downloader as soon as it is loaded, then calls `startStorage()`, unless first-run
  onboarding has yet to choose the source ("Logos Storage or GitHub"). In that case nothing starts
  until the choice, which is saved before `start()`
  ([PackageCoordinator.cpp#L321-L369](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L321-L369),
  [L1978-L2018](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L1978-L2018)).
- Switching to `http` unloads `storage_module` when nothing else loaded uses it. Switching back
  reloads it ([L1928-L1965](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L1928-L1965),
  [L2074-L2096](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L2074-L2096)).

`stacks/storage.md` covers the node side.

## Install & variant model

1. **Resolve.** `resolveDependencies(depsJson, installedJson)` returns install-ordered
   `{name, version, rootHash, repositoryUrl, url, topLevel}`. An `{error, name}` entry stops the plan.
   - Ranges are an npm/Cargo subset (`^`, `~`, comparators, `x`, `||`): [spec.md#L325-L391](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/docs/spec.md#L325-L391).
   - Transitive deps already satisfied on disk are omitted. Top-level ones never are.
   - Optional dependencies come back as offers. An installed optional that no catalog lists (an
     embedded module) is offered as `installedOnly`
     ([package_downloader_lib.cpp#L3065-L3078](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/src/package_downloader_lib.cpp#L3065-L3078)).
2. **Download + verify.** The download is checked for:
   - structure;
   - `rootHash` against the file's manifest root;
   - manifest fields (`name, version, main, dependencies, type`);
   - the signer DID, *if advertised*.

   A facet with nothing advertised is skipped. Trust in the signer is **not** checked here
   ([spec.md#L274-L323](https://github.com/logos-co/logos-package-downloader/blob/a1ba7810feee1c352bc1cef33f378d14f66104ab/docs/spec.md#L274-L323)).
   Since lgpd `d315164` a download is only the package asked for. Files go to a private per-user
   staging dir, `<temp>/lgpd-<uid>`.
3. **Install.** `package_manager.installPlugin(path, skipIfNotNewer, source)` does five things:
   - It checks the package's content hashes **under every signature policy**. Before lgpm
     `5136169`, which `88fd48e` includes, the `none` policy skipped this.
   - It extracts the variant matching this build.
   - It re-checks the staged tree as the host will at launch.
   - It refuses a package that ships files the installer reserves (`manifest.json`, `manifest.sig`,
     `variant`, `.lgpm-source`).
   - It applies the signature policy, writes to the *user* dir, and emits `corePluginFileInstalled`
     / `uiPluginFileInstalled`
     ([package_manager_lib.cpp#L367-L405](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L367-L405),
     [L480-L488](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L480-L488),
     [L1626-L1669](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L1626-L1669)).

   The policy defaults to `warn`, and Basecamp 0.4.0 still sets none. Trust is judged by Basecamp
   in its dialog instead (below). Basecamp rescans on install. The module still has to be
   **loaded** before anyone can call it (see [Module lifecycle in Basecamp](#module-lifecycle-in-basecamp)).
4. **Launch-time integrity (Basecamp 0.4.0).** Before Basecamp loads anything from the user dirs,
   it re-hashes the package's files against the manifest lgpm wrote, and checks the signature for a
   signed one. A package edited after install is refused with a notice
   ([InstalledIntegrity.h#L8-L16](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstalledIntegrity.h#L8-L16)).
   The core starts `capability_module` and `modules_state` itself. If the copy of either that would
   run is user-installed and fails this check, the whole user modules dir is left out for that
   session ([main.cpp#L499-L532](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L499-L532)).
   This catches corruption and edits. It is not a defence against a process that can write the
   user's files, which can rewrite the manifest too.

**Variants.** Package variant keys are `darwin-arm64`, `linux-amd64`, `linux-arm64` and
`windows-x86_64`, each with its own `main`. A **dev** build of lgpm/liblogos accepts only
`<host>-dev`. A **portable** build accepts only `<host>`
([package_manager_lib.cpp#L1473-L1495](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L1473-L1495)).
Catalog releases are portable, so a `nix build` (dev) Basecamp cannot install catalog packages.
Since lgpm `7e92976` the error says so ("This is a dev build, which installs only '-dev' variants…",
[L1608-L1620](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L1608-L1620)).
Use a release or AppImage build, or `nix build .#lgx` locally for dev builds.

**Embedded vs user.**
- Embedded packages cannot be uninstalled. Upgrading one installs the new version into the user dir.
- Scans keep the **newest version** of each name, and the user copy wins a tie
  ([package_manager_lib.cpp#L776-L778](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L776-L778),
  [L841-L844](https://github.com/logos-co/logos-package-manager/blob/88fd48e985fb566b2dfd50b1a5b69b3264a7125e/src/package_manager_lib.cpp#L841-L844)).
- Basecamp 0.4.0 adds three rules
  ([InstallTrust.cpp#L14-L91](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.cpp#L14-L91),
  [README#L303-L311](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L303-L311)):
  - **Built-in apps.** `package_manager_ui`, `app_manager_ui` and their `_backend`s never install,
    whoever signed them. A copy found in the user dirs is moved to `set-aside/` at startup.
  - **Identity names.** `core`, `core_service`, `main_ui` and `logos_link` never install.
  - **Reserved names.** Every other bundled module, the two installer backends, `intents_module`,
    and `<app>_backend` for any installed or planned app may come only from a package signed by
    Logos. `storage_module` is the exception: it is the one bundled module any publisher may
    replace (`updatableBundledModules()`). It is also the only bundled module the catalog
    carries, so in practice it is the only one that can be updated outside a Basecamp release.
  - **0.4.2 adds Logos's names.** Any name in Logos's catalogue, and any `<name>_backend` there, is
    Logos-only too, `storage_module` included wherever Logos's catalogue lists it
    ([InstallTrust.cpp#L14-L59](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/utils/InstallTrust.cpp#L14-L59)).

**Confirmation and installing what was approved** (replaces 0.3.2's gated flow).
- `package_manager` still has `requestInstall` / `requestUninstall` / `requestUpgrade` /
  `requestMultiUninstall`, `ackPendingAction` (3 s) and `confirm*` / `cancel*`. Its source is
  unchanged ([package_manager_impl.h#L101-L166](https://github.com/logos-co/logos-package-manager-module/blob/a1a5caba057fb55eb0b69efa0b18047c10ffbe47/src/package_manager_impl.h#L101-L166)).
  Neither Basecamp 0.4.0 nor Package Manager calls them any more. Instead:
  1. Package Manager's or App Manager's backend asks `basecamp.packages.confirm_install` /
     `confirm_upgrade` / `confirm_uninstall` through `intents_module`
     ([PackageManagerBackend.cpp#L130-L175](https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/PackageManagerBackend.cpp#L130-L175)).
     Only those two backends may ask. Basecamp declares the three intents `restricted` to them
     ([DefaultApps.h#L41-L55](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/interfaces/DefaultApps.h#L41-L55)).
  2. Basecamp draws one dialog: what the change brings or removes, who signed each package
     (trusted, untrusted, unsigned, unknown, invalid), and which running apps it stops.
     - A package signed by a publisher not yet trusted gets "Trust & install", which adds that key
       to the keyring.
     - A package that is damaged, wrongly signed, under a reserved name, or replacing a copy signed
       by someone else is blocked or flagged
       ([installer-common Trust.h](https://github.com/logos-co/basecamp-installer-common/blob/bd00a22e549a1bac940ee5e3c3b4830f1ad09774/include/logos/installer/Trust.h)).
  3. Basecamp answers with an **approval**. For a catalog release it is a `plan`, each row pinned to
     `{name, version, rootHash, repositoryUrl, signer?, sha256?}`. For a local `.lgx` it is a
     `file` (`{rootHash, signer, sha256}`), and for an uninstall the `names`.
  4. The backend's installer (basecamp-installer-common) does exactly that and nothing else
     ([Approval.h](https://github.com/logos-co/basecamp-installer-common/blob/bd00a22e549a1bac940ee5e3c3b4830f1ad09774/include/logos/installer/Approval.h),
     [Installer.cpp#L253-L510](https://github.com/logos-co/basecamp-installer-common/blob/bd00a22e549a1bac940ee5e3c3b4830f1ad09774/src/Installer.cpp#L253-L510)):
     - `downloadPinned` for each row, then a private copy of each file;
     - `verifyPackage` / `inspectPackage` / SHA-256 checked against the plan;
     - `installPlugin`, or `uninstallPackage` for an uninstall.
- One change runs at a time, in the order asked. A request made meanwhile is put to Basecamp at
  once and waits as Queued.
- The install dialog still lists the subject's optional packages, and available ones still start
  **checked**
  ([PackageCoordinator.h#L587-L592](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.h#L587-L592),
  [OptionalDependencyPreview.h#L215-L220](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/OptionalDependencyPreview.h#L215-L220)).
  On Basecamp 0.3.2, installing `monero_wallet_backend` this way took 4 packages and about 51 s,
  `monerod_module` included ([#6](https://github.com/corpetty/logos-module-atlas/issues/6)).
  `logosctl package install` does not install optionals.
- Core modules an update had to stop are started again once it ends
  ([PackageCoordinator.cpp#L2608-L2672](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L2608-L2672)).

---

## Capability / permission model

**Tokens.** Every module-to-module call carries a per-(caller, target) token. The SDK fetches one
automatically on the first call: `lp_client_create` "dials `capability_module` transparently the
first time a target requires a token" ([logos_protocol.h#L427-L447](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L427-L447)).

`capability_module.requestModule(fromModuleName, moduleName)` works like this
([capability_module_impl.cpp#L60-L167](https://github.com/logos-co/logos-capability-module/blob/0edae0eed8f7475f8e48e0202388f968865b2736/src/capability_module_impl.cpp#L60-L167)):
- Identity is the RPC caller document (`logos::currentCaller()`; the host is `"core"`). The
  `fromModuleName` argument is ignored.
- It refuses unnamed callers, unknown targets, denials by a registered rule, and unreachable
  targets, returning `""`.
- Otherwise it mints a UUID and pushes it to the target with a 3 s timeout.

Its two privileges come from `"host_services": ["token_registry", "token_delivery"]`, which the
host grants to this module alone ([metadata.json#L33-L36](https://github.com/logos-co/logos-capability-module/blob/0edae0eed8f7475f8e48e0202388f968865b2736/metadata.json#L33-L36)).
A token proves *who* is calling; it is not a permission. None of this changed at `0edae0e`.

**Access rules.** `registerRestriction(authToken, targetModule, allowedCallers)` is accepted only
with the core or capability_module token ([cpp#L169-L204](https://github.com/logos-co/logos-capability-module/blob/0edae0eed8f7475f8e48e0202388f968865b2736/src/capability_module_impl.cpp#L169-L204)).
A target with no registered rule is **unrestricted**: it fails open (`TODO(access-policy)` at
[cpp#L117-L130](https://github.com/logos-co/logos-capability-module/blob/0edae0eed8f7475f8e48e0202388f968865b2736/src/capability_module_impl.cpp#L117-L130)).
Rules come from two places.

1. **liblogos's access policy.** liblogos registers rules only when given a policy with
   `"mode": "enforce"`. It then derives, for each loaded target, the allowed callers: the target's
   loaded dependents (optional ones included, and still-loading ones), plus `core` and
   `core_service`
   ([liblogos README#L173-L216](https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/README.md#L173-L216),
   [module_manager.cpp#L466-L504](https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L466-L504)).
2. **Basecamp 0.4.0's own rules, registered directly whatever the policy.**
   - **`package_manager` and `package_downloader`** may be called only by `core`,
     `package_manager_ui_backend` and `app_manager_ui_backend`.
     - The rule goes in before either loads. If `capability_module` refuses it, Basecamp refuses to
       load the module.
     - Under `enforce`, the same rule is added to the policy for each of them the policy doesn't
       name.
     - Sources: [main.cpp#L103-L130](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L103-L130),
       [L299-L302](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L299-L302),
       [L609-L642](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L609-L642),
       [DefaultApps.h#L133-L142](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/interfaces/DefaultApps.h#L133-L142).
     - Any other module calling them gets `access policy denies '<caller>' -> 'package_manager'`
       ([README#L439-L449](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L439-L449)).
       The README names only Package Manager's backend, but the code also lets in App Manager's.
   - **An app's backend module** (`"backend": "module"`, registered as `<app>_backend`) may be
     called only by its own view, `core`, and `intents_module`. The rule goes in before the core
     can start the backend
     ([PluginLoader.cpp#L567-L584](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L567-L584)).

**How the two combine:**
- **Basecamp 0.4.0 default: no policy.** Any loaded module may call any other, *except* the targets
  Basecamp restricts above ([main.cpp#L542-L567](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L542-L567)).
- **Opting in.** Use `--access-policy enforce`, a JSON file path, inline JSON, or env
  `LOGOS_ACCESS_POLICY`. `restrictions.<target>.allowedCallers` replaces the derived list.
  - `ui_qml` apps are not tracked as dependents, so under `enforce` they are denied their own
    backends unless listed.
  - For a `"backend": "module"` app, Basecamp puts the view-only rule back when the view connects
    ([README#L451-L499](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/README.md#L451-L499)).
  - Under `enforce` every request and delivery through `intents_module` is refused, because they
    are not dependency edges.
- `capability_module`, `core` and `core_service` are never restricted as targets.
- The `capabilities` array in `metadata.json` (e.g. `["plugin_installation"]`) is descriptive. No
  enforcement of it was found in liblogos `af19e51` or Basecamp 0.4.0.

**Ungated, high-impact methods.** Under Basecamp 0.4.0's default, `package_manager` and
`package_downloader` are no longer among them. They were in 0.3.2: `installPlugin`,
`uninstallPackage`, `setSignaturePolicy("none")`, `addTrustedKey`, `setUser*Directory`,
`addRepository`, `setDownloadSource`.

Still reachable by any loaded module:
- every catalog module that sets no rule of its own, such as `storage_module`'s
  `stop`/`destroy`/`remove`;
- `tor_module.request`;
- `lez_core`'s signing calls (see the blockchain doc).

Outside Basecamp, under the `logoscore` daemon, Basecamp's rules do not exist. Whether the daemon
registers equivalents was not checked here.

**App-to-app intents (the QML path).** This is a separate, Basecamp-owned mechanism for `ui_qml`
apps' screens. Apps declare `provides` / `uses` in `metadata.json`; see the Basecamp repo's
`docs/app-to-app-intents.md` §1–8.
- A request must be declared in the caller's `uses` as **objects** (`[{"intent": "packages.install"}]`).
  A bare string array is silently ignored.
- Before every request Basecamp asks "Use this app? <caller> wants to …", even with a single
  provider ([IntentBroker.cpp#L265-L277](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/IntentBroker.cpp#L265-L277),
  [IntentChooserDialog.qml#L117-L118](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/src/Basecamp/Shell/IntentChooserDialog.qml#L117-L118)).
  A Cancel there reaches the caller as `cancelled`
  ([IntentBroker.cpp#L384-L395](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/IntentBroker.cpp#L384-L395)).
  It did not remember the answer (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))).
- From 0.4.0 this path runs **beside** `intents_module`, and each path reaches only its own
  providers. Package Manager now provides `packages.show` / `packages.install` only through
  `intents_module`: its backend's `deliver`, not a QML handler
  ([PackageManagerBackend.cpp#L215-L231](https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/PackageManagerBackend.cpp#L215-L231)).
  Whether a `ui_qml` app's screen `logos.request("packages.install")` still reaches it in 0.4.0 is
  **unverified**.
- Package Manager answers both intents "on arrival", once the package is shown. Neither opens the
  install dialog any more: the person's own click on Install does. If the row does not turn up
  within 8 s the answer is `failed`
  ([PackageRevealRequest.qml#L3-L13](https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/qml/Panels/PackageRevealRequest.qml#L3-L13),
  [L40-L66](https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/src/qml/Panels/PackageRevealRequest.qml#L40-L66)).
- The QML path goes away in 0.5.

---

## Intents between modules — `intents_module`

New and bundled in 0.4.0: `intents_module` 0.1.0 (`76b1901`). It routes requests that need a
person (approve a signature, pick a wallet, open an app) from the module that asks to the module
that provides, and keeps the result for the requester alone. It knows modules and intents only.
The **presenter**, the host frontend that started it, decides how and when to reach the person.
Basecamp runs it in every build, beside the QML path above; in 0.5 it becomes the only path
([README#L1-L16](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L1-L16),
[design.md#L6-L13](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/design.md#L6-L13)).

**Intent or call?** Use an intent when a person must decide, confirm or choose, or when the
requester must not know or depend on who provides it. Otherwise make a direct call: work, a fixed
target, or a callee that checks `currentCaller()` itself. Signing has both: the wallet *calls*
`signer_manager_module.request_approval`, and the only intent is "get a person to look at this"
([design.md#L24-L33](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/design.md#L24-L33)).

**Roles and contracts** ([README#L18-L33](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L18-L33)):

| role | who | calls | checked by |
|---|---|---|---|
| requester | any module; an app asks through its `<app>_backend` | `request(intent, params_json)`, `result(handle, receipt)`, `cancel(handle, receipt)`; event `settled(handle)` | core caller identity; `uses` in its own `metadata.json` |
| provider | a module listing the intent in `provides` | implements `deliver(dispatch, intent, params_json, requester)` ([`intent_provider.lidl`](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/contracts/intent_provider.lidl)); answers with `respond(dispatch, ok, data_json, error)` | `respond` accepted only from the module the dispatch went to |
| presenter | the host frontend (Basecamp) | `claim()` once, then `next_work`, `answer`, `set_installed`, `declare_shell`, `shell_request` with the secret; event `work_available(counter)` | a `Host` caller, first claim only, and the secret |

Requesters and providers bind [`contracts/intents.lidl`](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/contracts/intents.lidl).
Frontends bind `intents_presenter.lidl`. The atlas's `modules/intents_module/intents_module.lidl`
is the union of both. Every method answers a JSON object in a `tstr`.

**Declaring.** Apps and modules **never** list `intents_module` in `dependencies`. It is a reserved
name the host always runs. They bind its contract under `interface_dependencies`, and declare
intents in their own `metadata.json`, which ships in the package:

```json
"interface_dependencies": [
  {"name": "intents", "file": "contracts/intents.lidl", "input": "logos-intents-module"}
],
"uses":     [{"intent": "signing.approve"}],
"provides": [{"intent": "test.module_echo",
              "params": [{"name": "text", "type": "string", "required": true}],
              "result": [{"name": "echo", "type": "string", "required": true}]}]
```

- The registry is rebuilt from installed manifests each time the host calls `set_installed`.
  Nothing registers at runtime, so a package can't claim more than its manifest
  ([design.md#L76-L85](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/design.md#L76-L85)).
- An app with `"backend": "module"` gets its `uses`/`provides` copied into
  `<app>_backend/metadata.json` by logos-module-builder. It also gets generated `deliver` glue that
  refuses anyone but `intents_module`.
- `logos.*` and the shell's prefix (`basecamp.`) are refused from packages.

**Asking** ([README#L35-L75](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L35-L75)):

```cpp
auto intents = modules().bind_intents("intents_module");
intents.onSettled([](const std::string& handle) { /* pull its result */ });
auto t = json::parse(intents.request("signing.approve",
                                     R"({"service":"signer_manager_module","handle":"smh_3f2a"})"));
// t: {ok, handle, receipt}, or {ok:false, error: "not_declared" | "failed"} (no handle, no event)
auto r = json::parse(intents.result(t["handle"], t["receipt"]));
// {ok, state:"pending"} or {ok, state:"settled", result:{ok, data, error}}
```

- **Reading the result.** `request` answers at once, because a person can take longer than the
  20 s call timeout. Read `result` once right after it, and again on each `settled(handle)`. The
  event is only a hint and can arrive before the reply.
- **Errors in a result:**
  - `unavailable`: no provider, not allowed, or the provider went away. These are deliberately
    indistinguishable and never answered before 400 ms.
  - `not_declared`: the manifest stopped listing the intent while the request was open.
  - `bad_request`, `cancelled`, `timeout`, `failed`.
- **After a restart.** If `intents_module` restarts, `result` answers `unknown_handle`. Watch
  `onSubscriptionStatus` for a new generation and treat open handles as failed.
- **Data from the provider.** A requester must treat `data` as input from an unknown provider. The
  module checks only the shape that provider declared in `result`.

**Providing**, as a core module. This is Basecamp's own test fixture
([intent_echo_provider_impl.cpp](https://github.com/logos-co/logos-basecamp/blob/4ae39f36da61b9b0dda3d0ac3aecaf1eba73f40c/tests/fixtures/intents-module/intent_echo_provider/src/intent_echo_provider_impl.cpp)):

```cpp
std::string Impl::deliver(const std::string& dispatch, const std::string& intent,
                          const std::string& params_json, const std::string& requester) {
    if (!logos::currentCaller().isModule("intents_module")) return R"({"ok":false})";
    // check params yourself; have the person confirm anything that matters in your own view
    modules().bind_intents("intents_module").respondAsyncResult(dispatch, true, data.dump(), "", cb, 5000);
    return R"({"ok":true})";   // within 5 s, or the provider counts as unreachable
}
```

Rules from [README#L77-L117](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/README.md#L77-L117)
and [security.md#L164-L194](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/security.md#L164-L194):
- An `ok` answer must carry every required field of the declared `result`, of the declared type.
  Otherwise the requester gets `failed`.
- A requester's `cancel` is **not** passed to the provider, which learns only when its `respond` is
  refused. Anything it already did (a transfer, a signature) stays done.
- Being picked in the chooser approves nothing. The provider must confirm in its own view.

**What the module enforces** ([security.md#L58-L105](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/security.md#L58-L105),
[intents_service.cpp#L102-L118](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/src/intents_service.cpp#L102-L118),
[L181-L283](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/src/intents_service.cpp#L181-L283)):
- **Who may ask.**
  - The requester is the core's attestation of the caller. A `Host` caller cannot request; under
    the daemon, every `logosctl call` is `Host`.
  - A module named like the shell (`main_ui`), the link requester (`logos_link`) or an installed
    app is refused.
- **What the person sees.**
  - A request for another module's intent waits as **pending** until the presenter opens it.
    Nothing about what is installed is resolved before then.
  - A request for an intent the requester provides itself goes straight to it.
- **Who sees the result.** Results are readable only by the requester, with its receipt.
  `settled` and `work_available` carry no content but reach every module, so they show when
  requests finish.
- **Limits** ([intent_broker.h#L27-L48](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/src/intent_broker.h#L27-L48)):

  | scope | limit |
  |---|---|
  | per requester | 20 requests at once and 5 a second; 16 open; 4 pending |
  | params | ≤ 1 MiB, 8 levels, 1000 values |
  | results | 64 results and 4 MiB per requester, kept 10 min |
  | across everyone | 1024 open requests; 64 MiB of open params; 64 MiB of results |
  | timers | pending 30 min; chooser on screen 10 min; a delivery not taken 20 s; `deliver` reply 5 s |
- It is **not a permission system**. Declaring an intent makes a module eligible to ask or answer,
  nothing more.

**Basecamp as presenter** ([docs/app-to-app-intents.md §9](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/docs/app-to-app-intents.md#L327-L354)):
- **Claiming.** After liblogos has started `capability_module` and `modules_state`, Basecamp loads
  `intents_module` first, before `package_manager`. It claims it synchronously, waiting at most
  10 s. A claim that fails unloads the module, and intents through it are off for the session
  ([main.cpp#L645-L684](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L645-L684)).
  Basecamp restarts and re-claims a stopped module up to three times.
- **Declaring.**
  - Basecamp declares its own `basecamp.*` intents, with the three `confirm_*` restricted to the
    two installer backends.
  - It declares the installed packages, an app's backend under the app's name and icon, again
    after every install or uninstall.
  - Basecamp's own requests (Welcome page, `basecamp://` links) go through `shell_request`.
- **Attention**, set by `--intents-attention` or `LOGOS_INTENTS_ATTENTION`
  ([IntentsModuleHost.cpp#L495-L512](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/intents/IntentsModuleHost.cpp#L495-L512)):
  - `bundled`, the default: opens at once a request from a package that ships with Basecamp, and
    any other only after a real click or key press in the asking app's screen within 2 s, one
    request per input.
  - `interactive`: always waits for that click.
  - `immediate`: opens everything, in developer builds only.

  There is no pending list in the UI yet. A request with no click behind it waits unseen and
  expires after 30 min as `cancelled`. So **a catalog core module's requests never open in Basecamp
  0.4.0**, because a core module has no screen to click in. Ask from the app's own backend, in
  response to the click.
- **Starting the provider.** Before answering a chooser, Basecamp starts the provider the person
  picked: an app, waiting up to 45 s for its backend, or a core module.
- **Who uses it in 0.4.0:**
  - Package Manager's and App Manager's backends: the `confirm_*` asks; `packages.show` /
    `packages.install` / `apps.install` / `apps.search` provided.
  - Basecamp's own requests.

  Since their releases for 0.4.2, 18 catalog apps bind `intents_module` from their backend module
  (`interface_dependencies: ["intents"]` in the 2026-12-19 index): the EVM, Keycard, Bitcoin, Monero,
  Zcash and Tor apps (the Zcash ones joined by the Zakura node app on 2026-12-18), the token-list,
  verified-proxy and Uniswap apps, and since 2026-12-17 the Blockchain app (0.4.4) and the LEZ App
  (`lez_wallet_ui` 1.5.0), which ask each other for `lez.choose_deposit_account`, `blockchain.bridge` and `blockchain.receive_address` there. Of the 26
  catalog apps only `lez_explorer_ui` (archived in 1.4.3), `token_ui` and `amm_ui` have no backend
  module. No catalog app answers on the QML path any more; the archived explorer still
  [asks Basecamp's own `basecamp.apps.launch`](https://github.com/logos-blockchain/lez-explorer-ui/blob/6077cc86916d9c36c9da98c7d5553f194c1bdc1c/src/qml/Main.qml#L119) there, to open the LEZ App.

**Open issues the module documents** ([security.md#L196-L215](https://github.com/logos-co/logos-intents-module/blob/76b1901b9dd6d76991ba58c1bdae78708354a8b8/docs/security.md#L196-L215)):
- The presenter claim rests on startup order. Any `Host` caller that claims first wins, and the
  window reopens at each restart of the module.
- A provider that dies after taking a delivery is noticed only at the 10-minute deadline.
- `--access-policy enforce` breaks every request.
- How a frontend checks that the `intents_module` it loads is the one it bundled is still open.
  Basecamp reserves the name, and its launch-time integrity check covers user-dir copies.

---

## Tor — `tor_module` + `tor_ui`

`tor_module` 0.2.2 (`eeee075`, catalog, released 2026-12-18; 0.2.1 came on 2026-12-14 and 0.2.0 on
2026-11-28) runs [Arti](https://gitlab.torproject.org/tpo/core/arti) 0.49, the Tor Project's Rust Tor,
inside its own module process. No module has to ship a Tor, or ask the user to run one.
- 0.2.2 changes only Arti, 0.47 to 0.49, which brings the rustls-webpki fix for RUSTSEC-2026-0049.
  Arti 0.49's `saturating-time` 0.6.0 carries the Windows clock fix that 0.2.1 vendored as a patch,
  so the patch is gone ([#10](https://github.com/logos-co/logos-tor-module/pull/10)). Same builder
  (`3a64943`), same API.
- It is a Rust `cdylib`, `concurrency: "single"`, with no dependencies, built for darwin-arm64,
  linux-amd64, linux-arm64 and windows-x86_64.
- `tor_ui` 0.2.1 (`1620103`, depends on `tor_module ~0.2.1`) is the Tor app that manages it. Its backend
  runs as the core module `tor_ui_backend`, and 0.2.1 of each is the first that pairs them: `tor_module`
  0.2.0 admits only `tor_ui`, which 0.2.1's backend no longer calls as.
- Neither is bundled; both come from the catalog.

**Two ways in** ([README#L10-L51](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/README.md#L10-L51), [L84-L110](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/README.md#L84-L110)):
- **HTTP over IPC**, for modules.
  - `request(spec, body: bstr)` answers `{ok, request}` at once. The caller then polls
    `response(request)`: `pending`; then once either `done` (with `status, headers, trailers,
    body` (base64), `http2`) or `failed` (with `error`). It may `cancel(request)`.
  - `spec` is `{method, url, headers: [[name, value]], http2, isolation, timeoutMs}`.
  - https goes anywhere; plain http only to `.onion`. Loopback, private and link-local targets are
    refused ([http.rs#L86-L112](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/http.rs#L86-L112)).
  - TLS is checked against the bundled Mozilla roots. `http2: true` forces HTTP/2 (gRPC; h2c to
    onions).
  - Limits: 64 requests in flight per module and 1024 in all; 8 MB request body; 64 MB response;
    timeouts from 1 s to 10 min (60 s default).
  - It polls instead of sending events because the module is `single`: a `multi` module's events
    reach every connected module, while a reply reaches only its caller.
- **SOCKS port**, for clients that are not HTTP (Bitcoin peers and Electrum, Monero's wallet) and
  for programs outside Logos.
  - SOCKS4/4a/5, `CONNECT` only, with names resolved at the exit (use `socks5h`).
  - **On by default** at `127.0.0.1:9250`, clear of 9050/9150. If that port is taken at startup it
    falls back to a free loopback port, so read the port from `status().socks` and never assume
    9250 ([service.rs#L35-L41](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/service.rs#L35-L41), [L227-L247](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/service.rs#L227-L247)).
  - No authentication: any local process can use it.
  - A `settings.json` without `"version": 1` turns it back on once
    ([L135-L141](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/service.rs#L135-L141)).

**Isolation** ([tor.rs#L21-L46](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/tor.rs#L21-L46)).
Each stream carries an Arti isolation, and only an equal value may share its circuit.
- **IPC requests** use `App {module, key}`.
  - `module` is the caller name from `logos_rust_sdk::current_caller()`, the RPC caller document,
    not an argument. So two modules never share a circuit, whatever keys they choose.
  - An empty `isolation` gets a random key, so each request gets its own circuit
    ([http.rs#L220-L232](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/http.rs#L220-L232), [glue.rs#L81-L88](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/glue.rs#L81-L88)).
  - Requests are keyed by owner: another module asking for your request id gets `no such request`
    ([requests.rs#L63-L75](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/requests.rs#L63-L75)).
- **The SOCKS port** uses `Socks(auth)`: the SOCKS username and password alone
  (`IsolateSOCKSAuth`, [socks.rs#L63-L75](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/socks.rs#L63-L75)).
  The module cannot tell which module or program is on the other end. **Streams without
  credentials may share circuits with each other**, across modules and outside programs alike.
- **Retries.** A stream an exit fails (resolution, exit policy, timeout, collapse) is retried on a
  fresh circuit, up to 3 tries, and that key stays off the failed circuit for 15 min
  ([tor.rs#L48-L108](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/tor.rs#L48-L108)).

**Lifecycle.**
- Once loaded, it reads `idle` and makes no connection.
- The join starts on any module's `request`, any module's `status()` call other than the Tor app backend's, a
  SOCKS client, or a `reconnect`. A failed join retries every 60 s. Once started, Tor runs until
  the module is unloaded
  ([glue.rs#L147-L162](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/glue.rs#L147-L162), [service.rs#L501-L517](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/service.rs#L501-L517)).
- `status()` answers `{ok, state, progress, detail, socks, since, joinMs, blockage}`.
  - `state` is `idle | connecting | ready | blocked | failed`.
  - `blockage` is one of `offline, filtering, clock, cantReachTor, directory`, or null. It is in the
    code and README but not in the `.lidl` description.
- Event `status_changed(payload)` carries the same JSON on any change of state, progress or SOCKS
  port.
- Upstream's measurements: first join about 14 s and 7 MB; later joins under 1 s from cache;
  40–50 MB RAM.

**Management calls are gated by name** ([gate.rs#L1-L44](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/gate.rs#L1-L44)).
- `usage()`, `settings()`, `set_socks(enabled, address)`, `log_tail(lines)`, `reconnect()` and
  `forget_data()` answer `{"ok":false,"error":"not authorized"}` to every caller not named
  `tor_ui_backend`, the Tor app's backend. Since 0.2.1 the app's view, `tor_ui`, is refused like any
  other caller ([gate.rs#L6-L8](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/gate.rs#L6-L8)).
- `<instance>/callers.json` (`{"modules": [...], "allowHost": true}`) can admit more. An unreadable
  or mistyped file admits no one extra.
- `request`/`response`/`cancel` take any named module; the host (e.g. `logosctl call`) only with
  `allowHost`. `status()` answers anyone.
- This is the module's own check. It does not depend on an access policy.
- `set_socks` accepts any `IP:PORT`, non-loopback included (the app warns first).
- `forget_data` deletes `arti/state` (entry guards) and `arti/cache` (directory) between stop and
  start ([service.rs#L404-L454](https://github.com/logos-co/logos-tor-module/blob/eeee0752ca82e05fad8eb914454e98ac84fd9964/rust-lib/src/service.rs#L404-L454)).
- The log is Arti's INFO-and-up: 500 entries in memory, never on disk, with Arti's address
  scrubbing left on.

**What Tor hides and what it does not**, per the app's own text
([Main.qml#L407-L428](https://github.com/logos-co/logos-tor-ui/blob/16201030318ded491e2a1810103bcdaa1e65ae56/src/qml/Main.qml#L407-L428)):
- **Hidden:** this computer's IP from servers; the servers reached, from the ISP and local network;
  the whole path, from any single relay.
- **Not hidden:**
  - what an app sends: a server still reads each request, so the app must send nothing
    identifying;
  - that you use Tor;
  - timing, from an observer of both ends.
- There are no bridges yet. A blocked user is pointed at Tor Browser's bridges
  (`socks5h://127.0.0.1:9150`) as each wallet's own Tor.

**`tor_ui`** ([README#L13-L47](https://github.com/logos-co/logos-tor-ui/blob/16201030318ded491e2a1810103bcdaa1e65ae56/README.md#L13-L47)): its backend, `tor_ui_backend`,
polls `status()`, `usage()`, `settings()` and `log_tail()` every 2 s, and applies `status_changed`.
It shows:
- state and progress, with Reconnect (Start on an idle Tor);
- "Apps using Tor": the modules that called `request` or `status()` in the last 90 s, with bytes.
  SOCKS traffic is one lump, not per app;
- totals, files and memory;
- the SOCKS port toggle and address, behind warnings;
- Forget Tor's data, behind a confirmation;
- the log.

It provides `tor.manage` (a hand-off, no parameters) and, since 0.2.1, answers it only from its backend,
through `intents_module`. A view's `logos.request` gets no answer, so ask from your app's backend, as the
Bitcoin, Monero and Zcash wallets do ([README#L51-L57](https://github.com/logos-co/logos-tor-ui/blob/16201030318ded491e2a1810103bcdaa1e65ae56/README.md#L51-L57)).

It provides intent `tor.manage` (handoff, no params). `bitcoin_wallet_ui`, `monero_wallet_ui` and
`zcash_wallet_ui` use it for "Manage Tor…".

**Who uses it** (all hard deps, `~0.2.0`):
- `zcash_node_module`, `zcash_wallet_core_module`: IPC only. Each gRPC call is one HTTP/2 `request`,
  with one isolation key per client ([zcash-node README#L110-L118](https://github.com/logos-co/logos-zcash-node-module/blob/bff0c4b8377bd84f527db78b04fa265d0bcd0e15/README.md#L110-L118),
  [wallet-core README#L23-L26](https://github.com/logos-co/logos-zcash-wallet-core-module/blob/e35a68b61cfcb3f8e554ddde4b84a7e3ab72f6bf/README.md#L23-L26)).
- `bitcoin_node_module`: `status()` over IPC for the port (every 2 s until ready, then every 30 s).
  All traffic goes through the SOCKS port with random credentials per isolation, so its streams do
  not share circuits with other SOCKS users ([README#L111-L118](https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/README.md#L111-L118),
  [net/socks.rs#L35-L60](https://github.com/logos-co/logos-bitcoin-node-module/blob/536d20583d465df6e5b67985a5ab98d395a7539c/rust-lib/src/net/socks.rs#L35-L60)).
- `monero_node_module`: `status()` over IPC, then hands the SOCKS URL to the wallet through
  `effective_node`. Its own monerod calls use `reqwest::Proxy::all(socks5h://…)` with **no SOCKS
  credentials**, so they can share circuits with other credential-less SOCKS clients
  ([README#L34-L51](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/README.md#L34-L51),
  [proxy.rs#L59-L69](https://github.com/logos-co/logos-monero-node-module/blob/559c917b58e7021dfcccab671d81e02fe41f8548/rust-lib/src/proxy.rs#L59-L69)).
  Whether the Monero wallet core sets credentials on its own SOCKS dials is **unverified**.

---

## Module lifecycle events — `modules_state`

Contract ([modules_state_impl.h#L80-L200](https://github.com/logos-co/logos-modules-state-module/blob/726c4b755e78bd8ac131fb57a37294da11e03e7b/src/modules_state_impl.h#L80-L200)):

```
ModuleRecord  { module, instance?, pid?, state, reason?, path, type, version,
                dependencies: [tstr], dependents: [tstr], loadedAt: int, seq: uint }
ModuleListing { modules: [ModuleRecord], partial: bool, seq: uint }
list_modules() -> ModuleListing        module_record(module) -> ?ModuleRecord   is_ready(module) -> bool
event module_state_changed(module, instance?, pid?, old_state, new_state, reason?, seq)
```

- **States.** Records hold `unloaded`, `loading`, `loaded`, `ready`, `stopping` or `error`.
  `absent` appears only in events: discovery is `absent→unloaded`, a prune `unloaded→absent`.
  Consumers **must** treat an unknown state as "not loaded".
- **`ready`** means loaded **and** published its object. It does not mean *your* call will succeed,
  because the token handshake is per caller; `is_ready` turns true a few hundred ms early for that
  purpose.
- **Replay rule.** A transition applies only if its `seq` beats the stored one. `apply_snapshot`
  merges per record. A listing is `partial: true` until a snapshot arrives.
- **Ingest** (`note_transition`, `apply_snapshot`) accepts only `currentCaller().isHost()`.
- **Restarts.** `instance` is stable across reloads; a changed `pid` is what tells you a module
  restarted.
- **Fed at Basecamp's liblogos pin.** liblogos auto-loads `modules_state` if installed, pushes a
  snapshot when it publishes, then every transition, including `ready`
  ([module_manager.cpp#L559-L576](https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L559-L576), [L1318-L1345](https://github.com/logos-co/logos-liblogos/blob/af19e519c9b579a1dab86e8dc3960925fc28b526/src/logos_core/module_manager.cpp#L1318-L1345)).
  The module's README ("nothing feeds this module") is still stale at `726c4b7`.
- **Subscribing.** Use the generated wrapper or `lp_subscribe`; both hold the subscription until
  the module publishes. A hand-rolled `requestObject` + `onEvent` fails if `modules_state` has not
  published yet. Events emitted before your subscription arms are not replayed, so read
  `list_modules()` after subscribing.

**What it reports through a module's lifecycle** (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6)); `modules_state` source is unchanged since):

| moment | what `modules_state` reports |
|---|---|
| the host doesn't know the core module (not installed) | `module_record` returns `null` |
| after install | `unloaded` |
| on load | `loading → loaded → ready`; `ready` came 0.33–0.53 s after the load started |
| on unload | `stopping → unloaded` |
| a failed load | `error`, with a `reason` |

- For a module installed during the current session, `path`, `version`, `type`, `dependencies` and
  `dependents` are empty and `loadedAt` is 0 until a daemon restart. Grade on `state` only.
- `ui_qml` packages always read `null`; ask `package_manager.getInstalledUiPlugins()` instead.
  Under Basecamp 0.4.0 only the host and the installer backends may make that call. An app's
  `<app>_backend` is a core module and does show up.
- A dependent can read `ready` while one of its hard dependencies is in `error`.

## Module lifecycle in Basecamp

**Startup** ([main.cpp#L598-L702](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/main.cpp#L598-L702)).
1. liblogos starts `capability_module` and `modules_state` itself.
2. Basecamp moves aside any user-dir copy of its built-in apps.
3. It registers the package-module rules.
4. It loads and claims `intents_module`.
5. It loads `package_manager`, then `package_downloader` with its installed optionals, which brings
   in `storage_module`.

Every one of these Basecamp loads goes through the launch-time integrity preflight first.

**Loading a module also loads its *installed* optional dependencies.**
- `CoreModuleManager::loadModule` asks for `LoadPolicy::RequiredAndOptional`
  ([CoreModuleManager.cpp#L117-L142](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/CoreModuleManager.cpp#L117-L142),
  [ICoreRuntime.h#L22-L26](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/interfaces/ICoreRuntime.h#L22-L26)).
  It narrows that to required-only when an optional fails its integrity check.
- Opening a `ui_qml` app loads its required core dependencies, then its installed optional ones
  ([PluginLoader.cpp#L253-L333](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L253-L333)).
  A `"backend": "module"` app first registers and restricts its `<app>_backend`, then loads it as a
  required dependency
  ([L186-L251](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PluginLoader.cpp#L186-L251)).
- An optional dependency never fails the load. Since liblogos `76054ae` a missing one is logged
  once at info.
- Whether an optional is installed in the first place depends on the installer. Basecamp's dialog
  ticks them by default; `logosctl package install` does not install them.

**Installing a core module does not load it.**
- The install doesn't: `PackageCoordinator`'s `corePluginFileInstalled` handler only rescans
  ([PackageCoordinator.cpp#L206-L217](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/PackageCoordinator.cpp#L206-L217)).
- A Basecamp restart doesn't: startup loads only the defaults above.
- A call to it doesn't (below).

Three things do load core modules:
- a `ui_qml` app that depends on them, when it opens. Closing the app leaves them loaded (measured
  on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6)));
- the Modules tab's manual load, which uses the same policy and the integrity check
  ([UIPluginManager.cpp#L703-L736](https://github.com/logos-co/logos-basecamp/blob/12e35064e0342d8be94341efe8768a4fcddb9f19/app/UIPluginManager.cpp#L703-L736));
- new in 0.4.0:
  - after an install, upgrade or uninstall, Basecamp starts again what that change stopped;
  - picking a core module in an `intents_module` chooser loads it.

**Calling an installed but unloaded module** (measured on Basecamp 0.3.2 ([#6](https://github.com/corpetty/logos-module-atlas/issues/6))):
- A module-to-module `lp` call blocks for the caller's timeout, then fails with
  `object_unavailable`: 19.97 s at the default, 1.47 s under a 1.5 s budget.
- `logosctl call` fails fast instead, with `MODULE_NOT_LOADED` (0.04 s), because the daemon checks
  first.
- `lp_get_methods` takes no deadline. In a standalone runner it blocked about 20 s.
- logos-protocol `0ec3cbe`, which liblogos's pin `9d59f5d` includes, makes a blocking acquire give
  up after 1 s when nothing listens for the target
  ([commit](https://github.com/logos-co/logos-protocol/commit/0ec3cbef39d7eda31543a7c40f9e6fb1faee61a7)).
  Which protocol build the measured caller linked was not recorded, so whether a module built
  against it fails sooner is **unverified**.

Check `modules_state.is_ready` first. `guides/calling-official-modules.md` covers this in depth.

---

## Per-module API reference

**package_manager** ([package_manager_impl.h](https://github.com/logos-co/logos-package-manager-module/blob/a1a5caba057fb55eb0b69efa0b18047c10ffbe47/src/package_manager_impl.h#L15-L201)).
Source unchanged since 0.3.2; the contract is unchanged. Calls return `LogosMap`/`LogosList` JSON.
In Basecamp 0.4.0 only `core` and the two installer backends may call it.
- `installPlugin(path, skipIfNotNewer, source?)` → `{name, path, isCoreModule, signatureStatus,
  signer*?, error?}`. Success means no `error`.
- `inspectPackage(lgxPath)` → `{name, version, type, rootHash, signatureStatus, isAlreadyInstalled,
  installedVersion?, installedDependents?, variants}`.
- `uninstallPackage(name)` → `{success, error?, removedFiles?}`.
- `getInstalledPackages()` / `getInstalledModules()` / `getInstalledUiPlugins()` → manifest fields
  plus `installDir`, `mainFilePath`, `installType: "embedded"|"user"`.
- `resolveDependencies|Dependents(name, recursive)` (trees) and
  `resolveFlatDependencies|Dependents(name, recursive)` (lists).
- `getValidVariants()`.
- `setSignaturePolicy("none"|"warn"|"require")`, `setKeyringDirectory`, `verifyPackage`,
  `add/remove/listTrustedKeys`.
- The unused gated flow above.
- Events:
  - `corePluginFileInstalled(path)` and `uiPluginFileInstalled(path)`. The path may be a directory
    for QML-only packages; rescan instead of loading it.
  - `corePluginUninstalled(name)`, `uiPluginUninstalled(name)`.
  - `beforeUninstall|Upgrade|Install|MultiUninstall(payloadJson)`, `*Cancelled(payloadJson)`,
    `upgradeUninstallDone`, `installApproved({name, releaseTag, repositoryUrl})`.

**package_downloader** ([package_downloader_impl.h#L29-L198](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.h#L29-L198)).
In Basecamp 0.4.0 only `core` and the two installer backends may call it.
- **Lifecycle.**
  - `start()` / `stop()` → `{success, error?}`; `getState()` → `"stopped"|"running"`.
  - **Call `start()` once before anything else.** Until then every other method is refused with
    `the downloader is not started: call start() first`, and the list getters answer empty.
    `start()` is idempotent.
  - **New at `cd3a504`:**
    - `startStorage()` → `{success, error?}`, refused under `http`.
    - `getStorageState()` → `{state, error}`, where `state` is `off | waiting | idle | starting |
      running | failed`.
    - event `storageStateChanged(state, error)`.
- **Repositories.**
  - `addRepository(url)`, `removeRepository(url)`, `setRepositoryEnabled(url, bool)` →
    `{success, error?}`.
  - `listRepositories()` → `[{url, enabled, isDefault, name, displayName, description, homepage,
    indexUrl, trustedSignerDids[], resolveError}]`.
- **Catalog.**
  - `refreshCatalog()`.
  - `getLogosNames()` (new in 0.4.2) → the names only Logos publishes under: each package with a
    release in Logos's own index, and each of its apps' `<name>_backend`. Saved with the repositories,
    only grows, empty until Logos's index is read or before `start()`.
  - `getCatalog()` / `getCatalogForRepo(urlOrName)` → `[{repositoryUrl, repositoryName,
    originRepository*, name, type, category, author, description, icon, versions[]}]`. Versions
    carry `sources`, `allowedSources`, `usableSources` and `sourceAvailable` /
    `sourceUnavailableReason`.
  - `getDownloadSource()` / `setDownloadSource(any|logos|http)`.
- **Downloads.**
  - `downloadPinned(repo, name, version, rootHash)` → `{name, path, source?, error?}`. An empty
    argument means any.
  - `resolveDependencies(depsJson, installedJson)`.
  - `downloadResolvedDependencies(depsJson, installedJson)` → `[{name, path, error?}]`.
- **Events.**
  - `catalogChanged()`: also on a refresh or index read that changed the catalog, on each
    successful `storageStart`, and when `storage_module` becomes ready or goes away.
  - `downloadProgress(name, received, total, transport)`: `transport` is new, `"logos"` or
    `"http"`. Each attempt starts with a 0-byte sample, so a fallback shows as the transport
    changing. `total` 0 means unknown.
  - `downloadDone(name, source)`, `stateChanged(state)`.

Downloaded files go to lgpd's private staging dir (the module passes an empty output dir,
[impl.cpp#L133-L135](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.cpp#L133-L135)).
The repo config is `<instance>/repositories.json`, read by `start()`
([impl.cpp#L330-L337](https://github.com/logos-co/logos-package-downloader-module/blob/7a0131ed98e8128b5ceafd1f86f684fa7a392773/src/package_downloader_impl.cpp#L330-L337)).

**capability_module**: `requestModule(from, target) -> tstr`, `registerRestriction(token, target,
[callers]) -> bool`. No events. The committed `src/capability_module.lidl` is dead; the contract is
generated from the header.

**intents_module**: see [Intents between modules](#intents-between-modules--intents_module). Bind
`intents.lidl`; don't depend on the package.

**package_manager_ui** (and **app_manager_ui**): no callable API for other modules. Each backend
registers as `<app>_backend`, and only its view, `core` and `intents_module` may call it.
- Reach Package Manager through the intents `packages.show` / `packages.install` (`{name}`;
  `handoff: true`) ([metadata.json#L17-L35](https://github.com/logos-co/logos-package-manager-ui/blob/6a84d7f6c104e4b48c4947e2365badcbb200f6d2/metadata.json#L17-L35)),
  and App Manager through `apps.install` (`{name, repositoryUrl?}`) / `apps.search` (`{query}`)
  ([metadata.json](https://github.com/logos-co/logos-app-manager-ui/blob/ae5a7c0d01a92fec217f1f76d0a28e77cb180f74/metadata.json)).
- Both are built on basecamp-installer-common.
- The view's `.rep` replaced `performInstall` / `performUpgrade` / `performUninstall` with
  `confirmInstall` / `confirmUpgrade` / `confirmUninstall`. It added `revealRequested` /
  `answerReveal` and the `downloadSource` / `storageState` / `online` properties.
- The backend calls `package_downloader.start()` before its first catalog load, through
  installer-common's `CatalogClient`.

**openmetrics** ([openmetrics_impl.h#L36-L67](https://github.com/logos-co/openmetrics-module/blob/f32ba0bed58134ed0c809f755396b1d5e9f57c56/src/openmetrics_impl.h#L36-L67)):
- `start(configJson) -> int` (1 means ok), with config `{"port": 9090, "modules": ["name" |
  {"name", "format": "data"|"text"}]}`; `stop()`, `getInfo()`, `scrape()`.
- To be scraped, a module implements `LogosMap collectMetrics()` → `{"metrics": [{name, type, help,
  value, labels?}]}` or `std::string collectOpenMetricsText()`
  ([metrics_source.h#L20-L34](https://github.com/logos-co/openmetrics-module/blob/f32ba0bed58134ed0c809f755396b1d5e9f57c56/interfaces/metrics_source.h#L20-L34)).
- It only scrapes the modules named in `start`; there is no discovery.
- The HTTP daemon is started without a bind address, i.e. on all interfaces, unauthenticated
  ([openmetrics_impl.cpp#L94-L98](https://github.com/logos-co/openmetrics-module/blob/f32ba0bed58134ed0c809f755396b1d5e9f57c56/src/openmetrics_impl.cpp#L94-L98)).

**openmetrics_ui** (catalog 0.1.1; [README#L16-L37](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/README.md#L16-L37)).
A `ui_qml` app ("Metrics"). Since 0.1.1 its backend runs as the core module `openmetrics_ui_backend`
([metadata.json#L10](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/metadata.json#L10)), not in the UI host, so it needs Basecamp 0.4.0 or
later. When the tab opens:
- It lists `ready` modules through `modules_state` and **calls every one of them**,
  `collectOpenMetricsText()` then `collectMetrics()`, to find which answer with the right shape. It
  re-checks every 5 s
  ([openmetrics_ui_backend.cpp#L401-L428](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/src/openmetrics_ui_backend.cpp#L401-L428)).
- It restarts `openmetrics` with that set on port 9464, or the next free one
  ([L467-L482](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/src/openmetrics_ui_backend.cpp#L467-L482)).
- It runs Prometheus (9465) and Grafana (9466) as child processes bound to 127.0.0.1. Grafana
  allows anonymous read and has `admin`/`admin`.
- On first run it **downloads Prometheus 3.16.0 (GitHub) and Grafana OSS 13.3.2
  (`dl.grafana.com`) with `curl`**, about 550 MB. It unpacks them with `tar` and executes them,
  with no checksum or signature check
  ([L540-L638](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/src/openmetrics_ui_backend.cpp#L540-L638)).
  `OPENMETRICS_UI_PROMETHEUS` / `_GRAFANA`, or the tools on `PATH`, skip the download.
- **Open in browser** opens a dashboard in the system browser: the backend runs `open`, `xdg-open` or
  `rundll32` on a Grafana URL whose dashboard id it checks against `[A-Za-z0-9_-]+`
  ([openmetrics_ui_backend.cpp#L201-L217](https://github.com/logos-co/openmetrics-ui/blob/70cf40cb14ab42006ccb842da558695b0c79e7b6/src/openmetrics_ui_backend.cpp#L201-L217)). 0.1.0's
  embedded web view is gone.
- Its data lives in `~/.local/share/logos/openmetrics_ui` (macOS
  `~/Library/Application Support/logos/openmetrics_ui`), outside Basecamp's `<base>`. If that folder
  can't be created, 0.1.1 falls back to the module's own data folder; 0.1.0 used a shared temp dir.
- Its README still says `openmetrics` is not in the release catalog; it is (0.1.3).

**accounts_ui** (catalog 0.4.2; [README#L24-L67](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/README.md#L24-L67)).
A `ui_qml` app whose backend, with its Rust core (`logos_account_core`) linked in, runs since 0.4.2 as
the core module `accounts_ui_backend` (`"backend": "module"`). Only its own view, `core` and
`intents_module` may call that backend, and it has no `provides`, so other modules cannot call it.
- **Keys** live in the backend's own data folder from the runtime, `<data folder>/vault`, one
  scrypt-sealed file per account (`LOGOS_ACCOUNTS_VAULT_DIR` overrides). The folder is per profile.
  Up to 0.4.1 the vault was `module_data/accounts_ui/vault` under ui-host's application data, which
  every profile shared; 0.4.2 moves those files, and the saved relay settings, into the new folder once
  ([AccountsBackend.cpp#L136-L165](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L136-L165)). Its README still names
  the old folder.
- **No Windows build.** 0.4.2 stops offering one: the LEZ crates its registry client uses pull in
  risc0-zkvm, whose prover client is Unix-only (commit `eac75c2`).
- **Publishing.** Since 0.4.0, AccountLogs are published to the account registry program on the LEZ
  public testnet. The defaults are sequencer `https://testnet.lez.logos.co` and program
  `CHqXMsqG3sgrwzN5Ago1e8AZSR7NKA4kpwk3dZeJPs6A`
  ([store.rs#L35-L39](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/rust-core/src/store.rs#L35-L39)).
  That is why it now hard-depends on `lez_core` and `libp2p_module`. A publish is paid one of two
  ways:
  - By an **account relay** reached over `libp2p_module`. The app creates and starts a libp2p node
    in `libp2p_module` if none exists
    ([AccountsBackend.cpp#L285-L318](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L285-L318)).
  - By an `Append` transaction sent with `lez_core.send_generic_public_transaction`. The payer is
    the **first public LEZ wallet account whose balance covers the fee**, picked by the app
    (`LOGOS_ACCOUNTS_LEZ_PAYER` names another), with no step in the wallet
    ([L320-L375](https://github.com/logos-co/logos-accounts-ui/blob/eac75c27b3ac3615dd8dcf2ecf84fb2c8bea0202/src/AccountsBackend.cpp#L320-L375)).
- **Environment overrides.** `LOGOS_ACCOUNTS_LEZ_PAYER_KEY` (a hex private key in the environment)
  pays directly. `LOGOS_ACCOUNTS_STORE_URL` publishes to chat-store's `/v1/account` instead, and
  `memory` keeps it in-process.
- **LEZ version.** The README says the app speaks LEZ v0.4.1, while the LEZ Wallet module "still
  speaks v0.3". Whether that holds for the `lez_core` this release ships (0.8.0) is **unverified**.
- Published logs are permanent; a log is capped at 32 KiB.

---

## Querying these from another module or a script

- **Universal C++ module** (declare the dependency so the typed client is generated):
  - `modules().modules_state.is_ready("lez_core")`.
  - `modules().package_downloader.start()` then `getCatalog()` works only outside Basecamp. In
    Basecamp 0.4.0 the call is refused unless you are `core` or an installer backend. Ask
    `packages.show` / `packages.install` through `intents_module` instead, from an app backend in
    response to a click.
- **Qt UI backend**: `LogosModules logos(api); logos.modules_state.on("module_state_changed", cb)`.
- **C ABI (Nim/Rust/C)**:
  - `lp_client* c = lp_client_create("modules_state", "my_module", NULL, NULL);`
  - `lp_invoke(c, "list_modules", "[]", 5000, &res, &err);`
  - `lp_subscribe(c, "module_state_changed", cb, ud)`: `data_json` is the event's argument array
    ([logos_protocol.h#L380-L530](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L380-L530)).
- **ui_qml app (QML, the QML path)**: `logos.request("packages.install", {name: "lez_core"}, cb)`
  with `"uses": [{"intent": "packages.install"}]`. See the QML-path caveat above.
- **Headless daemon**:
  - `logoscore call package_downloader getCatalog`. Since logosctl 0.3.2 the daemon starts the
    downloader as it loads it ([logos-logoscore-cli#175](https://github.com/logos-co/logos-logoscore-cli/pull/175));
    on an older daemon, call `start` first.
  - `logoscore call modules_state list_modules`.
  - `logoscore watch modules_state --event module_state_changed`. Retry if it answers
    `WATCH_FAILED`; an empty optional is `'json:null'`.
- **CLIs without a runtime**: `lgpd list|search|info|download` (catalog), `lgpm --modules-dir …
  install --file x.lgx | list | deps | dependents` (local).
- **Raw catalog**: `curl -sL https://github.com/logos-co/logos-modules-release/releases/download/index/index.json`.

## Config & persistence

| module | persisted | where |
|---|---|---|
| package_downloader | `repositories.json` `{schemaVersion, defaultDisabled, defaultRemoved, followIncludes, downloadSource, repositories:[{url, enabled}]}` | `<instance>/`; XDG `~/.config/logos/package-downloader/` outside a host |
| package_manager | installed packages; trusted keys | user dirs; keyring `<base>/keyring` under Basecamp 0.4.x (lgpm's default `~/.config/logos/trusted-keys/` elsewhere) |
| capability_module | nothing (tokens + rules in memory, re-registered each boot) | — |
| intents_module | nothing (requests, results and the presenter secret in memory; gone on restart) | — |
| modules_state | nothing (rebuilt from the host snapshot) | — |
| Basecamp | `onboarding.ini` (first-run download-source choice), `themes/`, `set-aside/` | `<base>/` |
| openmetrics | nothing; config passed to `start` | — |
| openmetrics_ui | Prometheus/Grafana binaries, configs, TSDB (15 days / 2 GB), logs | `~/.local/share/logos/openmetrics_ui` (`OPENMETRICS_UI_DATA_DIR`) |
| accounts_ui | vault files; saved relay address and token beside them | the backend's data folder, `vault/` (per profile; up to 0.4.1 `module_data/accounts_ui/vault` under ui-host's data) |
| tor_module | `arti/state` (entry guards), `arti/cache` (~40 MB directory), dirs chmod 0700 on unix only; `settings.json` `{version: 1, socks: {enabled, address}}`; optional `callers.json` `{modules, allowHost}`; log in memory only (500 entries) | `<instance>/` |

## Gotchas & open questions

- **On 0.4.2 only Logos-signed releases install under Logos's names.** Basecamp 0.4.2 installs a package
  under a Logos name only if Logos's current key signed it and every dependency it needs. In the
  2026-12-19 index that leaves 74 of 77 packages (on 2026-12-11 it was 15). On 0.4.1 the policy is still
  `warn`, so an unsigned package installs after a warning, while one with a revoked signature does not.
  A third-party package can no longer take a Logos name, which closes the name-squatting gap in
  "Rules key on module names" below for packages Basecamp installs. Integrity rests on HTTPS, GitHub
  releases, `rootHash` binding of file to index, signatures where present, and since 0.4.0 Basecamp's
  approved-plan checks and launch-time re-hash. Releases from the GitHub Actions fallback are unsigned
  by design.
- **Installing code is now gated in Basecamp, not elsewhere.** Basecamp 0.4.0 closes
  `package_manager` / `package_downloader` to every module but its own. Under `logoscore`, a
  standalone runner, or a host that doesn't register those rules, any loaded module can still
  `installPlugin` an arbitrary `.lgx` or add a repository.
- **Rules key on module names.** Basecamp's package-module rule and Tor's management gate trust
  the caller name the core reports. Basecamp reserves its own names (built-in apps, installer
  backends, `intents_module`, identity names). Since 0.2.1 Tor's gate admits `tor_ui_backend`, the
  name of `tor_ui`'s backend. 0.4.1 reserves neither name: any package named `tor_ui` (whose backend is
  then `tor_ui_backend`), from any catalog and unsigned, gets Tor's management calls. 0.4.2 reserves every
  name in Logos's catalogue, and its apps' `<name>_backend`, for packages Logos signed. Same-user processes can
  also write the user dirs directly; the launch-time check catches edits, not a self-consistent
  new package.
- **intents_module claim.** Any `Host` caller that claims before the host becomes the presenter.
  Basecamp claims at startup and after each restart, and unloads a module it can't claim.
- **Core modules can't get a person's attention in 0.4.0.** A request from a catalog core module
  through `intents_module` never opens without a click, and core modules have no screen. It expires
  after 30 min.
- **`--access-policy enforce` breaks intents through `intents_module`**, and still breaks `ui_qml`
  → backend calls unless they are listed.
- **The SOCKS port is open to the machine.** Tor's port is on by default and unauthenticated, so
  any local process can use the user's Tor. Credential-less SOCKS clients, `monero_node_module`'s
  own calls among them, can share circuits.
- **`status()` is not a passive check.** Any module's call starts Tor, and lists that module under
  "Apps using Tor" for 90 s.
- **openmetrics_ui runs downloaded binaries unchecked.** It runs Prometheus and Grafana fetched
  over HTTPS with no checksum. Grafana's admin password is `admin`. It also starts `openmetrics`,
  whose `/metrics` listens on all interfaces, unauthenticated, so every scraped module's metrics
  (e.g. Delivery peers) are reachable from the LAN.
- **accounts_ui spends from the LEZ wallet.** It pays its own publishes from the first LEZ wallet
  account that covers the fee, without the wallet asking. It also starts a node inside the shared
  `libp2p_module` if none runs; its own comment says a second start while one runs crashes
  `libp2p_module`.
- **Dev vs portable variants** silently partition the world (see Install & variant model). Jenkins
  builds no Windows variant.
- **An unknown method gives a result, not a transport error.** At liblogos's logos-protocol pin
  `9d59f5d`, a provider's refusal (`unknown_method`, `invalid_args`, `dispatch_failed`) arrives as
  a *result*: the `{code, message, origin}` object, which the generated wrappers fold. A provider
  built before the "unknown-method wave" ([#462](https://github.com/logos-co/logos-basecamp/pull/462))
  still answers a bare `null` ([logos_protocol.h#L490-L496](https://github.com/logos-co/logos-protocol/blob/9d59f5de526624b120d42f4c422a3d83c0b9d64f/cpp/logos_protocol.h#L490-L496)).
  `modules_state.module_record` answers `null` for "not known". Check that the method exists.
- **The first call races the token push.** The capability push has a 3 s timeout, so calling out
  from your own initializer to a module that has not published can fail fast with `""`.
- **The storage node no longer comes up with the downloader.** `package_downloader.start()` doesn't
  start it at `cd3a504`. Basecamp asks `startStorage()` unless onboarding is pending or the source
  is `http`. A script that wants storage-sourced downloads should call `start()`, then
  `startStorage()`, or let the first `logos:` download start it (up to 10 s since 0.4.2).
- **`json_rpc_bridge` is gone from the catalog repo.** Its submodule was removed on 2026-10-22
  ([be92fc4, #120](https://github.com/logos-co/logos-modules-release/commit/be92fc4)). The repo
  `logos-co/logos-json-rpc-bridge` still exists. In brief it was: a loopback-only JSON-RPC 2.0
  bridge with optional bearer auth, where every call runs with the bridge's own authority ("a
  confused deputy by construction"). It is not installable from the catalog.
- **`accounts_module` is not in the default catalog.** liblogos and Basecamp access-policy examples
  refer to it, but there is no submodule and no release workflow for it.
- **The catalog is mutable history.** A release built while a submodule pointer was wrong stays in
  the index (e.g. `logos_execution_zone` 1.0.0, see `stacks/blockchain-lez.md`).

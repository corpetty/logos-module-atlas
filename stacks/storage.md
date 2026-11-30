# Storage stack

**Pinned at:** storage_module 3.1.0-rc1 (`0108ad3`), storage_ui 3.1.0-rc1 (`aa82e91`); Basecamp 0.3.2
(`f2fae63`).

Scope: Logos Basecamp 0.3.2 and the default catalog as indexed 2026-11-30T12:29:49Z. **Two `storage_module`s are in
play.** Basecamp 0.3.2 still **bundles** 3.0.2 (flake input `logos-storage-module` v3.0.2, locked to `7548f41`, consumed by the bundled
package downloader — [basecamp flake.nix L37-L38](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/flake.nix#L37-L38)).
The catalog's newest is the pre-release **3.1.0-rc1** (2026-11-27, `0108ad3`, libstorage `v0.6.0-rc1`), and it still offers 3.0.2;
its newest `storage_ui` is 3.1.0-rc1 (`aa82e91`, built against module v3.1.0-rc1). This page describes 3.1.0-rc1 and says where the bundled
3.0.2 differs; [3.0.2 → 3.1.0-rc1](#what-changed-in-310-rc1) lists the changes. Upstream has since tagged v3.1.0-rc2 (2026-11-30, not in
the index; [below](#gotchas--open-questions)). Sources read at the commits in `registry.json`; links are commit-pinned.
"Unverified" = read in code/docs, not exercised at runtime.

## Summary

`storage_module` is a C++ "universal" Logos module wrapping `libstorage` (C API built from
`logos-storage-nim`, the Codex lineage). It runs one content-addressed p2p storage node per
Logos Core host: upload a file → get a CID (`zDvZ…`); anyone on the same network downloads by
CID, which also replicates it. New in 3.1.0-rc1, a node can also **publish a CID under a name** in the DHT and
point the name at a new CID later; others resolve the name. Lifecycle is `init(cfg)` → `start()` → … → `stop()` →
`destroy()`; uploads, downloads, manifest fetches, removals and name operations complete asynchronously through
thirteen events whose single argument is a JSON string. Mix (privacy routing for DHT lookups and
downloads) is built in; since 3.1.0-rc1 the node finds Mix relays through service discovery. Config, log and data live in the
module's **per-instance persistence directory** in 3.1.0-rc1; the bundled 3.0.2 keeps them in **`$HOME/.logos_storage/`**. The node is
shared: Basecamp's package downloader starts it (since
Basecamp 0.3.2 Basecamp calls the downloader's `start()` as soon as the module is loaded, so the
node comes up at launch, [#474](https://github.com/logos-co/logos-basecamp/commit/14899f0b699731736f19620731032a40c7743641)),
and `storage_ui` attaches to that node. The catalog's `urls` include entries of the form
`logos:logos.dev:zDvZ…` next to the GitHub URL: `logos:<network>:<cid>`, a storage download the
downloader takes only when the node is running **and** its `network()` equals `<network>`;
otherwise it skips the entry (logging to stderr) and uses the HTTPS URL
([storage_fetcher.cpp L177-L187](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/storage_fetcher.cpp#L177-L187),
the downloader commit Basecamp 0.3.2 locks).

## Modules

| module | type / interface | role | depends on | catalog version | pinned source |
|---|---|---|---|---|---|
| [`storage_module`](../modules/storage_module/README.md) | core / universal (C++ header codegen; `impl_header: storage_module_plugin.h`) | libstorage node: upload/download by CID, manifests, quota, Mix, names | none (ships `libstorage.{so,dylib,dll}`) | 3.1.0-rc1 (Basecamp bundles 3.0.2, `7548f41`) | logos-storage-module `0108ad3` (tag v3.1.0-rc1) |
| [`storage_ui`](../modules/storage_ui/README.md) | ui_qml (C++ `StorageBackend` + QML, `.rep`) | file-sharing app: onboarding, upload, fetch manifest, download, delete, names | `storage_module` (no range) | 3.1.0-rc1 | logos-storage-ui `aa82e91` (tag v3.1.0-rc1) |

Platforms: darwin-arm64, linux-amd64, linux-arm64, windows-x86_64 for both. Repos carry a
`CLAUDE.md` ([storage-module](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/CLAUDE.md),
[storage-ui](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/CLAUDE.md))
and Sphinx docs ([docs/index.rst](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/docs/index.rst)).

## What changed in 3.1.0-rc1

From the bundled 3.0.2 (`7548f41`) to 3.1.0-rc1 (`0108ad3`), read from the commits, the generated contracts and the source:

- **Naming service** ([#118](https://github.com/logos-co/logos-storage-module/commit/80be0a4)): methods `namePublish`, `nameUnpublish`,
  `nameRefresh`, `nameResolve`, `nameResolveKey`, `isNameKey`; events `storageNamePublishDone`, `storageNameRefreshDone`,
  `storageNameResolveDone`, `storageNameResolveKeyDone` ([§Names](#names-new-in-310-rc1)).
- **New `nodeConfig()`**: the config `init` was given, with `network` replaced by that network's bootstrap nodes. `debug()` now also
  reports `libp2pPubKey`, `mixPubKey`, `storage {version, revision}`, `nat {reachability, clientMode, relayRunning, portMapping}` and
  `connections`.
- **Config, log and data moved to the persistence directory** ([#109](https://github.com/logos-co/logos-storage-module/commit/ff2b7d7)):
  `config.json`, `storage.log` and `data/` under the directory the host gives the module, not `~/.logos_storage/`. A first `init` migrates
  a 3.0.x config (config-version 3 → 5), **moves** its old `data-dir` into the new place and then deletes `~/.logos_storage/config.json`
  ([§Persistence](#persistence)).
- **Network presets and Mix by service discovery** ([#105](https://github.com/logos-co/logos-storage-module/pull/105),
  [#119](https://github.com/logos-co/logos-storage-module/commit/0108ad3)): `network` now maps to bootstrap nodes from a compiled-in
  [network-presets.json](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/network-presets.json)
  (`logos.test`, `logos.dev`; `codex.dev` is gone, an unknown name is refused); the compiled-in Mix relay lists (`mix-config.json`) are
  gone and a Mix node finds relays and DHT proxies through service discovery; `no-bootstrap-node` is gone.
- **Lifecycle**: `stop()` then `start()` is no longer supported — restart with `destroy()`, `init()`, `start()`; `destroy()` now stops a
  running node itself (3.0.2 documented destroy-while-running as undefined). `fetch` now waits up to 30 s for the manifest and fails
  without it. `loadConfigOrDefault` fails when the host gave no persistence directory.
- libstorage `v0.5.3` → `v0.6.0-rc1`.

## Dependency / call direction

```mermaid
graph LR
  storage_ui -->|init/start/uploadUrl/downloadToUrl/namePublish…| storage_module
  downloader["package_downloader_module (bundled in Basecamp)"] -->|"starts node; fetches .lgx by logos:<network>:<cid>, HTTPS fallback"| storage_module
  other["your module"] --> storage_module
  storage_module -->|in-process C FFI, async callbacks| libstorage[(libstorage)]
  libstorage -->|libp2p TCP listen-port, DHT, names, Mix| net((logos.test / logos.dev storage network))
  storage_module -. "events storageStart … storageNameResolveKeyDone, JSON string" .-> storage_ui
```

## API (generated contract)

From `nix build github:logos-co/logos-storage-module/0108ad3785b0382b3f551b3edb8118c375fb60de#lidl` (`modules/storage_module/storage_module.lidl` here);
doc comments in [storage_module_plugin.h](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h).

| group | methods | sync? |
|---|---|---|
| config | `loadConfigOrDefault() -> result` (JSON string) | sync |
| lifecycle | `init(cfg: tstr) -> bool`, `start() -> bool`, `stop() -> result`, `destroy() -> result`, `isRunning() -> bool` | init sync; start/stop async (events) |
| info | `libstorageVersion()`, `moduleVersion() -> tstr`, `dataDir()`, `network()` (`""` when configured without one), `nodeConfig()` (new), `peerId()`, `spr()`, `debug()`, `collectMetrics() -> {tstr:any}`, `updateLogLevel(level)` | sync |
| peers | `connect(peerId: tstr, peerAddresses: [tstr]) -> result` | async → `storageConnect` |
| upload | `uploadUrl(filePath, chunkSize: int, advertise: bool)` → sessionId; manual: `uploadInit(filename, chunkSize, advertise)` → sessionId, `uploadChunk(sessionId, chunk: tstr)`, `uploadFinalize(sessionId)` → **CID**, `uploadCancel(sessionId)` | uploadUrl/uploadChunk async |
| download | `downloadManifest(cid, isPrivate, advertise)`; `downloadToUrl(cid, filePath, local, chunkSize, isPrivate, advertise)` → sessionId (= cid); `downloadChunks(cid, local, chunkSize, isPrivate, advertise)`; `downloadCancel(sessionId)` | async |
| data mgmt | `exists(cid)` → bool; `fetch(cid, isPrivate, advertise)` (waits ≤ 30 s for the manifest, then downloads in the background, **no completion event**); `remove(cid)` → `storageRemoveDone`; `manifests()` → `[{cid, treeCid, datasetSize, blockSize, filename, mimetype}]`; `space()` → `{totalBlocks, quotaMaxBytes, quotaUsedBytes, quotaReservedBytes}`; `getAdvertise(cid)`, `setAdvertise(cid, bool)` | remove async, rest sync |
| names (new) | `namePublish(label: tstr, cid: tstr, seqnum: ? int)`, `nameUnpublish(label)`, `nameRefresh(nameKey)`, `nameResolve(nameKey)`, `nameResolveKey(peerId, label)`, `isNameKey(key)` → bool | `nameUnpublish`, `isNameKey` sync; the rest async (events) |
| headless | `importFiles(path)` — `uploadUrl` for each regular file, no return | fire-and-forget |

Return convention (from the contract): `init`/`start`/`isRunning` return a bare `bool` (no error string — reasons
only on the module's stderr); everything else `StdLogosResult {success, value, error}`.
Default `chunkSize` is 65536.

## Key flows

**Node lifecycle** ([plugin.h L28-L155](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h#L28-L155)):
1. `cfg = loadConfigOrDefault()` — the saved `config.json` migrated to `config-version` 5, or a default; it fills `data-dir`, `log-file`
   and `log-format` and writes nothing. Pass its result to `init`: `init` neither migrates nor fills the log settings.
2. `init(cfg)` — creates the libstorage context; **once per context** (a second call returns
   `false`, [cpp L962-L1041](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L962-L1041)).
   An unknown `network` or a non-boolean `mix-enabled` makes it return `false`. On success the config is written to `config.json` in the
   persistence directory.
3. `start()` → event `storageStart {success, message}`. Already running → succeeds and emits
   immediately; starting/stopping → returns `false` ([cpp L1043-L1096](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L1043-L1096)).
4. `stop()` → `storageStop {success, message}`. **Calling `start()` again after `stop()` is not supported** in 3.1.0-rc1 (3.0.2 allowed it):
   "libp2p does not support restarting a `Switch`: the node comes back broken"
   ([CLAUDE.md](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/CLAUDE.md)).
   `destroy()` frees the context and also stops a running node; it fails while the node is starting or stopping. To restart or apply a
   new config: `destroy` → `init(newCfg)` → `start`. `aboutToUnload` stops and destroys on module unload.

**Upload (file)**: `uploadUrl("/abs/path", 65536, true)` → sessionId; events
`storageUploadProgress {success, sessionId, bytes, total}` (≤ 1 per percent) then
`storageUploadDone {success, sessionId, cid | error}`. The path is opened by the
storage_module process, so it must be readable there (absolute path).

**Upload (stream)**: `uploadInit(filename, chunkSize, advertise)` → sessionId; repeat
`uploadChunk(sessionId, chunk)` (one `storageUploadProgress` per chunk; a failed chunk does not
cancel the session); `uploadFinalize(sessionId)` returns the CID synchronously.

**Download**: optional `downloadManifest(cid, isPrivate, advertise)` →
`storageDownloadManifestDone {success, cid, manifest{manifestVersion, treeCid, datasetSize,
blockSize, filename, mimetype} | error}` (async since 2.0.0); then
`downloadToUrl(cid, "/abs/dest", local=false, 65536, isPrivate, advertise)` →
`storageDownloadProgress {success, sessionId, bytes, total}` … `storageDownloadDone {success,
sessionId, error?}`. `downloadChunks` instead streams `storageDownloadProgress {chunk: <base64>}`
per chunk (not throttled). `local=true` reads only the local repo.

**CIDs**: manifest CID like `zDvZRwzm…` (what you share); `treeCid` like `zDzS…`. A download
replicates the dataset and (with `advertise=true`) serves it onward.

### Names (new in 3.1.0-rc1)

A node shares a dataset CID under a **label**; the DHT keeps a name record that links the name to the CID, and publishing the same label
again points the name at a new CID. A name is addressed either by its **name key** (a CID-shaped DHT key, returned when you publish) or by
the publisher's **peer ID plus the label**. Methods and payloads from the contract
([plugin.h L418-L459](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h#L418-L459),
events [L629-L674](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h#L629-L674)):

| call | returns | outcome event |
|---|---|---|
| `namePublish(label, cid, seqnum?)` | whether the command was sent | `storageNamePublishDone {success, label, cid, nameKey?, error?}`. Succeeds even when the DHT cannot be reached. `seqnum` is optional: absent or `0` = current Unix time in seconds; it cannot be negative or lower than the stored one, and may equal it only for the same CID |
| `nameUnpublish(label)` | sync: whether the local delete succeeded | none. The node stops advertising the record; the record stays in the DHT until it expires |
| `nameRefresh(nameKey)` | whether the command was sent | `storageNameRefreshDone {success, nameKey, error?}`. Reads the record from the DHT and advertises it again unchanged; any node can refresh any name |
| `nameResolve(nameKey)` | whether the command was sent | `storageNameResolveDone {success, nameKey, cid?, error?}`; `cid` is empty when the DHT has no record |
| `nameResolveKey(peerId, label)` | whether the command was sent | `storageNameResolveKeyDone {success, peerId, label, cid?, error?}`; `cid` empty as above |
| `isNameKey(key)` | sync bool: true for a name key, false for a dataset CID; does not ask the DHT | — |

The module's naming doc-test resolves in a loop because the first `nameResolve` attempts can return an empty `cid`
([storage-module-naming.test.yaml](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/doctests/storage-module-naming.test.yaml); not run here).
There is no call that lists the names a node publishes. How the optional `seqnum` is passed over `lp_*` / QtRO (omitted, `null`) is
**unverified**; the doc-test calls `namePublish catalog <cid>` with two arguments through `logosctl`. `nameUnpublish` is renamed
`nameStopPublishing` in v3.1.0-rc2 ([below](#gotchas--open-questions)).

All event payloads: one `tstr` holding JSON ([plugin.h L527-L674](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h#L527-L674));
parse `data[0]`.

## Events

| event | payload (JSON string) | emitted by |
|---|---|---|
| `storageStart` / `storageStop` | `{success, message}` | `start` / `stop` |
| `storageConnect` | `{success, message}` | `connect` |
| `storageUploadProgress` | `{success, sessionId, bytes?, total, error?}` | `uploadUrl`, `uploadChunk` |
| `storageUploadDone` | `{success, sessionId, cid?, error?}` | `uploadUrl` |
| `storageDownloadProgress` | `{success:true, sessionId, bytes, total}` or `{…, chunk: base64}` | `downloadToUrl` / `downloadChunks` |
| `storageDownloadDone` | `{success, sessionId, error?}` | both downloads |
| `storageDownloadManifestDone` | `{success, cid, manifest?, error?}` | `downloadManifest` |
| `storageRemoveDone` | `{success, cid, error?}` | `remove` |
| `storageNamePublishDone` | `{success, label, cid, nameKey?, error?}` | `namePublish` (new) |
| `storageNameRefreshDone` | `{success, nameKey, error?}` | `nameRefresh` (new) |
| `storageNameResolveDone` | `{success, nameKey, cid?, error?}` | `nameResolve` (new) |
| `storageNameResolveKeyDone` | `{success, peerId, label, cid?, error?}` | `nameResolveKey` (new) |

Events are host-wide: any subscriber sees every session's events, including those started by the
package downloader or `storage_ui`. Correlate by `sessionId` / `cid` / `label` / `nameKey`. (The generated contract carries no
`description` for `storageStart`; the header documents it as above.)

## Configuration & presets

`init` takes a JSON object; every key optional (full example in
[plugin.h L45-L111](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.h#L45-L111);
names mirror `conf.nim` in logos-storage-nim, the source of truth per CLAUDE.md; user guide
[index.rst L75-L187](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/docs/index.rst#L75-L187)).

| key | default | notes |
|---|---|---|
| `network` | none in `init`; `loadConfigOrDefault()` sets `logos.test` | presets `logos.test`, `logos.dev` (bootstrap nodes compiled in from `network-presets.json`, 6 SPRs each); an unknown name fails `init`; any `bootstrap-node` overrides it. `codex.dev` was removed and a saved one is dropped on migration ([index.rst L195-L220](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/docs/index.rst#L195-L220)) |
| `bootstrap-node` | `[]` | own network: start the first node with no `network` and `nat: extip:<addr>`, read its `spr()`, give that to the others. `no-bootstrap-node` is gone (a saved `true` drops the `network` on migration) |
| `data-dir` | `<persistence dir>/data` when absent | without it and without a persistence directory `init` fails ([cpp L796-L808](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L796-L808)). 3.0.2: `$HOME/.logos_storage/data` |
| `log-file`, `log-format` | `<persistence dir>/storage.log` (emptied on each `init`), `none` | set by `loadConfigOrDefault()`, not by `init` |
| `listen-port` | `0` (random) | TCP; also carries peer discovery (no UDP disc port since config v3) |
| `nat` | `auto` | or `extip:<IP>`; legacy values are dropped on migration |
| `storage-quota` | 21474836480 (20 GiB) | |
| `mix-enabled` | `false` per docs; `true` from `loadConfigOrDefault()` unless a custom bootstrap is set | with Mix on, the node finds relays and DHT proxies through **service discovery**; `dht-mix-proxy`, `mix-pool` (file) and `mix-pool-json` only *add* your own ([index.rst L324-L376](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/docs/index.rst#L324-L376)). 3.0.2 filled them from compiled-in per-network lists |
| `log-level`, `metrics*`, `max-peers`, `block-ttl` (30d), `nat-*` tuning | see header | `nat-schedule-interval` migrated to `60s` |

`isPrivate=true` tunnels downloads/DHT lookups over Mix (KB/s speeds); full privacy also needs
`advertise=false`. Reading of the migration code: with no saved config, `loadConfigOrDefault()` migrates `{}` from version 0, which
sets `mix-enabled: true`, `nat-schedule-interval: "60s"`, `network: "logos.test"` and the persistence-directory paths
([cpp L674-L770](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L674-L770);
code-derived, unverified at runtime).

## Persistence

- **3.1.0-rc1:** `config.json`, `storage.log` and `data/` live in the module's persistence directory, which the host assigns per instance:
  `~/.local/share/Logos/LogosBasecamp/module_data/storage_module/<id>` for Basecamp on Linux (macOS `~/Library/Application Support/…`,
  Windows `%APPDATA%\…`; `LogosBasecampDev` for source builds), `<config-dir>/data/storage_module/<id>` for `logosctl`
  ([index.rst L83-L113](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/docs/index.rst#L83-L113)).
  Two hosts no longer share a node's files unless they pass the same `data-dir`.
- **Migration from 3.0.x** ([cpp L812-L944](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L812-L944)):
  with no `config.json` in the persistence directory, the module reads `~/.logos_storage/config.json` (`HOME`, or `USERPROFILE` on
  Windows). On `init`, if that saved config predates version 5 and its `data-dir` exists, the directory is **renamed** into the new
  `data-dir`; after the new `config.json` is written, `~/.logos_storage/config.json` is deleted and `~/.logos_storage` removed if empty
  ([cpp L1028-L1037](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L1028-L1037)).
- **Bundled 3.0.2:** `~/.logos_storage/config.json` (last successful `init`) and `~/.logos_storage/data`, per OS user, **not** per Logos
  instance ([cpp L567-L629 @ 7548f41](https://github.com/logos-co/logos-storage-module/blob/7548f41ae189917d58c37f0fb6d3a2700b99f59b/src/storage_module_plugin.cpp#L567-L629)).
- The plugin and `libstorage` must sit in the same directory (`@loader_path` linkage).

## storage_ui

Backend contract [StorageBackend.rep](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/src/StorageBackend.rep):
slots `init(configJson)`, `start/stop/destroy`, `uploadFile(QUrl)`, `downloadFile(cid, QUrl,
totalBytes, isPrivate)`, `cancelDownload(cid)` (new), `downloadManifest(cid, isPrivate)`, `downloadManifests()`, `exists`,
`remove`, `fetch`, names (new: `publishName(label, cid)`, `unpublishName(label)`, `fetchManifestOrName(key, isPrivate)`, which checks
`isNameKey` and either fetches the manifest or resolves the name), `refreshSpace`, `updateUserConfig/getUserConfig`, `getNodeConfig` (new),
debug loggers; props `status` (Stopped/Starting/Running/Stopping/Destroyed), `natReachability`, `mixRunning`; new signals for name
publish/resolve outcomes and `downloadCancelled` / `downloadFailed`. A Names tab lists the names this node publishes
([#105](https://github.com/logos-co/logos-storage-ui/pull/105)).
Defaults it shows ([StorageBackend.cpp L828-L850](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/src/StorageBackend.cpp#L828-L850)):
`data-dir` from `loadConfigOrDefault()` (the module's folder), `listen-port 8500`, `nat-schedule-interval 60s`,
`mix-enabled true`, `network logos.test`. Uploads use `uploadUrl(path, 65536, advertise=true)`; downloads pass
`advertise = !isPrivate`. It calls `namePublish` without a `seqnum`.

Attach logic ([L73-L135](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/src/StorageBackend.cpp#L73-L135),
[L366-L434](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/src/StorageBackend.cpp#L366-L434)):
`init()` returning false while `libstorageVersion().success` is true means "a node another
consumer (the package downloader) already initialised" → attach; `isRunning()` true → treat as
started. A start from `Stopped` destroys the old context first, since a context takes one `init`. On `storageStop` success it
immediately calls `destroy()` ([L154-L185](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/src/StorageBackend.cpp#L154-L185)).
Its dependency on `storage_module` has no range, so the bundled 3.0.2 satisfies it; 3.0.2 has none of the name methods or
`nodeConfig`, which answer bare `null` there (inferred from the contracts, not run: **unverified**).

## Using storage_module from another module

1. `metadata.json`: `"dependencies": ["storage_module"]`; add a flake input **named**
   `storage_module` (the builder resolves a dependency's contract from the same-named input; see
   `stacks/messaging.md` step 2 for the pattern). In Basecamp the module is already present
   (bundled 3.0.2); outside Basecamp it must be installed. If you need names or `nodeConfig`, you need 3.1.0-rc1, and which of the two
   copies Basecamp loads once the catalog one is installed is **unverified**; feature-detect (an unknown method answers bare `null`
   over `lp_*`, so `isNameKey` answering `null` means 3.0.x).
2. Subscribe before acting: C++ `m_logos->storage_module.on("storageUploadDone", [](const
   QVariantList& d){ auto j = QJsonDocument::fromJson(d[0].toString().toUtf8()).object(); })`
   — same for the other events you need; register once (storage_ui guards with a flag).
3. Attach-or-create: `if (!storage_module.isRunning()) { if (!init(loadConfigOrDefault().value)
   && !libstorageVersion().success) fail; start(); /* wait storageStart */ }`. Treat `init == false`
   + live context as "someone else owns it".
4. Never `stop()`/`destroy()` a node you did not create — in Basecamp that is the package
   downloader's node. On 3.1.0-rc1 a stopped node cannot simply be started again.
5. Upload with `uploadUrl(absPath, 65536, true)` and take the CID from `storageUploadDone`
   matched on `sessionId`; or `uploadInit`/`uploadChunk`/`uploadFinalize` for in-memory data.
6. Download with `downloadManifest` (optional, gives size/filename) then `downloadToUrl`; match
   `storageDownloadDone.sessionId == cid`. Use `exists(cid)` / `local=true` for cache hits.
7. Names (3.1.0-rc1): `namePublish(label, cid)` → keep `nameKey` from `storageNamePublishDone`; readers call `nameResolve(nameKey)` (or
   `nameResolveKey(peerId, label)`) and retry while `cid` comes back empty; someone must `nameRefresh` or republish for the record to
   outlive its DHT expiry.
8. Long calls (`downloadManifest`, `remove`, name calls) are async by design; do not block a UI thread on
   events — hop to your own thread before calling back into the module (same rule as delivery).

## Gotchas & open questions

- **Bundled 3.0.2 and catalog 3.1.0-rc1 do not share files, and the newer one takes the older one's data.** A 3.1.0-rc1 `init` on a
  machine where 3.0.2 ran moves `~/.logos_storage/data` into its own persistence directory and deletes `~/.logos_storage/config.json`;
  a 3.0.2 node started afterwards (the bundled package downloader's) would find neither and start from an empty default. Read from the
  code, not run (**unverified**), as is which `storage_module` Basecamp 0.3.2 loads when both are present.
- **3.1.0-rc1 is a pre-release and is already superseded upstream.** v3.1.0-rc2 (2026-11-30, not in the catalog index) renames
  `nameUnpublish` to `nameStopPublishing`, adds a v6 config migration that drops saved `dht-mix-proxy` / `mix-pool-json`, and stops and
  destroys the node off the host thread on unload ([compare](https://github.com/logos-co/logos-storage-module/compare/0108ad3...v3.1.0-rc2)).
  Code calling `nameUnpublish` gets bare `null` on rc2.
- Shared state: one node per host. Your config is ignored if the downloader already ran `init`; your `init` rewrites the saved config
  for every later consumer of that module instance (3.0.2: for every Logos host of the OS user).
- `storage_ui` "Stop" destroys the shared context. Per the #473 doctest the package then installs
  over HTTPS (doctest-derived, not run here); whether the downloader later restarts the node on its
  own is unverified.
- `uploadChunk(sessionId, chunk: tstr)` declares the chunk as text in the contract; whether
  arbitrary binary survives IPC intact is unverified — prefer `uploadUrl` for binary data.
- `fetch` has no completion event; poll `exists(cid)`.
- `init`/`start` return bare `bool`; read the module's stderr / host log for the reason. With the config from
  `loadConfigOrDefault()`, the 3.1.0-rc1 node logs to `storage.log` in the persistence directory with `log-format: none`, so the node
  itself no longer prints to the host's output (the module's own `fprintf(stderr, …)` lines still do).
- `storage_ui/docs/ui-guide.md` still tells users to forward UDP `9090` for discovery
  ([L9](https://github.com/logos-co/logos-storage-ui/blob/aa82e918277a7e9f0541e28ca71d052288f4ebdc/docs/ui-guide.md#L9));
  config v3 removed the discovery UDP port (`disc-port` dropped on migration,
  [cpp L708-L713](https://github.com/logos-co/logos-storage-module/blob/0108ad3785b0382b3f551b3edb8118c375fb60de/src/storage_module_plugin.cpp#L708-L713)).
  Only TCP `listen-port` matters.
- Basecamp 0.3.2's flake pins `logos-storage-module/v3.0.2` and `flake.lock` resolves it to
  `7548f41`, the catalog's 3.0.2 commit, so the bundled copy and catalog 3.0.2 are the same build
  ([flake.nix L37-L38](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/flake.nix#L37-L38),
  [9697d11](https://github.com/logos-co/logos-basecamp/commit/9697d11084b9538fdfdd373b611f05a5680a2c30)).
  The release notes list two pins: #454 "pin logos-storage-module to 0.3.0" (title says 0.3.0; it
  pinned flake tag `v3.0.0`, [a4b9522](https://github.com/logos-co/logos-basecamp/commit/a4b952280b8fb3f256f4b1f9174dda19a2cad5d9),
  not in 0.3.1) and the later bump to `v3.0.2` (#481, 9697d11). The flake is authoritative; the
  title's "0.3.0" is not the module version.
- Node ownership when the node is stopped (Basecamp doctest
  [basecamp-storage-download](https://github.com/logos-co/logos-basecamp/blob/f2fae630737bc56ef8c4bb33ce92ae365ba8abb9/doctests/basecamp-storage-download.test.yaml),
  #473, tests only): with the node stopped from the Storage UI, a package installs over HTTPS and
  nothing but the Storage UI starts the node again; the reinstalled Storage UI starts it when its
  view is created. The same spec says the node now rewrites `config.json` as compact JSON, so
  parse it (`jq`) rather than grep (3.1.0-rc1 writes `config.dump()`, which is compact; for 3.0.2 **unverified**).
- Open: whether `storage_ui` "Stop" then breaks a later *storage-sourced* download beyond falling
  back to HTTPS; the downloader's `start()` is idempotent and re-brings up a stopped node
  ([impl.h L85-L94](https://github.com/logos-co/logos-package-downloader-module/blob/7b0ca8b74acde01c277431a1372092980a3f31df/src/package_downloader_impl.h#L85-L94))
  — against 3.0.2; on 3.1.0-rc1 `start()` after `stop()` is unsupported.

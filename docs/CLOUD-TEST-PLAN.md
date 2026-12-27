# Hyperdrive: read-only acceptance plan (not yet run)

**Off in bFile.** The first portable build has no cloud controls, account setup,
mounts, add-on installer, manifest lookup or rclone download. Keep it that way.
The portable workspace builds the full application with explicit gates in
rf-app. Upstream cloud code is retained. This is a future test plan, not permission
to enable cloud features or deploy a sync engine.

## What the code says (Rusty Files v1.3.4)

- **A read-only mount is not a read-only account.** In
  `crates/rf-app/src/hyperdrive.rs`, Request::Mount passes `read_only=true`
  and `vfs_cache_mode=off` to mount/mount for that drive. Request::Submit
  and Request::Change dispatch separately, without that flag. Under
  `crates/rf-app/src/hyperdrive/`, transfer.rs sends operations/copyfile,
  operations/movefile, sync/copy and sync/move directly to rclone;
  transfer/edit.rs includes operations/deletefile and operations/purge.
  A remote destination can write; even a move **to local** can delete the
  source. Mount protection does not limit these paths. A quiet VFS queue
  alone does not prove safety.
- **Google Drive:** account.rs offers `drive.readonly` versus `drive`.
  Accept only the former on a fresh grant. The OneDrive and Dropbox presets
  start with empty parameters and skip the common option list.
- **OneDrive / SharePoint:** no equivalent read-only picker in this preset.
  The [rclone OneDrive backend](https://github.com/rclone/rclone/blob/v1.76.1/backend/onedrive/onedrive.go#L223-L242)
  supports delegated `access_scopes = Files.Read Files.Read.All Sites.Read.All offline_access`
  for read-only access. Default scopes include Files.ReadWrite and
  Files.ReadWrite.All. Do **not** substitute disable_site_permission: it
  [overrides custom scopes](https://github.com/rclone/rclone/blob/v1.76.1/backend/onedrive/onedrive.go#L621-L625)
  with a write-capable set. Verify actual consent, granted scopes and any
  SharePoint resource token permissions independently; never rely on the label.
- **Dropbox:** [pinned backend](https://github.com/rclone/rclone/blob/v1.76.1/backend/dropbox/dropbox.go#L103-L110)
  requests metadata, content and sharing writes. No verified read-only preset.
  Block it and all other unverified providers. Do not widen permissions to pass.

## Version and supply chain

[Microsoft](https://devblogs.microsoft.com/microsoft365dev/pre-authenticated-tempauth-urls-are-retiring-move-to-microsoft-entra-id-tokens-before-april-1-2027/)
retires pre-authenticated URLs starting **April 1, 2027** for SharePoint and
OneDrive for Business, not OneDrive Personal. [rclone requires 1.76+](https://rclone.org/onedrive/#pre-authenticated-urls)
for authenticated downloads. Keep that minimum even before the cutoff.
The checked-in addons.json pins **1.76.1** for Windows x64 and ARM64.
Run `python portable/check_cloud.py` on every import. It checks version,
archive URL consistency and digest format offline, not archive authenticity.

Upstream rf-app/src/addons.rs fetches a **live** manifest from
https://raw.githubusercontent.com/gelenmedya/rustyfiles/main/addons.json.
Do not connect it. For later lab use only, independently verify the approved
archive from downloads.rclone.org against signed upstream checksums and the
reviewed digest; verify the extracted executable path, hash and actual
`rclone version`. Reject substitutions, PATH fallback, stale installs and
auto-updates. Retest authenticated redirects after the cutoff.

## Gates and evidence

1. **Current ZIP, no sign-in:** on a disposable Windows VM inspect archive,
   menus, settings and command paths. Trace child processes, files, DNS and
   connections through startup, navigation and restart. No Hyperdrive UI,
   rclone process, manifest, icon, installer, add-on download or cloud login.
2. **Later, separately approved lab build only:** snapshot a clean disposable
   Windows VM with no shared folders, synced profile, saved credentials or
   corporate network access. Use only newly created throwaway accounts and
   synthetic files. **Never a work account.** For SharePoint use an isolated
   disposable test tenant only; skip as unproven if unavailable. No production
   data. Separate fixture owner from the read-only client. Revoke old grants.
   Stop before sign-in if write consent is requested or scope is uncertain.
3. **Before connecting**, require a deny-by-default policy before job creation:
   allow metadata listing/stat and a user-selected remote-to-private-local
   copy only. No remote targets, moves, write-back, retries of mutations or
   unrestricted control API. Test forbidden requests against a recording fake
   first. Do not expose a writable credential to the client.
4. **Baseline:** from the independent owner session record paths, IDs, hashes,
   sizes, versions, modified times, trash, sharing and change cursor. Include
   nested files, a large canary and an untouched sentinel. Capture sanitized
   request methods/targets, job creation/completion, retry journals, cache,
   VFS stats and queue continuously; never retain tokens or signed URLs.
5. **List then fetch:** browse the tree. Verify metadata only, no file bodies
   or eager previews. Fetch one selected file on demand, compare local hash
   and confirm no other body fetched. Edit and delete the local copy; verify
   there is no upload or remote delete.
6. **Try to change the source:** via both mounted drive and direct cloud UI,
   try save, overwrite, rename, drag/drop, upload, move out, folder creation,
   file delete and folder purge, online and offline. Require rejection before
   any mutation request or queued job, even if the provider would deny it.
7. **Interrupt a large fetch:** separately cancel, disconnect midway, kill the
   client and reboot offline. Inspect partial files, pending jobs, VFS dirty
   data, persisted queues and retry state before reconnect. Reconnect,
   remount, refresh credentials and restart again. Observe through the full
   retry window and provider audit delay. No delayed writes or replay.
8. **Pass per case only** with matching owner snapshots, no mutation in change
   history/audit or trash, no attempted write on the wire and no transient or
   durable write job. A reverted change, denied server write, missing evidence
   or unknown retry horizon is not a pass. Save redacted logs, versions and
   hashes. Keep disabled on failure or uncertainty. Revoke grants, destroy
   accounts and discard the VM after testing.

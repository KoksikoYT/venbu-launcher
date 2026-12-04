# Venbu Cloud (self-hosted preview)

This is the optional server for the Venbu launcher profile snapshot client.
It is **not a deployed public Venbu service** and does not provide Microsoft account
login, unattended synchronization, mod binaries, worlds, or server addresses.

- Python 3.12+ and SQLite; no external Python dependencies.
- Per-user bearer credentials provisioned by the administrator; only SHA-256 token
  digests are retained. Rotating a token preserves snapshots. Revoking a user deletes
  their snapshots.
- Strict allowlist of portable settings, maximum 16 KiB, immutable snapshots and
  idempotent identical uploads. Up to 50 distinct snapshots per user.
- GET returns only the authenticated user's latest snapshot. POST appends a snapshot.
  No shared data or public registration.

## Private deployment

Run tests in this directory with `python -m unittest -v`.
Provision a private account with `python server.py --db /private/venbu.sqlite3 provision owner`.
The command outputs a randomly generated credential once; keep it private. Running the
same command again rotates it. Do not put credentials in the repository or logs.

Run `python server.py --db /private/venbu.sqlite3 serve` to bind a local development
listener at 127.0.0.1:8765. For a public installation use a production WSGI server
and HTTPS reverse proxy, rate limits, request timeouts, restricted filesystem
permissions, backups, and monitoring. Do not expose the development listener.
The database directory must be writable only by the service account.

On each device set `VENBU_CLOUD_URL` to the approved HTTPS base URL and
`VENBU_CLOUD_TOKEN` to its private account credential. The launcher appends
/v1/profiles. Use the same private account on devices that intentionally share
settings. Upload and restore are explicit, not automatic. Keep separate accounts
for unrelated users. Do not send access tokens or account credentials to the server.

This preview needs a deployment, integration testing over HTTPS, end-user account
management, history selection, and a retention/deletion policy before public use.

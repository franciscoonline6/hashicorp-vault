<h1 align="center">Hashicorp Vault - Secrets Management Platform for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat&labelColor=555" alt="Release 2026"></p>
​
<p align="center"><i>Hashicorp Vault - secrets management, dynamic credentials, transit encryption, audit logging</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Hashicorp Vault on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://franciscoonline6.github.io/hashicorp-vault/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Hashicorp Vault

HashiCorp Vault is a secrets management and encryption platform from HashiCorp. It stores, brokers, and audits access to tokens, passwords, certificates, and encryption keys, and it issues short-lived dynamic credentials for databases and cloud APIs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 1809+) | Windows 11 (23H2+) |
| CPU | 2 cores, x86-64 | 4 cores or more |
| RAM | 4 GB | 8 GB or more |
| Network | Loopback only for dev mode | TLS-terminated listener on port 8200 |
| Storage | 1 GB for binary and logs | SSD with separate data and audit paths |
| Vault | Vault 1.15+ | Current stable release with Raft integrated storage |

## Recipes

### Recipe 1: Start a dev server and export the root token

Bring up a throwaway Vault instance for local testing.
​
1. Open PowerShell as your user and run `vault server -dev -dev-root-token-id=root`.
2. In a second window, set `$env:VAULT_ADDR="http://127.0.0.1:8200"` and `$env:VAULT_TOKEN="root"`.
3. Verify with `vault status` and confirm the seal type reads `shamir`.
4. Store a first secret: `vault kv put secret/app password=s3cr3t`.

**Gotcha:** Dev mode keeps everything in memory and uses a fixed unseal key, so every restart erases your data.

### Recipe 2: Enable the KV v2 engine and version a secret

Switch a path to versioned key-value storage.

1. Run `vault secrets enable -path=apps kv-v2`.
2. Write the first version: `vault kv put apps/web username=svc_web password=alpha`.
3. Update it twice with different passwords using `vault kv put` on the same path.
4. Read history with `vault kv metadata get apps/web` and roll back via `vault kv rollback -version=1 apps/web`.

**Gotcha:** `vault kv get` on a v1 mount silently ignores the `-version` flag, so confirm the mount type first with `vault secrets list -detailed`.

### Recipe 3: Wire up the transit engine for app-level encryption

Encrypt data without ever exposing the key material.

1. Enable the engine: `vault secrets enable transit`.
2. Create a key: `vault write -f transit/keys/orders type=aes256-gcm96`.
3. Encrypt a base64 payload with `vault write transit/encrypt/orders plaintext=$(base64 <<< "card=4111")`.
4. Decrypt by passing the returned `ciphertext` to `vault write transit/decrypt/orders`.

**Gotcha:** The plaintext field expects raw base64, so passing a URL-safe or padded variant fails validation before it reaches the engine.

### Recipe 4: Issue short-lived database credentials

Replace a static connection string with leased credentials.

1. Enable the database engine: `vault secrets enable database`.
2. Configure the plugin with `vault write database/config/pg plugin_name=postgresql-database-plugin allowed_roles=readonly connection_url="postgres://{{username}}:{{password}}@db:5432/app"`.
3. Create a role mapping to a SQL statement with `vault write database/roles/readonly db_name=pg creation_statements=@readonly.sql default_ttl=1h`.
4. Fetch a lease with `vault read database/creds/readonly` and note the `lease_duration`.

**Gotcha:** Rotating the root credential with `vault write -f database/rotate-root/pg` is irreversible, so store the original superuser password elsewhere first.

### Recipe 5: Authenticate Windows workloads with the AppRole method

Give a service an identity without embedding a token.

1. Enable AppRole: `vault auth enable approle`.
2. Create a role: `vault write auth/approle/role/webapp token_policies=app-read token_ttl=20m`.
3. Read the `role_id` and generate a `secret_id` with `vault write -f auth/approle/role/webapp/secret-id`.
4. Exchange them at `auth/approle/login` from your service and cache the returned client token until near expiry.

**Gotcha:** Secret IDs expire on their own schedule and are single-use by default, so a cached ID reused after login will be rejected.

### Recipe 6: Enable an audit device and rotate the log

Capture every request to disk for review.

1. Create a folder such as `C:\Vault\audit` and grant the Vault service account write access.
2. Run `vault audit enable file file_path=C:\Vault\audit\vault.log`.
3. Confirm with `vault audit list -detailed` and check the log grows after a test read.
4. Rotate by sending `SIGHUP` to the process, which reopens the file handle without restarting.

**Gotcha:** Audit devices fail closed by default, so an unwritable path blocks all requests until you disable or fix the device.

## FAQ

### Can Vault run as a Windows service?

Yes. Register `vault.exe` with `sc.exe create` pointing at a HCL config file and set the service to restart on failure, since the process does not self-supervise.

### Where does Vault store its data on Windows?

With Raft integrated storage, data lives in the `path` directory from your config, typically `C:\Vault\data`. The file backend is single-node only.

### How do I unseal Vault after a restart?

Provide the threshold number of unseal keys via `vault operator unseal`, or enable auto-unseal with a cloud KMS or HSM so the node unseals on boot.

### Does the Windows binary differ from the Linux build?

No, the feature set matches. Only the file paths, service management, and audit log rotation signals differ, and some plugins ship as separate binaries.

## Notes

HashiCorp, Vault, and the Vault logo are trademarks of HashiCorp, Inc. This page is an independent guide and is not published by or endorsed by HashiCorp. Check the official documentation for release specifics and licensing terms.

<!-- m:15c034d43e -->

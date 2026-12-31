# Master Guide (license-master CLI)

> **中文版**: [母端使用说明](../母端使用说明.md)

> **Project**: Hufu (虎符) — standalone software license-key verification system
> **Version**: v1.1
> **Intended audience**: Administrators who issue license keys centrally with the Master CLI
> **Companion document**: Master Call Specification (《母端调用规范》)
> **Date**: 2026-08-29

---

## 1. What Is the Master CLI

The Master CLI (`license-master.exe`) is the **issuing center** of Hufu: it receives the machine code submitted by the user, signs a unique license key with the private key, and records an audit log for every issuance. The issuing engine reuses the core library and runs fully offline.

```
User client (collects machine code locally)        Master license-master.exe
──────────────────────────────────────             ─────────────────────────
① Generate machine code (64 hex digits / board:disk)
② Submit the machine code to the administrator ───────►  ③ Issue the license key via the Master
                                                           ④ Send the license key back to the user
⑤ Enter the license key → VerifyLicense → Activation succeeds
```

---

## 2. Getting the Master

### 2.1 Building

```bash
cargo build -p license-master --release
```

Artifact: `target\release\license-master.exe` (a single file with zero external dependencies).

### 2.2 Directory layout (recommended)

| Directory | Purpose |
|------|------|
| `keys\` | Stores private-key files `*.lickey` (**protect strictly**; writeable only by the administrator) |
| `keys\audit.jsonl` | Issuance audit log (auto-generated; do not delete) |

> For production, it is recommended to place `keys` in a controlled directory such as `%PROGRAMDATA%\myapp\keys\`.

---

## 3. Quick Start (Three Steps)

### Step 1: Initialize a Key (one-time)

```bash
set MASTER_KEY_PASS=your-strong-passphrase
license-master.exe init --kid key_001 --dir keys
```

Example output:

```
Key generated and saved encrypted: keys\key_001.lickey
Public key hex (to configure on clients): a5fbdfde59d9ee9159400779268361bccfdb5f35a06363d5f3f8e44b5fafad72
Back up the private-key file and the passphrase offline immediately.
```

- `kid`: the key id (multiple keys can be rotated, e.g. `key_002`)
- The public key hex must be embedded into the client verification library at compile time via `LIC_EMBED_PUBLIC_KEYS` (runtime `LIC_VERIFY_KEYS` applies only to debug builds)
- **The private-key file plus the passphrase must be backed up offline — once they are lost, no more keys can be issued**

### Step 2: Issue a License Key

```bash
set MASTER_KEY_PASS=your-strong-passphrase
license-master.exe issue --app software_a --mid <machine-code> --days 365 --dir keys
```

Expiration policy — pick one of three:

| Parameter | Description |
|------|------|
| `--days 365` | Expires 365 days from today |
| `--exp 1830240000` | Expire at the specified Unix timestamp (seconds) |
| `--never` | Never expires |

Output: the license key (a single-line Base64 string). Copy it and send it to the user.

### Step 3: User Activation

The user enters the license key in the client software; the client calls `VerifyLicense` to verify it. A return value of 1 means activation succeeded.

---

## 4. Command Reference

### 4.1 `init` — Initialize a key

```
license-master.exe init --kid <key-id> --dir <key-directory>
```

- Generates an Ed25519 key pair; the private key is encrypted with Argon2id + AES-256-GCM before it is written to disk
- Prints the public key hex for client configuration
- The passphrase is supplied only through the environment variable `MASTER_KEY_PASS` (command-line plaintext is no longer supported, to prevent leaks via process listings/history, 2026-09-01)

### 4.2 `issue` — Issue a license key

```
license-master.exe issue --app <app-id> --mid <machine-code> (--days N | --exp <seconds> | --never) --dir <key-directory> [--kid <key-id>] [--force]
```

| Parameter | Required | Description |
|------|:----:|------|
| `--app` | ✅ | App id, e.g. `software_a`; license keys for different apps are not interchangeable |
| `--mid` | ✅ | Client machine code (compact format `board_hash:disk_hash`, 32 hex digits each) |
| `--days/--exp/--never` | ✅ | Expiration policy; choose exactly one of the three |
| `--dir` | ✅ | Key directory |
| `--kid` | — | Key id; defaults to `key_001` |
| `--force` | — | Skips the duplicate-issuance guard for the same kid+app+machine code (reissue scenario; requires human confirmation) |

**Note**: re-issuing for the same `kid + app + machine code` is blocked (to prevent accidental duplicate issuance). When the user has lost their license key, use `--force` to reissue (a new license key is generated). The audit record stores only the license-key fingerprint (SHA-256) and no longer keeps the re-issuable plaintext full key (2026-09-01, anti-leak).

### 4.3 `verify` — Self-check verification

```
license-master.exe verify --license <license-key> --mid <machine-code> --dir <key-directory>
```

Run a self-check immediately after issuing; `Verification passed ✓` confirms that the license key is valid.

### 4.4 `audit` — View issuance records

```
license-master.exe audit --dir <key-directory>
```

Prints all issuance records: time, kid, app, expiration time, machine-code hash, and the **license-key SHA-256 fingerprint** (the plaintext full key of legacy v1.1 records can still be displayed). Both the machine code and the license key are stored as SHA-256 fingerprints, protecting device privacy and the license key (the license key is a distributable credential and is never stored in plaintext, 2026-09-01).

---

## 5. Passphrase Management

- **Sole source**: environment variable `MASTER_KEY_PASS` (the command-line `--pass` was removed as of 2026-09-01 to keep the passphrase out of process listings / Shell history)
  ```bash
  set MASTER_KEY_PASS=your-strong-passphrase
  ```
- The passphrase is **not hard-coded** in code or configuration files; forgetting the passphrase means the private key is permanently lost

---

## 6. Key Rotation

1. Generate a new key: `init --kid key_002`
2. Append the new public key to the client build's compile-time `LIC_EMBED_PUBLIC_KEYS` and rebuild/distribute the verification library (multiple kids can coexist):
   ```text
   LIC_EMBED_PUBLIC_KEYS=key_001=public-key-hex-1;key_002=public-key-hex-2
   ```
3. After the transition period, remove the old public key from `LIC_EMBED_PUBLIC_KEYS` in a new build to retire the old key (old license keys then become invalid)

---

## 7. FAQ

**Q1: Issuing fails with "invalid machine-code format"?**
`--mid` must be the compact format `board_hash:disk_hash` (32 hex digits each). Check that the machine code submitted by the user is complete (copy-and-paste is recommended; avoid typing it by hand).

**Q2: Issuing fails with "a license key has already been issued for this machine code"?**
A key has already been issued for the same `kid + app + machine code`. If the user has lost their license key and needs a reissue, add `--force` to issue again (a new license key is generated).

**Q3: Private-key passphrase incorrect?**
Check that the `MASTER_KEY_PASS` environment variable matches the one used at initialization. With an incorrect passphrase the private key cannot be recovered.

**Q4: Activation on the user's side reports "machine mismatch"?**
The machine code differs from the one used at issuance (the user may have replaced the motherboard). Ask the user to generate a new machine code and issue again.

**Q5: Does the Master need a network connection?**
No. It runs fully offline.

---

## 8. Security Notes

- [ ] Keep the private-key file and the passphrase in **separate offline storage**, under two-person back-to-back custody
- [ ] Restrict the `keys` directory to administrator write access
- [ ] Archive the audit log (`audit.jsonl`) regularly to prevent tampering
- [ ] Configure only public keys on the clients; **never include the private key**
- [ ] For high-value scenarios, clients should double-check the verification result

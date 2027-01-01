# Hufu — User Guide

> **中文版**: [使用说明](../使用说明.md)

> **Intended readers**: software administrators, software end users
> **Version**: v1.2.1

This document explains how to **issue** and **use** license keys; it does not cover technical development details (for developer integration, please refer to the *Integration Wiki*).

---

## Table of Contents

- [1. System Overview](#1-system-overview)
- [2. Roles and Workflow](#2-roles-and-workflow)
- [3. Administrator: Issuing License Keys with the Generator](#3-administrator-issuing-license-keys-with-the-generator)
  - [3.1 Starting the Generator](#31-starting-the-generator)
  - [3.2 Generating a Key Pair for the First Time](#32-generating-a-key-pair-for-the-first-time)
  - [3.3 Importing an Existing Key](#33-importing-an-existing-key)
  - [3.4 Issuing a License Key](#34-issuing-a-license-key)
  - [3.5 Verification Test](#35-verification-test)
- [4. Software Users: Activating the Software](#4-software-users-activating-the-software)
  - [4.1 Obtaining the Machine Code](#41-obtaining-the-machine-code)
  - [4.2 Submitting the Machine Code](#42-submitting-the-machine-code)
  - [4.3 Entering the License Key](#43-entering-the-license-key)
- [5. Frequently Asked Questions](#5-frequently-asked-questions)

---

## 1. System Overview

This system provides **one-machine-one-code** licensing for **stand-alone offline software**, preventing the software from being copied and run on other computers at will.

The system consists of three parts:

| Component | Used by | Purpose |
|-----------|---------|---------|
| **Generator** (`license-generator.exe`) | Administrator | Generates keys and issues license keys |
| **Verification library** (`license_verify.dll`) | Embedded in the software | Verifies whether a license key is valid |
| **License key** | End user | A string of characters used to activate the software |

**Core principle**: a license key is bound to the computer's **motherboard + disk** hardware, so the same license key can only be used on one computer. Replacing the motherboard requires a new activation; replacing the disk does not affect it.

---

## 2. Roles and Workflow

```
Administrator                              Software User
─────────────                              ─────────────
① Open the Generator and generate a key pair
   (only needed once on first use; keep the private key file safe)

                                            ② When the software is not activated, it automatically shows the machine code

③ Receive the machine code submitted by the user
④ Enter the machine code into the Generator and issue a license key
   Send the license key to the user ────────────────────►
                                            ⑤ Enter the license key into the software
                                            ⑥ Activation succeeds and the software can be used normally
```

---

## 3. Administrator: Issuing License Keys with the Generator

### 3.1 Starting the Generator

Double-click to run `license-generator.exe`. The UI is in Windows 10 style with a navigation bar on the left:

- **Key Management**: generate/import keys
- **Issue License Key**: issue license keys to users
- **Verification Test**: test whether a license key is valid

### 3.2 Generating a Key Pair for the First Time

> You must generate a key pair on first use. **Store the private key file carefully** — if it is lost, license keys can no longer be issued.

1. Go to the **Key Management** page
2. Under **Generate New Key Pair**, fill in:
   - **Key Identifier (kid)**: give the key a name, e.g. `key_001` (must be non-empty, without whitespace/control chars, and cannot contain `=`, `;`, `/`, `\`, `:`, `..`, or start with `.`)
   - **Encryption passphrase**: at least 8 characters, used to encrypt the private key file (be sure to remember it)
3. Click **Generate and Export Private Key File**
4. Choose a save location; you get a `.lickey` private key file (**back it up carefully**)
5. At the bottom of the page, **Current Key** shows the public key hex and provides a one-click copy button for the `kid=hex` format used to embed trusted keys via `LIC_EMBED_PUBLIC_KEYS` at release build time

### 3.3 Importing an Existing Key

If you have generated a key before, or have switched computers:

1. Go to the **Key Management** page
2. Under **Import Private Key File**:
   - Click **Browse…** to select the `.lickey` file
   - Enter the encryption passphrase set when the key was generated
3. Click **Import**

### 3.4 Issuing a License Key

1. Go to the **Issue License Key** page
2. Fill in the issuing information:
   - **Application Identifier (app)**: the software identifier, e.g. `software_a` (distinguishes different products; **must never be changed once released**, or all previously issued keys for that product will be invalidated)
   - **Machine Hardware Code (mid)**: the compact machine code submitted by the user, in `board_hash:disk_hash` format (32 hex chars each, e.g. `abc123...:def456...`; the motherboard dimension must be present or issuance is rejected fail-closed)
   - **Expiration date**: choose the license key's expiration date (past dates are rejected), or tick **Never expires**
3. Click **Issue License Key**
4. The **License Key** text box below generates a string of characters; click **Copy License Key** or **Save to File**
5. Send the license key to the user

> **Note**: the machine code must **exactly match** the one submitted by the user; otherwise the user will be prompted with **Machine mismatch** when activating.

### 3.5 Verification Test

To confirm that a license key is valid before issuing it:

1. Go to the **Verification Test** page
2. Click **Generate Machine Code** to view this machine's machine code
3. Fill that machine code back into the **Issue License Key** page and issue a key
4. Return to the **Verification Test** page, paste the license key into the **Verify License Key** box, and click **Verify**
5. If **Verification passed** is shown, the license key is valid

---

## 4. Software Users: Activating the Software

### 4.1 Obtaining the Machine Code

When the software is not activated, it shows this machine's **machine code** (compact format `board_hash:disk_hash`, e.g. `a1b2...:c3d4...`, each a 32-character hex value). If the software does not show it automatically, contact the administrator to learn how to view the machine code.

### 4.2 Submitting the Machine Code

Submit the complete machine code to the administrator (copy and paste it — do not type it by hand, to avoid errors). The administrator will issue a license key based on the machine code.

### 4.3 Entering the License Key

1. Receive the license key sent by the administrator
2. Paste the license key into the activation input box of the software
3. Click **Activate**
4. After activation succeeds, restart the software or simply start using it normally

---

## 5. Frequently Asked Questions

**Q1: Activation shows **Machine mismatch**?**
The license key does not correspond to the computer whose machine code was submitted. Confirm that you are activating on the same computer. If the motherboard has been replaced, obtain the machine code again and ask the administrator to issue a new license key.

**Q2: Will activation be lost after replacing the hard drive/disk?**
No. This system binds only to the motherboard + disk, and the disk has a lower weight — replacing the disk alone does not affect the activation.

**Q3: Activation was lost after replacing the motherboard or the computer?**
Yes. The motherboard is the core binding item; after replacing the motherboard or the computer, you need to activate again.

**Q4: Can a license key be copied and used on another computer?**
No. A license key is bound to the machine hardware; copying it to another computer shows **Machine mismatch**.

**Q5: What if I forget the private key passphrase?**
It cannot be recovered. The private key file is encrypted with the passphrase; if you forget it, license keys can no longer be issued, and you need to generate a new key pair and have all users activate again. **Be sure to keep the passphrase and the private key file safe.**

**Q6: What if the license key has expired?**
Contact the administrator to issue a new license key.

**Q7: Will activation fail after reinstalling the operating system?**
Reinstalling the OS usually does not change the motherboard or the disk, so the license key remains valid. If activation does fail, simply activate again.

# Security Policy

## Security Matters

**CoPanda** handles your clipboard history—that can include sensitive stuff. I take security seriously because you're trusting this tool with content that might be personal or confidential.

**This isn't corporate security theater.** This is a personal project shared with the community. It's built on trust—transparency in the code, responsibility when issues come up, and treating security researchers as partners.

I'm not protecting a brand or business. I'm protecting _you_ and everyone using this tool.

---

## 🔒 What We Do to Keep You Safe

### Privacy by Design

- **100% Local Storage** — Your clipboard history never leaves your machine. No cloud sync, no telemetry, no remote servers.
- **Sensitive Data Exclusion** — Content the source app marks as secret or concealed is never read, so it never reaches the history. Most password managers (1Password, Bitwarden, etc.) mark what they copy; content without that mark is stored like any other copy.
- **No Tracking** — I don't collect anything. No analytics, no usage data, nothing.

### Security Features

- **Local SQLite Database** — Your clipboard history is stored in a local database on your machine, not in the cloud.
- **Configurable Retention** — Automatically delete old clipboard items based on your retention settings.
- **Open Source** — Every line of code is public. You can inspect, audit, and verify what we're doing.
- **Signed Updates** — Every installer the updater offers is signed with minisign, and the public key is compiled into the application. The signature is checked before anything is installed, so a compromised mirror cannot hand you a different binary: an update that does not verify is refused rather than installed. Each signature is bound to its exact version, so an older release cannot be served under a newer number, and the download address is checked against this repository's releases before a single byte is downloaded.
- **Nothing That Locks You Out** — CoPanda never blocks a version you already have. An update is an offer; your history is yours and stays reachable whether you take it or not.

### Development Practices

- **Written in Rust** — One workspace, with `unsafe` confined to the two crates that talk to the operating system and denied everywhere else by the compiler.
- **Dependencies Audited on Every Change** — `cargo-deny` checks advisories and licences in CI, and the build fails on a warning.
- **Dependency Updates** — We regularly update dependencies to patch known vulnerabilities.
- **Code Reviews** — A maintainer reads every outside contribution before merging it.

---

## 🚨 Supported Versions

Security updates are provided for:

| Version | Supported |
| :--- | :--- |
| 3.x (latest release) | ✅ Actively Supported |
| Pre-releases (`-rc`, `-beta`) | ✅ Actively Supported |
| 2.x and older | ❌ Not Supported (please update) |

**We strongly recommend always using the latest version** from the [Releases Page](https://github.com/rgdevment/CopyPaste/releases/latest).

---

## 🐛 Reporting a Vulnerability

If you discover a security vulnerability in **CoPanda**, please help us protect our users by reporting it responsibly.

### What Qualifies as a Security Vulnerability?

**Please report:**

- ✅ Unauthorized access to clipboard history
- ✅ Privilege escalation issues
- ✅ Data leakage or unintended storage of sensitive information
- ✅ Injection attacks (SQL, command, etc.)
- ✅ Bypass of sensitive data exclusion mechanisms
- ✅ Critical bugs that could lead to data loss or corruption

**Not security issues:**

- ❌ Feature requests or enhancements
- ❌ General bugs that don't have security implications
- ❌ Issues with third-party dependencies (report those upstream)
- ❌ Windows SmartScreen warnings (see the [installation guide](https://www.copanda.app/docs/installation/) for explanation)

### How to Report Securely

**DO NOT** open a public GitHub issue for security vulnerabilities. Instead, use one of these private channels:

#### 📧 Email (Simplest & Direct)

Send an email to: **<rgdevment@tisty.app>**

**Subject:** `[SECURITY] Brief description of the issue`

This is the fastest way to reach us. We check email daily and will respond within 48 hours.

#### 🔒 GitHub Security Advisory (Alternative)

1. Go to the [Security tab](https://github.com/rgdevment/CopyPaste/security) in the repository
2. Click **"Report a vulnerability"**
3. Fill in the details using the template provided
4. Submit privately — only maintainers will see it

**Choose whichever method is most comfortable for you.** What matters is that we hear from you.

**Include in your report:**

- **Description** — Clear explanation of the vulnerability
- **Impact** — What could an attacker do? Who is affected?
- **Steps to Reproduce** — How can we reproduce the issue?
- **CoPanda Version** — Which version is affected?
- **OS and version** — e.g., Windows 11 23H2, macOS Sequoia 15.1
- **Proof of Concept** (optional) — Code or screenshots demonstrating the issue
- **Suggested Fix** (optional) — If you have ideas on how to fix it

### What Happens Next?

1. **Acknowledgment (Within 48 Hours)**
   - I'll confirm I received your report
   - I'll let you know if I need more information

2. **Investigation (1-7 Days)**
   - I'll reproduce and analyze the issue
   - Assess severity and impact
   - Develop a fix

3. **Resolution**
   - Create a patch and test it thoroughly
   - Coordinate a release timeline with you
   - Credit you in the release notes (if you want)

4. **Disclosure (After Fix is Released)**
   - Publish a security advisory
   - Notify users to update
   - You can publicly disclose (coordinated disclosure)

### Response Time Expectations

| Severity | Response Time | Fix Target |
| :--- | :---: | :---: |
| **Critical** (Remote code execution, data breach) | 24 hours | 1-3 days |
| **High** (Privilege escalation, significant data leak) | 48 hours | 3-7 days |
| **Medium** (Limited scope, requires user interaction) | 3 days | 1-2 weeks |
| **Low** (Minimal impact, edge cases) | 1 week | Next release |

**I'm one person** (with community help), but I take security seriously. If you don't hear back within the expected timeframe, please follow up—things might've gotten lost.

---

## 🤝 Responsible Disclosure

I believe in **coordinated disclosure** to protect users:

- **Please give me reasonable time to fix the issue** before publicly disclosing it
- I aim to release fixes within 7 days for critical issues
- I'll work with you on a disclosure timeline that protects users
- I'll credit you in the release notes (unless you prefer to remain anonymous)

### My Promise to Security Researchers

**I WILL:**

- ✅ Treat you with respect and gratitude—you're helping protect users
- ✅ Respond promptly to your report (within 48 hours)
- ✅ Keep you updated throughout the investigation and fix process
- ✅ Credit your work publicly (if you want)
- ✅ Be transparent about the timeline and progress

**I will NEVER:**

- ❌ Threaten legal action against good-faith security researchers
- ❌ Ignore or dismiss legitimate reports
- ❌ Retaliate against reporters in any way
- ❌ Use intimidation tactics or silence critics
- ❌ Blame you for finding vulnerabilities in the code

**Security research makes everyone safer.** I'm grateful for your work and will treat you as a valued partner in protecting the community.

---

## 🏆 Security Researchers Hall of Fame

We're grateful to the security researchers who help make **CoPanda** safer:

<!-- This section will be updated as we receive and resolve security reports -->

- _No security issues reported yet. Help us stay secure!_

**Want to be listed here?** Report a verified security vulnerability and choose to be credited. We'll add your name (or handle) and a link to your profile if you'd like.

---

## 📚 Additional Security Resources

### For Users

- **Keep CoPanda Updated** — Nothing updates without your say: Settings → About offers a new version and installs it when you press Update, or, once you turn on Update automatically, downloads it on its own and installs it the next time CoPanda starts. The Microsoft Store copy updates through the Store; a Homebrew or winget copy updates itself the same way
- **Review Clipboard History** — Periodically check what's being stored and delete sensitive items
- **Configure Retention** — Set shorter retention periods if you handle highly sensitive data
- **Use Password Managers** — Most mark what they copy as secret, and CoPanda never reads content marked that way. Check yours once: copy a credential and make sure no entry appears

### For Developers

- **Read the Code** — The entire codebase is open source: [CoPanda Repository](https://github.com/rgdevment/CopyPaste)
- **Review Dependencies** — Every package and crate that ships is listed in [THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md), with its licence text in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md)
- **Security Best Practices** — Follow secure coding guidelines when contributing

---

## 🔐 Cryptographic Disclosure

**CoPanda does not encrypt the history on your machine. It can encrypt a backup with a password.**

### The history on your machine

- Clipboard history is stored in **plaintext** in a local SQLite database
- Database files are protected by **OS-level file system permissions** (Windows and macOS)
- No encryption is applied to stored clipboard data

**Why?**

- CoPanda runs as your user, so a key would have to live where your user can reach it (DPAPI on Windows, the Keychain on macOS). Anything running as you could read it, just as it can read the history today
- Theft of the machine is what full-disk encryption covers: **BitLocker** on Windows, **FileVault** on macOS. Turn it on if it is not
- Encryption would add key management and recovery problems without protecting against anything the two points above leave open

### Backups

A backup is the one copy of the history that leaves the machine: a USB drive, cloud storage, an email. Full-disk encryption no longer covers it there, so when you export you can protect it with a password.

- **Format:** [age](https://age-encryption.org/v1) with a passphrase. The file starts with `age-encryption.org/v1` and can be opened with the standard `age` tool, without CoPanda: `age -d -o history.db backup.cpbackup`
- **Key:** derived from the password with **scrypt**. The work factor is measured on the machine that exports, the way `age` itself does it: the lowest that takes at least one second there, kept between 2^18 and 2^20 (256 MiB to 1 GiB of memory). A restore refuses anything above 2^20, below the `age` tool's own limit of 2^22
- **Cipher:** the history is encrypted with **ChaCha20-Poly1305** in authenticated chunks. A wrong password, or a file changed after it was made, is refused with a clear message instead of being read
- **Purely symmetric:** there is no RSA and no elliptic curve involved, so attacks on public-key cryptography, quantum ones included, do not apply. Each file is encrypted under its own random 128-bit key; Grover's algorithm gives at best a square-root speed-up that cannot be usefully split across machines, which is why 128-bit symmetric keys are not considered within reach of a quantum computer
- **The password is the weak point:** CoPanda asks for at least 12 characters and asks for it twice. It is kept in memory only as long as the export or the restore runs, is wiped when it is dropped, and never reaches the log or the settings
- **No recovery:** if you forget the password, the backup cannot be opened. Nobody can recover it, CoPanda included
- **No plaintext copy outside the data folder:** while exporting, the unencrypted copy is written inside CoPanda's own data folder, next to the history it comes from, and deleted as soon as it has been encrypted, also when something fails. Restoring decrypts into a private folder in the same place and deletes it when done
- A backup without a password is still valid, and is restored as before

---

## 💬 Questions or Concerns?

We're here to help and answer questions:

- **Security Questions:** Email us at **<rgdevment@tisty.app>** — we're happy to discuss concerns privately
- **General Questions:** [Open an issue](https://github.com/rgdevment/CopyPaste/issues/new/choose) — ask publicly, we'll answer openly
- **Vulnerability Reports:** Use the private channels above — never post security issues publicly
- **Policy Feedback:** [Open an Issue](https://github.com/rgdevment/CopyPaste/issues/new) — help us improve this policy

**Security is everyone's responsibility.** Thank you for helping keep **CoPanda** safe for everyone using it.

**Remember:** If you're unsure whether something is a security issue, reach out anyway. I'd rather have a conversation than miss a real problem.

---

<div align="center">
  <p><em>Built securely, transparently, and with ❤️.</em></p>
</div>

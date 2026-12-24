# Security Policy

## Supported Versions

Only the latest code on the `main` branch receives security updates.

| Version | Supported |
|---|---|
| `main` | Yes |
| Older commits and feature branches | No |

## Reporting a Vulnerability

Do not open a public GitHub issue for a security vulnerability.

Report vulnerabilities privately through GitHub Private Vulnerability Reporting:

1. Open the **Security** tab of `Tlerd/MON-Sport` on GitHub.
2. Select **Advisories** and click **Report a vulnerability**.
3. Describe the issue, the affected component or endpoint, and steps to reproduce it.
4. Include any proof of concept or impact details that help confirm the bug.

## Scope

In scope:

- The MONSPORT API (`apps/api`, `apps/api-rs`), web app (`apps/web`), mobile app (`apps/mobile`), and shared packages (`packages/`).
- Authentication, authorization, booking, match, finance, MCP, and OAuth flows in this repository.

Out of scope:

- Upstream third-party dependencies (report those to the upstream maintainer).
- Issues that require physical access or a compromised maintainer device.
- Automated scanner findings without reproducible impact.

## Response Expectations

- The maintainer reviews reports in the private GitHub advisory thread.
- No fixed response or fix timeline is guaranteed.
- Wait for a fix on `main` before disclosing the vulnerability publicly.

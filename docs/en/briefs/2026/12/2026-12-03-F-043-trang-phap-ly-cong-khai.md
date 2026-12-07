---
style: ste80
lang: en
---

# F-043: Operating regulations, privacy policy, contact and complaints pages

Status: accepted
Source: `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, criteria C1, C2, C14, C17, V2, V13, and section "Việc agent làm được trong code", row 1. Legal sources in the "Research" table. agy (`gemini-4-neon-high`) reviewed the first draft: 5 high, 6 medium, 2 low. This version fixes all 13 points.

## Goal

Everyone, including unauthenticated users, can read three public pages on the web and app: "Operating Regulations", "Privacy Policy", and "Contact and Complaints". The content has a single source in `packages/shared`, with a version number and an effective date. The consent checkbox on registration links to these pages. No page and no notice promises anything the app does not do yet.

## Non-goals

| Non-goal | Why it is out | When it comes back |
|---|---|---|
| Storing the document version together with consent evidence. Staff consent checkbox in `apps/web/src/features/staff/StaffSection.tsx` | Brief F-044 | F-044 |
| Online complaint form and admin handling page | Brief F-046 | F-046 |
| Self-service account deletion | Brief F-045 | F-045 |
| Mandatory information on the court booking form before submission (Decree 248/2026 Art. 15 Cl. 2, Law 19/2023 Art. 37 Cl. 1) | Changes the court booking form on web and app. Needs a separate brief | Brief after F-046 |
| Real legal entity name, tax code, address, email, and phone number | Project owner has not formed a legal entity yet (`HUMAN_DECISIONS.md`, row 82) | When row 82 is ready |
| Closing public registration until a legal entity exists | Product decision of the project owner | Open question 1 |
| Asking age and requesting representative consent when the user is under 16 | Changes the registration flow. The "child" age has no source reference yet | Open question 3 |

## Research

The agent opened these texts on 03/12/2026. Recheck after 03/03/2027.

| Requirement | Legal basis | URL |
|---|---|---|
| Operating regulations include operator information, privacy policy, rights and obligations of the parties, and complaint resolution method. Written in Vietnamese, placed in a visible location | Law 122/2025/QH15 Art. 11 Cl. 1 a–d, Cl. 2 | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/01/luat122.2025.qh15.pdf |
| Platforms with online ordering add pricing policy, conditions and limits, service delivery method, payment, and cancellation and refund policy | Law 122/2025 Art. 11 Cl. 3 a, c. Decree 248/2026 (including Art. 9 Cl. 2, Art. 16; article numbers on pricing, payment, and service delivery method not yet verified against the original PDF) | same as above. https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/7/248-ndcp.signed.pdf |
| Operator information: name, address, business registration number or personal tax code | Decree 248/2026 Art. 4 | same as Decree 248 |
| Rights and obligations of the operator, seller (venue owner), and buyer, including account suspension and termination | Decree 248/2026 Art. 6 Cl. 1–3 | same as Decree 248 |
| Ranking criteria when the platform orders venues or matches | Decree 248/2026 Art. 11 | same as Decree 248 |
| Link from the home screen, with a clear label | Decree 248/2026 Art. 17 Cl. 1 point a | same as Decree 248 |
| Privacy policy has 8 mandatory sections. First four sections: purpose and scope of collection, scope of use, retention period, persons with access | Decree 248/2026 Art. 5 Cl. 1 a–d | same as Decree 248 |
| Last four sections: security measures, how to view and edit, how to delete or restrict, data complaint process | Decree 248/2026 Art. 5 Cl. 1 đ–h | same as Decree 248 |
| Consent is valid only when the user knows the data types, purpose, data controller, and their rights | Law 91/2025/QH15 Art. 9 Cl. 2 a–c | https://datafiles.chinhphu.vn/cpp/files/vbpq/2025/7/91qh.signed.pdf |
| Respond to data rights requests within 2 business days. Completion deadlines per right: see section "Data rights deadlines" | Decree 356/2025/ND-CP Art. 5 | https://congbao.chinhphu.vn/van-ban/nghi-dinh-so-356-2025-nd-cp-468371.htm |
| Storing on a foreign provider's cloud counts as cross-border data transfer | Decree 356/2025 Art. 17 Cl. 1 point a | same as Decree 356 |
| Legal representative exercises rights on behalf of a child. Processing to publish or disclose private life or personal secrets of a child aged 7 or older requires consent of both the child and the representative | Law 91/2025 Art. 24 | same as Law 91 |
| Provide an online complaint channel, steps, initial response deadline, and expected resolution time for each issue type | Decree 248/2026 Art. 7 Cl. 1–4 | same as Decree 248 |
| Provide a public complaint contact point. Negotiate within 7 business days from receiving the request | Law 19/2023/QH15 Art. 39 Cl. 3 points a, e. Law 19/2023 Art. 57 Cl. 2 | https://datafiles.chinhphu.vn/cpp/files/vbpq/2026/3/47-vbhn-vpqh.pdf |

### Data rights deadlines

The agent read Decree 356/2025 Art. 5 on 03/12/2026. All rights have an initial response deadline of 2 business days. Completion deadlines are counted in calendar days, not business days.

| Right | Decree 356/2025 Art. 5 | Completion | Via processor or third party | Maximum one-time extension |
|---|---|---|---|---|
| Withdraw consent, restrict, object | Cl. 2 | 15 days | 20 days | 15 days |
| View, edit, provide data | Cl. 3 | 10 days | 15 days (edit) | 10 days |
| Delete | Cl. 4 | 20 days | 30 days | 20 days |
| Request protective measures | Cl. 5 | 15 days | None | 15 days |

When extending, the data controller notifies the user of the reason. Law 91/2025 does not define the "child" age and does not refer to the Law on Children. This point is UNSETTLED.

## Acceptance criteria

Each criterion has one test. The test name starts with the label, for example `AC-1`.

| Label | Given | When | Then |
|---|---|---|---|
| AC-1 | `packages/shared/src/legal/` | Read `LEGAL_DOCS` | Contains 3 documents `QUY_CHE`, `BAO_MAT`, `LIEN_HE`. Each document has `title`, `path` (`/quy-che`, `/chinh-sach-bao-mat`, `/lien-he`), and `sections`. Each section has `id`, `heading`, and `paragraphs`. `LEGAL_DOCS_VERSION` matches `YYYY-MM-DD`. `LEGAL_DOCS_EFFECTIVE` matches `DD/MM/YYYY` |
| AC-2 | `LEGAL_DOCS.QUY_CHE` | Read `id` of sections | Contains all of `chu-quan`, `quyen-nghia-vu`, `khoa-tai-khoan`, `dat-san`, `thanh-toan`, `huy`, `xep-thu-tu`, `khieu-nai`, `bao-mat` |
| AC-3 | `QUY_CHE`, sections `quyen-nghia-vu`, `dat-san`, `thanh-toan`, `huy`, `xep-thu-tu` | Read `paragraphs` | `quyen-nghia-vu` refers to MONSPORT, venue owner, venue staff, and player. `dat-san` states 30-minute increments, 1-hour minimum, 2-hour confirmation deadline and no later than 1 hour before start time (BR-2, BR-3, BR-7 to BR-9). `thanh-toan` states the app collects no money, charges no platform fee, payment is at the court, MONSPORT does not hold or refund money. `huy` states BR-11, BR-12, BR-16 to BR-18, the 6-hour limit when a host cancels a match with a confirmed booking, the host cannot leave a standalone match, and a venue owner cancelling a confirmed booking cancels the attached match. `xep-thu-tu` states venues are ordered by name A to Z, matches by start time, and there is no paid ranking boost |
| AC-4 | `LEGAL_DOCS.BAO_MAT` | Read `id` of sections | Contains the 8 sections of Decree 248/2026 Art. 5 Cl. 1: `muc-dich`, `pham-vi-su-dung`, `thoi-gian-luu`, `nguoi-truy-cap`, `bien-phap`, `xem-sua`, `xoa-han-che`, `khieu-nai-du-lieu`. Also contains `ben-kiem-soat`, `ra-nuoc-ngoai`, `tre-em` |
| AC-5 | `BAO_MAT`, sections `ra-nuoc-ngoai`, `tre-em`, `xem-sua` | Read `paragraphs` | `ra-nuoc-ngoai` states Google Cloud Singapore, Google on sign-in, Web Push via Google, Apple, Mozilla, Microsoft, AI clients via MCP, Google Fonts (while not yet self-hosted), and SMS provider (real sending not yet enabled). `tre-em` states Article 24 Law 91/2025/QH15, legal representative exercises rights, dual consent when publishing/disclosing private life of a child aged 7 or older, and states the app does not verify age yet. `xem-sua` states full self-view, self-edit, and self-download of a copy are not available yet, 2-business-day initial response and 10-day deadline (15 days via processor/third party, 1-time 10-day extension). `xoa-han-che` states 15 days for withdrawing consent and restriction (20 days via processor/third party), and 20 days for deletion (30 days via processor/third party), with 1-time extension |
| AC-6 | `LEGAL_DOCS.LIEN_HE` | Read `paragraphs` | Contains the contact point taken from `OPERATOR_INFO` and complaint steps. Contains the 2-business-day initial response deadline. Contains expected resolution deadlines for bookings, accounts, and personal data. Contains commitment to negotiate within 7 business days. Contains a sentence: the official intake channel is not open yet, and the deadlines apply once MONSPORT publishes the contact point |
| AC-7 | `OPERATOR_INFO` | Read all fields, and full text of `LEGAL_DOCS` and `PRIVACY_NOTICE` | All fields of `OPERATOR_INFO` equal "Đang cập nhật". Full text does not match `/\b0\d{8,9}\b/`, `/@/`, `/\b\d{10}(-\d{3})?\b/`, "Công ty TNHH", "Công ty Cổ phần" |
| AC-8 | Web, all roles including unauthenticated | Open `/quy-che`, `/chinh-sach-bao-mat`, `/lien-he` | Each page shows the title, the label "Draft, not yet in official operation", the line "Version `<LEGAL_DOCS_VERSION>`, effective `<LEGAL_DOCS_EFFECTIVE>`", and all sections |
| AC-9 | Web, player and venue owner pages | View `<footer>` | Contains links "Operating Regulations" (`/quy-che`), "Privacy Policy" (`/chinh-sach-bao-mat`), "Contact and Complaints" (`/lien-he`) |
| AC-10 | Web, registration form and Google completion form | View consent checkbox | Contains links "Privacy Policy" and "Operating Regulations" with `target="_blank"` and `rel="noopener noreferrer"`, placed outside the `<label>` of the consent checkbox. Clicking a link does not toggle the checkbox |
| AC-11 | App `/app/`, all roles including unauthenticated, `ADMIN` and `STAFF` | Open `/app/quy-che`, `/app/chinh-sach-bao-mat`, `/app/lien-he` | Page shows the same content as AC-8. Top bar has title and back button (`setTitle`, `setOnBack`) |
| AC-12 | App, "Book court" screen (`VenueListScreen`) and "Me" tab (`ToiScreen`) | View bottom of screen | Contains three links to the three pages of AC-11, each link has `minHeight: '44px'` |
| AC-13 | App, registration sheet | View consent checkbox | Contains links `/app/chinh-sach-bao-mat` and `/app/quy-che` with `target="_blank"` and `rel="noopener noreferrer"`, placed outside `<label>`. Sheet data remains unchanged |
| AC-14 | `PRIVACY_NOTICE` | Read 5 paragraphs | Still 5 paragraphs. Contains data controller taken from `OPERATOR_INFO`. No longer contains "Khi bạn xóa tài khoản" and "Hãy liên hệ admin của MONSPORT". The last paragraph points to the "Contact and Complaints" page by name, without writing a path, and states the 2-business-day deadline |

## Contract

`packages/shared/src/legal/` (new folder): `operator.ts`, `quy-che.ts`, `bao-mat.ts`, `lien-he.ts`, `index.ts`. Each file at most 300 lines. `packages/shared/src/index.ts` exports `./legal/index.ts`.

```ts
export const LEGAL_DOCS_VERSION: string;
export const LEGAL_DOCS_EFFECTIVE: string;
export const OPERATOR_INFO: { name: string; taxCode: string; address: string; email: string; phone: string };
export interface LegalSection { id: string; heading: string; paragraphs: readonly string[] }
export interface LegalDoc { title: string; path: '/quy-che' | '/chinh-sach-bao-mat' | '/lien-he'; sections: readonly LegalSection[] }
export const LEGAL_DOCS: { QUY_CHE: LegalDoc; BAO_MAT: LegalDoc; LIEN_HE: LegalDoc };
```

No new API routes. No schema changes.

## Steps

One pull request for each row. Each pull request passes the check command on its own. `PRIVACY_NOTICE` changes in step 3, after the web has the "Contact and Complaints" page. The app receives the three pages in step 4, after the web runs stably.

| # | Branch | Paths | Tests |
|---|---|---|---|
| 1 | `feat/f043-1-legal-content` | `packages/shared/src/legal/`, `packages/shared/src/legal.test.ts`, `packages/shared/src/index.ts`, `docs/en/briefs/2026/12/2026-12-03-F-043-trang-phap-ly-cong-khai.md`, `HUMAN_DECISIONS.md` (add 3 open questions using the next numbers), `PROGRESS.md`, `@map.md` | AC-1 to AC-7 |
| 2 | `feat/f043-2-web-legal-pages` | `apps/web/src/features/legal/`, `apps/web/src/app/router.tsx`, `apps/web/src/app/shells/PlayerShell.tsx`, `apps/web/src/app/shells/OwnerShell.tsx`, `apps/web/src/app/styles.css`, `apps/web/src/features/auth/RegisterForm.tsx`, `apps/web/src/features/auth/GoogleComplete.tsx`, tests next to them, `PROGRESS.md`, `@map.md` | AC-8 to AC-10 |
| 3 | `feat/f043-3-privacy-notice` | `packages/shared/src/account.ts`, `packages/shared/src/account.test.ts`, `apps/web/src/features/auth/` (tests only if notice text changes), `docs/en/briefs/2026/12/2026-12-03-F-043-trang-phap-ly-cong-khai.md`, `PROGRESS.md`, `COMPLETED.md`, `docs/en/phap-ly/2026/12/2026-12-03-kiem-tra-ra-mat.md`, `@map.md` | AC-14 |
| 4 | `feat/f043-4-mobile-legal-pages`. Wait for web stability: this step starts only when the web pages from step 2 are running stably on live (`docs/en/design/2026/11/2026-11-10-ke-hoach-v2.md`, "Làm web trước") | `apps/mobile/src/features/legal/`, `apps/mobile/src/app/router.tsx`, `apps/mobile/src/app/App.tsx`, `apps/mobile/src/features/venues/VenueListScreen.tsx`, `apps/mobile/src/features/auth/ToiScreen.tsx`, `apps/mobile/src/features/auth/RegisterSheet.tsx`, tests next to them, `PROGRESS.md`, `COMPLETED.md`, `@map.md` | AC-11 to AC-13 |

## Edit boundaries

- May edit: the paths in "Steps", in their respective steps.
- Leave unchanged without approval: `apps/api/`, schema, `apps/web/src/app/pages.tsx` (284 lines), `DESIGN.md`, `REVIEW.md`, court booking form.

## Review

The documents cover personal data, so each step has a Neon Reviewer and a parallel Carbon pass (`HUMAN_DECISIONS.md`, row 79). Step 1 and step 3 add the `rule-review` skill. Steps 2 and 3 run `verify-flow` locally before the PR.

| Risk | Where | Control |
|---|---|---|
| Document violates the law | Step 1 | Each section is based on the "Research" table |
| Document promises something the app does not do yet | Steps 1, 3 | AC-6, AC-14. Account deletion and complaints are handled via the contact point once it is published |
| Fabricated operator information | Step 1 | AC-7 |
| Registration form regression | Steps 2, 3 | Existing registration form tests pass. `PRIVACY_NOTICE` keeps 5 paragraphs |

## Assumptions

| Assumption | Why |
|---|---|
| "Terms of Use" is inside "Operating Regulations", section `quyen-nghia-vu` | Law 122/2025 Art. 11 Cl. 1 point c combines the rights and obligations of the parties into the regulations. One document reduces duplication |
| Documents are drafts, labeled "Draft, not yet in official operation" | Law 122/2025 Art. 14 Cl. 2 and Decree 248/2026 Art. 25 Cl. 1: without a legal entity and Ministry of Industry and Trade registration, official operation has not started. A lawyer reviews the final documents (row 86) |
| Initial response deadline of 2 business days, negotiation within 7 business days | 2 days per Decree 356/2025 Art. 5. 7 days per Law 19/2023 Art. 57 Cl. 2 |
| The three pages share one text source in `packages/shared` | Web and app show the same content |

## Open questions

Step 1 adds these three questions to `HUMAN_DECISIONS.md` using the next numbers.

| Question | Owner | Blocks |
|---|---|---|
| Close public registration until a legal entity exists and Ministry of Industry and Trade registration is complete? Default: keep open, because live only has demo data. Source: Law 122/2025 Art. 14 Cl. 2, Decree 248/2026 Art. 25 Cl. 1 | Project owner | none |
| Contact point and complaint resolution deadlines. Default: channel not yet open. When open: 2 business days for initial response, 7 business days for negotiation | Project owner | none |
| Users under 16: ask age and request representative consent on registration? Safe default: yes. Current running default: not implemented yet, the text states the app does not verify age yet. Source: Article 24 Law 91/2025/QH15. Age 16 needs verification against the Law on Children | Project owner | Real testing |

## Done when

- Every AC has a passing test with its label in the name.
- The check command passes on the last pull request.
- The reviews in "Review" are complete.

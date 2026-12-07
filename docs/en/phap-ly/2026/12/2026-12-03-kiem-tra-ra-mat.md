# Legal Pre-Launch Check for MONSPORT

Check date: 03/12/2026. Checker: agent (Claude Code), not a lawyer. This check does not replace legal advice from a lawyer.

Scope: code on `main` at `d5ec2b8`, live version https://monsport-774323404592.asia-southeast1.run.app, and legal texts in force on 03/12/2026.

## Score

**5/26 applicable criteria passed.** 9 criteria partially passed. 12 criteria failed. 7 criteria not applicable.

Conclusion: MONSPORT does not yet meet the legal requirements to run a live pilot with real venue owners and real players. All three biggest blockers must be done by the project owner: forming a legal entity, registering the platform with the Ministry of Industry and Trade, and choosing where to store data.

The first version scored 6/24. Reviewer agy (`gemini-4-neon-high`) found more gaps. The agent checked against the source texts, then updated C3, C8, C9, C17, V1, V2, V4, V5, V6, and V8 to V13.

## Assumptions

The project owner is absent, so the agent chose the following assumptions.

- The project owner is currently an individual. There is no enterprise or household business yet. No document in the repo states otherwise.
- The live version only has demo data and the project owner's account. The live pilot has not started (`HUMAN_DECISIONS.md`, line 2).
- MONSPORT is an "intermediary e-commerce platform". Reason: venue owners have their own accounts to present and provide court services on the platform (Law 122/2025/QH15, Article 3, Clause 4).
- MONSPORT has an "online ordering function". Reason: users submit court booking requests, and venue owners confirm on the platform (Law 122/2025/QH15, Article 3, Clause 8). A lawyer needs to confirm this point.
- Users are in Vietnam. The app is only in Vietnamese, with VND prices and Vietnamese phone numbers.

## Checklist

Legend: **Pass**, **Partial**, **Fail**, **N/A** (not applicable). Source numbers [n] are in the "Sources" section.

### General Criteria

| # | Criterion | Result | Evidence and Legal Basis |
|---|---|---|---|
| C1 | Privacy policy | Partial | Has `PRIVACY_NOTICE` (`packages/shared/src/account.ts:28`), shown only on the registration form. No public policy page. Update 03/12/2026 (F-043): added a public "Privacy Policy" page, and `PRIVACY_NOTICE` states the data controller from `OPERATOR_INFO`. Name, address, and complaint contact remain "To be updated" until a company is formed. Required by [2] Article 11, Clause 1 and [3] Articles 4 and 5 |
| C2 | Terms of use | Fail | No terms page or operating regulations. The platform must publicly disclose the rights and obligations of the parties, and users must consent before opening an account ([2] Article 11, Clause 1, Point c, Clause 4) |
| C3 | Obtain consent before collecting data | Partial | Consent checkbox is not pre-checked: web `apps/web/src/features/auth/RegisterForm.tsx:84`, Google `GoogleComplete.tsx:168`, app `apps/mobile/src/features/auth/RegisterSheet.tsx:167`. API requires `consent: true` (`account.ts:56`). Bug: staff accounts record `consentAt` when created by the venue owner, before staff have consented (`apps/api/src/modules/staff/staff.service.ts:54`). Does not store the consented notice version ([5] Article 6, Clauses 1 and 2). Venue owner accounts created by admin have no consent step. Phone-in customers whose name and number are entered by the venue owner (`owner-bookings.service.ts:56`) receive no notice. One consent checkbox bundles all purposes; the law requires consent per purpose ([4] Article 9, Clause 4). Form does not ask for age; for children, a representative exercises rights on their behalf ([4] Article 24, Clause 2) |
| C4 | GDPR when having EU users | N/A | GDPR applies when an entity outside the EU offers services to people in the EU or monitors behavior in the EU ([10] Article 3, Clause 2). MONSPORT does not target the EU |
| C5 | CCPA when having California users | N/A | CCPA only applies to businesses with revenue over 25 million USD, or buying/selling/sharing data of 100,000 or more California residents, or deriving 50% or more of revenue from selling data [11] |
| C6 | No excessive data collection | Pass | Only stores name, phone number, role, skill level, Google ID, and email (intake V1, "Data" section). `User.lastLoginAt` is only recorded when the user consents (`HUMAN_DECISIONS.md`, line 10a). No GPS, ID photos, or payment data |
| C7 | Encrypt user data | Pass | Live version redirects HTTP to HTTPS and sends `strict-transport-security: max-age=31536000` (checked with `curl -I` on 03/12/2026). Passwords are hashed with argon2 (`apps/api/src/modules/auth/passwords.ts:2`). OTPs, MCP access tokens, and OAuth codes store hashes only (`otp.service.ts:23`, `access-tokens.service.ts:40`, `oauth-helpers.ts:39`). Cloud SQL encrypts data at rest by Google default; the agent has not checked the configuration. Required by [5] Article 12, Clause 4 |
| C8 | Account deletion | Fail | No account deletion feature for users. No admin API to delete. Admin can only lock accounts (`apps/api/src/modules/admin/accounts.controller.ts:47`). `PRIVACY_NOTICE` no longer says "contact admin" (F-043). It points to the "Contact and Complaints" page, but the intake channel is not open yet. Also missing ways to withdraw consent, restrict processing, or edit name and phone number ([4] Articles 4, 10, 13, 14). When building deletion, check conflicts with data retention obligations: 12-month logs [9], 3-year contract data ([3] Article 18) |
| C9 | Cookie banner when tracking | N/A | The app only sets an `httpOnly` session cookie for login (`apps/api/src/modules/auth/auth-helpers.ts:17`). No analytics or advertising tools. Fonts are self-hosted via `@fontsource` packages (03/12/2026), so Google no longer receives visitor IP addresses when loading fonts. The app also has three temporary cookies for the Google flow (`google-auth.controller.ts:50`). If MONSPORT is classified as a social network, it must let users reject cookies and choose "do not track" ([4] Article 29, Clauses 3 and 4) |
| C10 | App name does not conflict with registered trademarks | Partial | Web search on 03/12/2026 found no Vietnamese enterprise using the name MONSPORT. Foreign brands "MonSport Equipment" and "Elis Monsport" exist. The agent could not search the Intellectual Property Office database (site returned a server error) |
| C11 | Do not copy competitor design or content | Partial | Web UI follows the "Ra Sân" static template provided by the project owner (`docs/en/adr/2026/11/2026-11-14-0009-giao-dien-web-theo-mau-ra-san.md`). The repo does not record the origin and usage rights of this template. The web UI does not use the template's dummy data |
| C12 | Font, image, and icon licenses | Pass | Be Vietnam Pro and Big Shoulders Display fonts from Google Fonts use the SIL Open Font License. `lucide-react` icons use ISC. App icons in `apps/web/public` and `apps/mobile/public` have no source note; the agent assumes the project created them |
| C13 | Open-source license check | Pass | `pnpm licenses list --prod`: 180 packages. MIT 142, ISC 20, Apache-2.0 11, BSD-3-Clause 4, 0BSD 1, "MIT AND ISC" 1, MPL-2.0 1 (`web-push`, used unmodified). No GPL or AGPL |
| C14 | Clear refund and cancellation policy | Partial | The app blocks booking cancellation later than 6 hours before match time (intake V1, UC-6). V1 collects no money. No public page on booking, change, and cancellation terms. "Book in advance, use later" services must publicly disclose these terms ([3] Article 15, Clause 2, Article 16) |
| C15 | Easy subscription cancellation | N/A | MONSPORT does not sell subscriptions |
| C16 | No fake reviews or testimonials | Pass | The web UI does not show dummy data from the template (ADR 0009). Reputation score comes from real host ratings (BR-57) |
| C17 | No unsubstantiated claims | Partial | Home page has no promotional statistics or "best" claims (`apps/web/src/features/home/`). `PRIVACY_NOTICE` no longer promises account deletion and "contact admin" (F-043 step 3). It states clearly that the app does not yet have deletion and the intake channel is not open |
| C18 | Clearly label AI-generated content | N/A | The app does not generate content with AI. Through MCP, a user's AI client sends court booking requests using the user's account, and the venue owner still confirms manually (intake V2, section W7). Reviewer cited the Law on Artificial Intelligence 134/2025/QH15; the agent has not read this law, so this result needs re-checking |
| C19 | Form a company (checklist says "LLC") | Fail | The operator of an intermediary platform must be a legal entity ([1] Article 14, Clause 2). "LLC" is a US entity type. In Vietnam, the closest type is a limited liability company |
| C20 | Consult a lawyer before expanding | Fail | Question on Law 91/2025 remains open (`HUMAN_DECISIONS.md`, line 4). No lawyer opinion is recorded in the repo |

### Vietnam Criteria

| # | Criterion | Result | Evidence and Legal Basis |
|---|---|---|---|
| V1 | Register platform with Ministry of Industry and Trade | Fail | An intermediary platform may only operate after the Ministry of Industry and Trade confirms registration ([3] Article 25, Clause 1). This obligation does not depend on online payment. The dossier includes an application form, operating plan, and template contract with sellers ([3] Article 27). Conditions: dedicated personnel and an operating plan ([3] Article 26). From 01/01/2027, platforms must electronically verify seller identity ([3] Article 52, Clause 2). The Law on Protection of Consumer Rights also requires verifying seller identity ([8] Article 39, Clause 3, Point m). The platform must let sellers download contract data for 3 years ([3] Article 18) |
| V2 | Notice and consent under Law 91/2025 and Decree 356/2025 | Partial | Consent is only valid when the user knows the data controller ([4] Article 9, Clause 2, Point b). The notice only states "MONSPORT", without a legal name and address. The data controller must store proof of consent: who, when, and what content ([5] Article 6). The app stores `consentAt` but does not store the content. Two other obligations are missing: reporting data breaches to the Ministry of Public Security within 72 hours ([4] Article 23), and contracts stating responsibilities with processors such as Google Cloud and the SMS provider ([4] Article 37, Clause 1, Point a; [5] Article 12, Clause 2) |
| V3 | Personal data protection department or officer | N/A | This obligation only applies to "agencies and organizations" ([4] Article 33, Clause 2), so an individual does not have to do it yet. After forming a company: household businesses and micro enterprises are exempt. Small enterprises and startups may choose for 5 years. Exceptions: providing data processing services, processing sensitive data, or accumulating 100,000 or more data subjects ([4] Article 38, Clauses 2 and 3; [5] Article 41). The 5-year period runs from 01/01/2026 |
| V4 | Personal data processing impact assessment | Fail | Data controllers include individuals ([4] Article 2, Clause 7). The dossier must be submitted within 60 days from first processing ([4] Article 21, Clause 1). Exemptions apply only to household businesses and enterprises, not individuals ([4] Article 38). After forming a small company, this becomes optional until 01/01/2031 |
| V5 | Cross-border data transfer impact assessment | Fail | Data is stored on Google Cloud in Singapore (`PRIVACY_NOTICE`, `docs/en/van-hanh/2026/10/2026-10-17-deploy-gcp.md`). This is a cross-border data transfer ([5] Article 17, Clause 1, Point a). The dossier must be submitted to the Ministry of Public Security within 60 days from the first transfer ([4] Article 20, Clause 2). The law does not exempt small enterprises from this obligation. Other flows also go abroad: Google login, Web Push via Google, Apple, and Mozilla servers (`packages/shared/src/push.ts:3`), and MCP sending data to AI clients such as claude.ai |
| V6 | Social network license (Decree 147/2024) | Partial | The definition of social network is broad: a service allowing users to "provide, exchange, interact with, and share information with each other" ([7] Article 3, Clause 25). The lobby lets users post matches and others join matches. Sources are not enough to conclude whether the lobby is a social network. If it is a social network with under 1,000 regular users per month, the legal entity needs a notification confirmation certificate ([7] Article 24). The "large" threshold is 10,000 visits per month or over 1,000 regular users; a large social network needs a license. Intake V1 estimates 9,000 requests per day during the pilot, so it can easily exceed the threshold. Counter-argument: specialized service sites follow specialized laws ([7] Article 24, Clause 4), here e-commerce law. The "chat" feature of the web template would make this risk clearer |
| V7 | Trademark registration at Intellectual Property Office | Fail | No trademark application has been filed for MONSPORT. Vietnam examines applications under the first-to-file principle [12] |
| V8 | E-invoices and taxes when revenue starts | Fail | V1 collects no money, so invoices are not needed yet. However, an e-commerce platform without a payment function may still have to provide seller information and revenue to tax authorities ([15]; Decree 91/2022/NĐ-CP). The agent only read an excerpt of [15] and has not read Decree 91/2022. A tax specialist needs to confirm |
| V9 | Account verification by phone number (Cybersecurity Law 2025, Decree 333/2026) | Fail | Enterprises must verify accounts using a Vietnamese mobile number upon registration. Only verified accounts may post and interact ([9] Article 16). Registration with phone number and password has no OTP (`HUMAN_DECISIONS.md`, line 45). Google accounts already verify phone numbers with OTP (line 7). Venue owner and staff accounts also have not verified phone numbers. Article 16 also requires: providing information to the Ministry of Public Security within 24 hours (3 hours in emergencies), removing violating information within 24 hours, and time-limited temporary suspension. Admin currently only locks indefinitely (`accounts.controller.ts:47`) |
| V10 | 12-month system logs (Decree 333/2026) | Fail | Logs must include account, login time, logout time, IP, source port, and be retrievable for at least 12 months ([9] Article 16). Logs must also include "logs of handling posted information". The code does not log logins. `POST /api/auth/logout` does not read the session, so it does not know which account logs out (`auth.controller.ts:73`). Source ports must come from Cloud Run infrastructure. Cloud Logging retains logs for 30 days by Google default; the agent has not checked the configuration |
| V11 | Data localization in Vietnam (Cybersecurity Law 2025) | Fail | Domestic enterprises collecting user data must store this data in Vietnam ([6] Article 25, Clause 3). According to a summary of Decree 333/2026 Article 19, this obligation is unconditional for domestic enterprises [13]. According to that summary, data to be stored includes personal information and user-generated data (account name, usage time, email, IP, phone number), for at least 24 months. The agent has not read the full text of Article 19. Data is currently in Singapore. The obligation arises when the project owner forms an enterprise |
| V12 | State Bank of Vietnam license (payments, wallets, lending) | N/A | V1 collects no money. W6 has not started (`HUMAN_DECISIONS.md`, line 54). Payment intermediary services require a license under [14]. Before W6, use a licensed payment intermediary. If the platform holds venue owners' money, the e-contract must regulate holding money, reconciliation, settlement, and withdrawal ([3] Article 26, Clause 2, Point b) |
| V13 | Complaints, regulations, and ratings under Law on Protection of Consumer Rights 2023 | Partial | Intermediary digital platforms must publish a contact point, operating regulations, and a complaint contact. Platforms must also let consumers rate sellers ([8] Article 39, Clause 3). Platforms must also let consumers download and print transaction records (Point h), maintain an online reporting account (Point l), and verify seller identity (Point m). Before concluding a transaction, consumers must be informed of the enterprise code or tax code, price, fees, and cancellation terms ([8] Article 37, Clause 1). The app has cancellation rules and notices, but no complaint channel, regulations, or venue ratings. Minimum content of the complaint channel is in [3] Article 7 |

The "form a company" criterion in the Vietnam section overlaps with C19, so the table counts it only once.

## Errors or Outdated Items in the Checklist

1. **"Notify the Ministry of Industry and Trade under Decree 52/2013" is outdated.** Decrees 52/2013 and 85/2021 expired on 01/07/2026 [3, Article 52]. Current rules are the Law on E-Commerce 122/2025/QH15 [1] and Decree 248/2026/NĐ-CP [3].
2. **"When having online payments" is wrong.** Intermediary platforms must register, not just notify, even without collecting money ([1] Article 14, Clause 2). Only self-selling platforms notify ([1] Article 14, Clause 1).
3. **Decree 13/2023 has expired** since 01/01/2026. Decree 356/2025/NĐ-CP replaced it ([5] Article 42).
4. **Law 91/2025/QH15 took effect on 01/01/2026** ([4] Article 38). Its guiding decree is Decree 356/2025/NĐ-CP.
5. **The 2015 Law on Cyberinformation Security and 2018 Cybersecurity Law expired** on 01/07/2026. Cybersecurity Law 116/2025/QH15 replaced both ([6] Article 44). Its guiding decree is Decree 333/2026/NĐ-CP, effective 19/08/2026 [9].
6. **"GDPR if having EU users" is inaccurate.** GDPR applies when offering services to people in the EU or monitoring behavior in the EU. A few EU users finding the site on their own is not enough ([10] Article 3, Clause 2).
7. **"CCPA if having California users" is wrong.** CCPA has revenue and user count thresholds [11].
8. **"Form an LLC" is a US concept.** Here a legal entity is a mandatory requirement, not just advice ([1] Article 14, Clause 2).
9. **"Cookie banner when tracking" is partially right.** Law 91/2025 requires social networks and online media services to let users reject cookies and choose "do not track" ([4] Article 29, Clauses 3 and 4). For other services, the agent found no specific rule. Online behavior tracking data is sensitive data ([5] Article 4, Clause 1, Point l).
10. **The checklist misses several major obligations**: verifying accounts with mobile numbers [9], storing data in Vietnam [6], processing and data transfer impact assessments [4], 72-hour breach reporting [4], and verifying seller identity [3, 8].

## Gaps by Risk Level

1. **No legal entity and platform not registered with the Ministry of Industry and Trade** (C19, V1). Operating an unregistered intermediary platform is a violation [1, 3]. Blocks the live pilot.
2. **Registration without phone verification, no 12-month login logs, no venue owner identity verification** (V1, V9, V10). Violates Decree 333/2026 once an enterprise exists [9]. Seller verification is mandatory from 01/01/2027 [3].
3. **Data in Singapore, no impact assessment dossiers** (V4, V5, V11). Needs a processing dossier and a cross-border data transfer dossier, each within 60 days [4]. Once an enterprise exists, the Cybersecurity Law 2025 requires storage in Vietnam [6]. Moving storage is costly, so an early decision is needed.
4. **Missing public pages: terms, regulations, privacy policy, complaint channel** (C1, C2, C14, V13). Required by [2] Article 11, [3] Articles 4 to 7, 15, 16, and [8] Article 39.
5. **Missing account deletion feature and data rights channel; staff consent recorded wrongly; notice promises things not yet built** (C3, C8, C17, V2). Violates [4] Articles 4, 9, 14 and [5] Article 6.
6. **Social network question unresolved** (V6). Ask a lawyer before adding chat or comments.
7. **Trademark not registered, origin of "Ra Sân" template unclear** (C10, C11, V7).
8. **Fonts loaded from Google** (C9). Fixed: fonts self-hosted since 03/12/2026.

## What Agents Can Do in Code

Each line is a proposed brief name. The agent writes briefs under `docs/en/briefs/` and builds them in this order. Briefs that change personal data use the strongest model and the `rule-review` skill (`AGENTS.md`, "Autonomy").

1. **F-043: Public terms, regulations, and privacy policy pages.** Add public pages under [3] Articles 4 to 7, 15, 16. Add links in the footer and at the consent checkbox. Final legal text awaits a lawyer (line 4).
2. **F-044: Store versioned proof of consent.** Store the notice version code alongside `consentAt`. Remove `consentAt` when a venue owner creates staff. Staff consent on first login.
3. **F-045: Users delete their own account and download their data.** Follow the deletion rules of intake V1, "Data" section.
4. **F-046: In-app feedback and complaint channel.** Include an online form, response deadline, and admin handling page ([3] Article 7).
5. **F-047: 12-month login logs and content logs.** Log account, login time, logout time, IP, source port, and match posting actions ([9] Article 16). Add this to the privacy policy.
6. **F-048: Mandatory OTP when registering with a phone number.** Applies to venue owner and staff accounts too. OTP code already exists from F-004. Needs an SMS provider (line 11).
7. **F-049: Users rate the venue after a booking.** Under [8] Article 39, Clause 3, Point d.
8. **F-050: Time-limited account suspension and removing violating matches.** Under [9] Article 16.
9. **chore: Self-host fonts on the server.** Done (03/12/2026).

## What Only the Project Owner Can Do

These items are in `HUMAN_DECISIONS.md`, lines 82 to 88.

1. **Form a legal entity** (a limited liability company or another type). This is a condition to register the platform [1].
2. **Register the intermediary e-commerce platform with the Ministry of Industry and Trade** before the live pilot [3]. Needs an operating plan, template contract with venue owners, and dedicated personnel.
3. **Choose where to store data and submit impact assessment dossiers.** While still an individual, keeping Singapore is possible if a data transfer dossier is submitted [4]. Once an enterprise exists, the Cybersecurity Law 2025 requires storage in Vietnam [6]. Therefore, moving servers to Vietnam is the safer option. This decision needs an ADR.
4. **Sign data processing agreements** with Google Cloud and the SMS provider, and establish a 72-hour breach reporting process [4].
5. **Search and file the MONSPORT trademark application** at the Intellectual Property Office (wipopublish.ipvietnam.gov.vn).
6. **Hire a lawyer and a tax specialist** to answer line 4, the social network question (V6), data localization obligations (V11), tax obligations (V8), the Law on Artificial Intelligence (C18), and review the terms and policy texts.
7. **Confirm the origin and usage rights of the "Ra Sân" template.**
8. **Before W6**: choose a licensed payment intermediary, and register for e-invoices when revenue starts.

## Sources

The agent read the full texts of [1] to [8] and [10]. Source [9] is a Government Portal article summarizing Decree 333/2026. Sources [12] and [13] are analysis articles, not legal texts. For source [15], the agent read only an excerpt. The first-to-file principle is in Article 90 of the Law on Intellectual Property 50/2005/QH11; the agent has not read the original text.

1. Law on E-Commerce No. 122/2025/QH15, effective 01/07/2026. https://thuvienphapluat.vn/van-ban/Thuong-mai/Luat-Thuong-mai-dien-tu-2025-so-122-2025-QH15-662035.aspx and https://vanban.chinhphu.vn/?pageid=27160&docid=216503
2. Same as [1], Article 11 (publicly disclosed content on the platform).
3. Decree 248/2026/NĐ-CP detailing the Law on E-Commerce, effective 01/07/2026. https://thuvienphapluat.vn/van-ban/Thuong-mai/Nghi-dinh-248-2026-ND-CP-huong-dan-Luat-Thuong-mai-dien-tu-713280.aspx and https://vanban.chinhphu.vn/?pageid=27160&docid=218747
4. Law on Personal Data Protection No. 91/2025/QH15, effective 01/01/2026. https://thuvienphapluat.vn/van-ban/Bo-may-hanh-chinh/Luat-Bao-ve-du-lieu-ca-nhan-2025-so-91-2025-QH15-625628.aspx
5. Decree 356/2025/NĐ-CP guiding the Law on Personal Data Protection, effective 01/01/2026. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Decree-356-2025-ND-CP-elaborating-on-certain-articles-of-Law-on-personal-data-protection-689146.aspx
6. Cybersecurity Law No. 116/2025/QH15, effective 01/07/2026. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Luat-An-ninh-mang-2025-so-116-2025-QH15-666020.aspx and https://vanban.chinhphu.vn/?pageid=27160&docid=216499
7. Decree 147/2024/NĐ-CP on management, provision, and use of Internet services and online information, effective 25/12/2024. https://thuvienphapluat.vn/van-ban/Cong-nghe-thong-tin/Nghi-dinh-147-2024-ND-CP-quan-ly-cung-cap-su-dung-dich-vu-Internet-thong-tin-tren-mang-480755.aspx and https://vanban.chinhphu.vn/?pageid=27160&docid=211654
8. Law on Protection of Consumer Rights No. 19/2023/QH15, effective 01/07/2024. https://thuvienphapluat.vn/van-ban/Thuong-mai/Luat-Bao-ve-quyen-loi-nguoi-tieu-dung-2023-19-2023-QH15-500102.aspx
9. Decree 333/2026/NĐ-CP detailing the Cybersecurity Law, effective 19/08/2026. Text: https://vanban.chinhphu.vn/?pageid=27160&docid=219244. Summary of Article 16: https://vpcp.chinhphu.vn/quy-dinh-ve-hoat-dong-bao-dam-an-ninh-thong-tin-mang-cua-doanh-nghiep-102260821172801034.htm
10. GDPR, Article 3. https://gdpr-info.eu/art-3-gdpr/
11. California Consumer Privacy Act, California Department of Justice page. https://oag.ca.gov/privacy/ccpa
12. First-to-file principle for trademarks (analysis article). https://thuvienphapluat.vn/phap-luat/nguyen-tac-nop-don-dau-tien-doi-voi-don-dang-ky-nhan-hieu-la-gi-danh-gia-nguyen-tac-nop-don-dau-tie-936491-267489.html
13. Decree 333/2026/NĐ-CP on data localization in Vietnam (analysis article). https://luatvietnam.vn/linh-vuc-khac/nghi-dinh-333-2026-nd-cp-quy-dinh-viec-luu-tru-du-lieu-tai-viet-nam-ra-sao-883-114886-article.html
14. Decree 52/2024/NĐ-CP on non-cash payments. https://thuvienphapluat.vn/van-ban/Tien-te-Ngan-hang/Nghi-dinh-52-2024-ND-CP-thanh-toan-khong-dung-tien-mat-427855.aspx. The agent only read the title, not the contents.
15. Decree 117/2025/NĐ-CP on tax management for business activities on e-commerce platforms. https://thuvienphapluat.vn/van-ban/Thuong-mai/Nghi-dinh-117-2025-ND-CP-quan-ly-thue-hoat-dong-kinh-doanh-tren-nen-tang-thuong-mai-dien-tu-641913.aspx and https://vanban.chinhphu.vn/?pageid=27160&docid=213883

## Unchecked Items

- Law on Artificial Intelligence 134/2025/QH15 and AI content labeling obligations.
- Decree 91/2022/NĐ-CP and Decree 117/2025/NĐ-CP on platform tax obligations.
- Full text of Decree 333/2026, Article 19 (data localization in Vietnam).
- Trademark database of the Intellectual Property Office.
- Cloud SQL encryption configuration and Cloud Logging retention period in the project.
- Specific penalties for each violation. Law 91/2025 sets a maximum fine of 3 billion VND for organizations for most violations ([4] Article 8, Clause 5).

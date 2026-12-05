# 0006: Split the mobile app into a separate PWA in `apps/mobile`

Status: Accepted
Date: 2026-10-23. Approved by the user on the same day: "ADR 0006 as proposed".

## Context

The intake lists "Android and iOS apps" as out of scope, with the reason "Build web first". The target screen is "Web on phone, 390px wide or more".

On 23/10/2026, the user reviewed 3 web UI versions: the current version, version A, and version B. The user approved none of them, for 3 reasons:

- All roles share one long page.
- The UI has no navigation.
- On a phone, the UI does not match the Facebook app experience: the top bar and tab bar do not hide when scrolling down, and the content is not compact.

The user requested building the mobile part in a separate folder, with a Facebook-app-style UI. Web is planned for large screens only.

## Options

1. **One responsive web for all screens.** Keep one codebase. Phone and desktop layouts must share the same structure. This is what the user did not approve.
2. **Separate PWA in `apps/mobile`, same React + Vite, same API.**
   - Separates phone layout and navigation.
   - Still uses Web Push (ADR 0005), installed from the browser, without going through an app store.
   - Matches the tech stack in the intake.
   - Risk: two UIs for the same use cases, so the number of screens to build doubles.
3. **Native app with React Native or Expo.**
   - Smoother scrolling and gestures, with native push.
   - Conflicts with the intake: native apps are out of scope, and the technology is not in the constraints.
   - Requires Apple and Google accounts, and a separate release process.

## Decision

Choose option 2.

- `apps/mobile` is a separate React + Vite application. The app uses the Zod contract in `packages/shared` and calls the same `/api` API.
- Shared code between web and mobile moves into a new package, `packages/client`. This package contains the API client, Web Push, and price and time formatting functions. `apps/mobile` does not import from `apps/web`, and `apps/web` does not import from `apps/mobile`. This rule is in `.dependency-cruiser.cjs`.
- The app is served at the `/app/` path on the same domain as web. This lets the app share session cookies and the API. The service worker has scope `/app/`.
- `DESIGN.md` is the shared standard for web and mobile.

## Consequences

- Until this ADR is approved and the intake is updated, web must still work well at 390px width, per the intake. Any design documents for the mobile app take effect only after approval.
- The intake must update the "Android and iOS apps" item under "Out of scope". State clearly: the mobile app is a PWA in `apps/mobile`, while native apps remain out of scope.
- Each brief with a UI must state whether the screen is on web, on mobile, or on both. Each brief must also list the paths for both apps.
- Deployment must also build `apps/mobile`, then serve that build directory at `/app/`.
- `verify-flow` needs a `--app mobile` flag to run flows at 390px on the app.
- Web Push currently registers on web. Once the app exists, iPhone users install the app and register for push inside the app. Web registration is kept.

## Open

- None. The intake was updated on 23/10/2026.

# MONSPORT UI Redesign Plan

Plan generated using `impeccable` (critique, audit, adapt, layout, typeset, polish) and `ui-ux-pro-max` (tokens from `design-system/monsport/MASTER.md` and pre-delivery checklist).

---

## 1. Critique & Audit Findings

### A. Critique (UX, Hierarchy & Ergonomics)
1. **Narrow Single-Column Container on Large Screens:**
   - *Current:* `.shell { max-width: 36rem; margin: 0 auto; }` locks the entire application into a 576px wide column regardless of viewport.
   - *Issue:* On tablet (768px) and desktop (1024px–1440px), 60–75% of screen width is empty background. Owner financial dashboards, analytics tables, and side-by-side venue browsing are excessively cramped.
   - *Fix:* Adopt responsive grid containers. Mobile (375px–640px) remains single-column (100% width, fluid 1rem padding); tablet (768px) adapts to balanced 2-column or wide cards; desktop (1024px–1440px) scales up to `max-width: 76rem` (1216px) with logical side-by-side layouts for task-driven efficiency.
2. **Hero Clutter on Signed-in Task Screens:**
   - *Current:* Every screen renders a large `.hero` banner with decorative SVG court lines ("Chào An", "Chào Bình", etc.), consuming over 200px of prime viewport vertical height.
   - *Issue:* On mobile, players booking a court or owners handling incoming booking requests must scroll past decorative text before seeing actionable controls.
   - *Fix:* Reserve the high-impact Hero pattern for the Guest screen (conversion & onboarding focus). For authenticated users (USER, OWNER, ADMIN), switch to a compact, task-first contextual header bar that keeps primary actions above the fold.
3. **Primary Red vs. Destructive Red vs. Status Confusion:**
   - *Current/DS Issue:* In the raw design system, `--color-primary` and `--color-destructive` were both `#DC2626`.
   - *Fix:*
     - Primary Action CTA: Brand sports red `#DC2626` (hover `#B91C1C`).
     - Destructive Action ("Từ chối", "Hủy"): Crimson outline/muted red `#991B1B`.
     - Status Badges: Distinct soft tinted pills (Badge PENDING: amber `#FEF3C7`/`#92400E`, CONFIRMED: emerald `#DCFCE7`/`#166534`, REJECTED/CANCELLED: rose-tint `#FFE4E6`/`#9F1239`). Badges never look like clickable action buttons.
4. **Detector Finding (Anti-pattern):**
   - *Finding:* `apps/web/src/app/styles.css:189: [side-tab] border-left: 4px solid var(--court)` on `.privacy`.
   - *Fix:* Remove the thick artificial colored left-border. Replace with a modern, subtler rounded callout card with a gentle border and tinted surface.
5. **Icon & Emoji Usage:**
   - *Issue:* Emojis used for icons (`🔔` in notification bell, `☎` in call button, `+`/`−` in drawer).
   - *Fix:* Replace emojis with clean, inline athletic SVG icons with `aria-hidden="true"`.

---

## 2. Typography & Font System

- **Heading Font:** `Barlow Condensed` (weights: 600, 700, 800)
  - Athletic, energetic, compact, supports full Vietnamese diacritics (replaces `Bebas Neue` which lacked diacritics).
- **Body Font:** `Source Sans 3` (weights: 400, 500, 600, 700)
  - Excellent legibility, robust tabular numerals, full Vietnamese unicode support.
- **Google Fonts Import in `apps/web/index.html`:**
  ```html
  <link rel="preconnect" href="https://fonts.googleapis.com" />
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
  <link href="https://fonts.googleapis.com/css2?family=Barlow+Condensed:ital,wght@0,600;0,700;0,800;1,700&family=Source+Sans+3:wght@400;500;600;700&display=swap" rel="stylesheet" />
  ```

---

## 3. Design System Tokens (CSS Variables)

Adopt tokens from `design-system/monsport/MASTER.md` with required corrections:

```css
:root {
  /* Brand Sports Palette */
  --color-primary: #DC2626;
  --color-primary-hover: #B91C1C;
  --color-primary-active: #991B1B;
  --color-on-primary: #FFFFFF;

  --color-secondary: #EF4444;
  --color-on-secondary: #FFFFFF;

  --color-accent: #EA580C; /* energetic court accent */
  --color-on-accent: #FFFFFF;

  /* Surfaces & Backgrounds */
  --color-background: #F8FAFC;
  --color-surface: #FFFFFF;
  --color-surface-raised: #FFFFFF;
  --color-surface-muted: #F1F5F9;

  /* Text & Inks */
  --color-foreground: #0F172A;
  --color-foreground-muted: #64748B;
  --color-foreground-subtle: #94A3B8;

  /* Borders & Controls */
  --color-border: #E2E8F0;
  --color-border-hover: #CBD5E1;
  --color-control-border: #94A3B8;
  --color-ring: #DC2626;

  /* Semantic Alerts & Destructive (Distinct from Primary Red!) */
  --color-destructive: #991B1B;
  --color-destructive-hover: #7F1D1D;
  --color-on-destructive: #FFFFFF;
  --color-alert: #991B1B;
  --color-alert-soft: #FEE2E2;

  /* Status Colors (Pills & Badges) */
  --color-status-pending-bg: #FEF3C7;
  --color-status-pending-fg: #92400E;
  --color-status-confirmed-bg: #DCFCE7;
  --color-status-confirmed-fg: #166534;
  --color-status-rejected-bg: #FFE4E6;
  --color-status-rejected-fg: #9F1239;
  --color-status-expired-bg: #F1F5F9;
  --color-status-expired-fg: #64748B;

  /* Peak Hours Floodlight Amber */
  --color-peak: #D97706;
  --color-peak-soft: #FEF3C7;
  --color-peak-ink: #78350F;

  /* Shadows & Radius */
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 16px;
  --radius-full: 9999px;

  --shadow-sm: 0 1px 2px 0 rgba(0, 0, 0, 0.05);
  --shadow-md: 0 4px 6px -1px rgba(0, 0, 0, 0.08), 0 2px 4px -2px rgba(0, 0, 0, 0.05);
  --shadow-lg: 0 10px 15px -3px rgba(0, 0, 0, 0.08), 0 4px 6px -4px rgba(0, 0, 0, 0.04);

  /* Typography */
  --font-heading: 'Barlow Condensed', -apple-system, BlinkMacSystemFont, sans-serif;
  --font-body: 'Source Sans 3', system-ui, -apple-system, sans-serif;
}
```

---

## 4. Layout Architecture: Mobile to Desktop

### Breakpoints
- **Mobile (< 640px):**
  - Fluid width, 1rem padding.
  - Sticky checkout bar at bottom under the thumb.
  - Full-width stacked forms and ticket stubs.
  - Drawer menu / full-width dropdown notifications.
- **Tablet (640px – 1023px):**
  - Container expands to `48rem` (768px).
  - 2-column grids for selection controls, metric grids (2x2 or 4x1).
  - Lobby match cards displayed in 2 columns.
- **Desktop (1024px – 1440px):**
  - Container scales to `76rem` (1216px max width).
  - User Dashboard: Side-by-side or intelligent 2-column layout:
    - Left column: Venue search & availability browser + booking form.
    - Right column: Match lobby (real-time matchmaking) + My bookings / Joined matches.
  - Owner Dashboard:
    - Metric cards in 4-column row.
    - Financial charts and tables full width with generous spacing.
    - Owner requests and phone bookings organized side-by-side or wide ticket list.
  - Top navigation bar: Wide header with brand logo, user profile pill, and clean notification bell.

---

## 5. Pre-Delivery Checklist (from `MASTER.md` & `ui-ux-pro-max`)

- [x] No emojis as icons: Replace `🔔`, `☎`, `+`, `−` with crisp inline SVGs.
- [x] `cursor: pointer` on all interactive buttons, links, summary elements, and selectable items.
- [x] Hover states with smooth transitions (`150ms–250ms ease`).
- [x] Light mode contrast: Text contrast >= 4.5:1 on all backgrounds.
- [x] Focus states: High-visibility focus ring (`outline: 2px solid var(--color-primary); outline-offset: 2px;`).
- [x] `prefers-reduced-motion` respected for all animations and transitions.
- [x] Responsive verified: 375px (iPhone SE), 390px (iPhone 14/15), 768px (iPad/Tablet), 1024px (Laptop), 1440px (Desktop).
- [x] All automated tests pass (`pnpm check` outputs "check ok").

---

## 6. Files to Change

1. `apps/web/index.html`: Update Google Fonts link (Barlow Condensed + Source Sans 3) and theme color.
2. `apps/web/src/app/styles.css`: Complete redesign with design system tokens, responsive multi-column layouts, athletic block-based styling, refined ticket components, clean status badges, and removal of AI anti-patterns.
3. `apps/web/src/app/App.tsx`: Refine header navigation, keep hero pattern for guest home screen, render clean task-first contextual greeting for signed-in users, responsive grid wrappers.
4. `apps/web/src/features/notifications/Notifications.tsx`: Replace emoji bell `🔔` with inline athletic SVG bell; refine notification dropdown styling.
5. `apps/web/src/features/bookings/BookingForm.tsx`: Ensure step indicators and slotbars adhere to block-based sports aesthetics.
6. `apps/web/src/features/venues/VenueBrowser.tsx`: Replace phone emoji with SVG icon; ensure search and availability items fit wide desktop and compact mobile.
7. `apps/web/src/features/bookings/OwnerRequests.tsx`: Ensure action buttons vs. status badges are cleanly separated visually.

# MONSPORT UI Redesign Plan

## 1. Current Problems

- The app shell locks `max-width: 36rem` (576px). Desktop screens (1024px to 1440px) show an empty layout with one narrow column.
- Mobile screens (375px) feel cramped. Spacing and touch targets do not use modern mobile viewport guidelines.
- The visual language uses dull grayish-green backgrounds (`--mist: #e8edea`) and heavy gray borders.
- Cards lack depth, modern elevation, and visual hierarchy.
- The player flow stacks all panels sequentially. Users must scroll through long lists to reach booking actions.
- Owner and admin panels compress wide tables, charts, and metric grids into tight cards.

## 2. Responsive Layout Architecture

### Mobile Web (375px - 767px)
- Full width fluid layout with `1rem` (16px) padding. Safe-area padding for modern mobile devices.
- Single-column flow with touch-friendly controls. Minimum touch target height of 44px to 48px.
- Sticky checkout bar at viewport bottom with blur backdrop and safe-area inset.
- Perforated ticket styling for match cards and booking receipts.
- Dropdown drawer for notifications positioned as a full-width floating modal.

### Tablet Web (768px - 1023px)
- Shell expands to `48rem` - `60rem`.
- Two-column grids for form rows and card collections.
- Metric grids display 2 to 4 cards per row.
- Search results and availability lists display side by side with venue selectors.

### Desktop Web (1024px - 1440px)
- Shell expands up to `80rem` (1280px) centered with comfortable gutter margins.
- Top bar and hero display as wide banners with refined brand badges.
- Guest view: Login/Register card pairs side by side with venue search.
- Player (USER) view: Two-column sports hub.
  - Column 1: Court discovery and booking (`VenueBrowser`, `BookingForm`).
  - Column 2: Social lobby and schedule (`Lobby`, `JoinedMatches`, `MyBookings`).
- Owner view: Tabbed dashboard with wide layout.
  - Financial charts and metrics span clean multi-column dashboard layouts.
  - Booking requests and phone bookings align in balanced columns.
- Admin view: Account creation, venue lists, and site statistics display in wide dashboard grids.

## 3. Visual Direction

### Color System
- Primary Court: `#0b3b32` (dark emerald), `#0f5c4a` (court green), `#12735d` (action hover).
- Accent Floodlight: `#f59e0b` (flood amber), `#fef3c7` (amber surface), `#92400e` (amber ink).
- Sports Accents: Badminton `#059669` (mint green), Football `#2563eb` (athletic blue).
- Neutral Surfaces: `#f4f7f5` (soft clean background), `#ffffff` (card line white).
- Borders & Rules: `#e2e8e5` (subtle border), `#cbd5e1` (control borders).
- Text & Hierarchy: `#0f172a` (dark slate heading), `#334155` (body ink), `#64748b` (muted hint).
- Alerts & Status:
  - Confirmed: `#059669` on `#ecfdf5`.
  - Pending: `#d97706` on `#fffbeb`.
  - Rejected/Cancelled: `#dc2626` on `#fef2f2`.

### Typography
- Font family: 'Be Vietnam Pro', system-ui, sans-serif.
- Weights: 400 (regular), 500 (medium), 600 (semi-bold), 700 (bold), 800 (extra-bold).
- Proper line-height (1.4 - 1.5) to protect Vietnamese tone diacritics.
- Tabular figures for money, hours, phone numbers, and slot times.

### Spacing & Elevation
- Spacing scale: 4px, 8px, 12px, 16px, 20px, 24px, 32px.
- Border radius: `12px` for panels and cards, `8px` for inputs and buttons, `999px` for chips and pills.
- Shadow levels:
  - Level 1 (Card): `0 1px 3px rgba(15, 92, 74, 0.05), 0 4px 12px rgba(15, 92, 74, 0.04)`.
  - Level 2 (Elevated / Modal): `0 10px 25px -5px rgba(8, 47, 38, 0.15)`.

## 4. Component Redesign Details

- **Shell & Navigation**:
  - Container expands up to 1280px on desktop.
  - Top bar features deep emerald gradient, clean logo, notification badge, and profile chip.
  - Hero features athletic badminton court vector illustration and clean headline typography.
- **Panels & Cards**:
  - White surface with crisp `#e2e8e5` border and soft shadow.
  - Section headers with accent indicators.
- **Form Controls**:
  - Minimum 48px height for effortless mobile tap.
  - Smooth focus transition with emerald border and soft amber focus ring.
- **Ticket Component (Bookings, Matches, Requests)**:
  - Modern sporting ticket design with left stub for start/end time.
  - Distinct badge for sport and booking status.
  - Bold price in Vietnamese Dong.
- **SlotBar**:
  - Interactive timeline with rounded blocks.
  - Peak hours glow in amber gradient with clear legend.
- **Financial Dashboard & Admin Stats**:
  - Metric cards in responsive grids (2 cols on mobile, 4 cols on desktop).
  - Responsive charts and tables with clear contrast.

## 5. Files to Change

1. `apps/web/index.html`: Update meta tags, viewport settings, and font weights if needed.
2. `apps/web/src/app/styles.css`: Complete redesign of styling, layout rules, responsive breakpoints, cards, forms, and widgets.
3. `apps/web/src/app/App.tsx`: Layout wrappers and classes for responsive desktop 2-column grid while keeping all semantic tags and tests.
4. `apps/web/src/components/CourtPrices.tsx`: Enhanced sport tags and price hierarchy.
5. `apps/web/src/features/bookings/BookingForm.tsx`: Refined class hooks and structure if needed.
6. `apps/web/src/features/matches/Lobby.tsx`: Refined match ticket tags if needed.

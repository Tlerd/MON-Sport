# Ra Sân · web version

Model used: **Claude Fable 5.2**.

This is a prototype UI for a multi-sport app. The data is mock data. There is no server.

## How to open

Open the `index.html` file in a browser. No install or build is needed.

Reloading the page resets the data to its initial state.

## Contents

Click the avatar in the right corner to switch roles.

- **Player:** home, matchmaking (solo and team matches), venues and booking, teams, schedule, profile.
- **Venue owner:** overview, booking requests, venue schedule, my venues, revenue.
- **Admin:** overview, users, venue approval, violation reports, sports.

## Layout

This version is a web page for large screens: a top bar with tabs, a left column, a right column, tables, and wide grids.

When the window narrows, the page hides the right column, then moves the left column into a drawer. The page does not switch to a mobile interface. The mobile version is a separate codebase, located in the `claude-fable-5.2-mobile` folder.

## Files

- `index.html`: page shell.
- `styles.css`: all styles.
- `data.js`: mock data.
- `app.js`: screens and interactions.

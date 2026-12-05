---
style: ste80
lang: en
---

# Connect AI to MONSPORT

An AI, such as Claude Code, uses your account to work on MONSPORT. The AI searches for courts and checks open hours. The AI sends court booking requests and cancels bookings. The AI views matches and joins matches. Venue owners still confirm bookings by hand.

## Create a token

1. Log in to MONSPORT.
2. Open the "Profile" page.
3. Find the "AI Connection" section.
4. Enter a name for the token.
5. Select a permission: "Book courts" or "View only".
6. Select an expiration: 30 or 90 days.
7. Click "Create token".
8. Click "Copy" and save the token right away. The token appears only once.

Each account can have up to 5 active tokens (BR-59). Revoked or expired tokens do not count.

## Connect Claude Code

Run this command in your terminal. Replace `<mã>` with the token you just copied.

```bash
claude mcp add --transport http monsport https://monsport-774323404592.asia-southeast1.run.app/api/mcp --header "Authorization: Bearer <mã>"
```

Ask Claude, for example: Find an open football court for Saturday night.

Source: https://code.claude.com/docs/en/mcp

## Connect Claude on the web

This method does not need a token. Claude asks for your permission, and you click "Allow".

1. Open Claude on the web. Go to Settings, then Connectors.
2. Click "Add custom connector".
3. Paste the URL `https://monsport-774323404592.asia-southeast1.run.app/api/mcp`. The "AI Connection" section in "Profile" also shows this URL.
4. Click "Connect".
5. Log in to MONSPORT if Claude asks. If you log in with Google, return to Claude and click "Connect" again.
6. Select a permission: view only, or view and book courts.
7. Click "Allow".

To revoke:

1. Open the "Profile" page.
2. Find the "AI Connection" section, then "Connected apps".
3. Click "Revoke" on the app to remove.
4. Click "Confirm revoke".

That app loses access right away.

## Limits

- Each account can run up to 60 requests per minute across all tokens. That includes up to 10 write requests (BR-58).
- A token expires after 30 or 90 days.
- Each account can have up to 10 active OAuth connections (BR-60). An access token lasts 1 hour. A refresh token rotates on each use and expires after 30 days without use. A connection lasts up to 90 days.

## Revoke a token

1. Open the "Profile" page.
2. Find the "AI Connection" section.
3. Click "Revoke" on the token to remove.
4. Click "Confirm revoke".

The AI using that token loses access right away. When an account is locked and then unlocked, all old tokens expire.

## Security

Anyone with this token can book courts with your account. Do not send the token to other people.

A "View only" token cannot book courts. That token still lets others see your bookings and match lobbies.

- Do not paste the token into chats, issues, or screenshots.
- Revoke the token right away if you suspect it is exposed.

# Implementation Plan: Rust Anonymous Polling App

An anonymous, lightweight polling web application built in Rust using **Axum**, **SQLite (rusqlite/sqlx)**, **Maud (compile-time HTML templates)**, and **HTMX + Tailwind CSS v4**.

## Architecture & Project Structure

The project resides in `/Users/garypen/home_dev/votex`.

```
votex/
├── Cargo.toml
├── src/
│   ├── main.rs          # Server initialization, Axum routing, app state
│   ├── db.rs            # Database connection pool and SQL queries
│   ├── templates.rs     # UI templates using Maud macros
│   └── handlers.rs      # Axum request handlers for admin, voting, and HTMX endpoints
├── static/
│   └── app.css          # Minimal custom CSS (Tailwind CSS v4 loaded via script/CDN)
└── poll.db              # SQLite database (auto-created on startup)
```

---

## 1. Database Schema

We will use SQLite for local, embedded, and zero-configuration storage. To guarantee anonymity, **no voting logs, IP addresses, user-agent details, or vote timestamps are stored**.

```sql
-- Table to store polls
CREATE TABLE IF NOT EXISTS polls (
    id TEXT PRIMARY KEY,               -- UUID or high-entropy string
    title TEXT NOT NULL,
    description TEXT,
    status TEXT NOT NULL,              -- 'active' or 'closed'
    total_voters INTEGER NOT NULL,     -- Expected number of voters (e.g. 8)
    created_at INTEGER NOT NULL        -- Epoch timestamp (only for sorting polls list)
);

-- Table to store aggregated choice counts
CREATE TABLE IF NOT EXISTS poll_choices (
    id TEXT PRIMARY KEY,
    poll_id TEXT NOT NULL,
    choice_text TEXT NOT NULL,
    vote_count INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY(poll_id) REFERENCES polls(id) ON DELETE CASCADE
);

-- Table to store unused tokens (deleted atomically when vote is cast)
CREATE TABLE IF NOT EXISTS unused_tokens (
    token TEXT PRIMARY KEY,            -- High-entropy cryptographically secure hex string
    poll_id TEXT NOT NULL,
    FOREIGN KEY(poll_id) REFERENCES polls(id) ON DELETE CASCADE
);
```

---

## 2. Core Workflows

### A. Poll Creation (Admin)
1. Admin fills in:
   - Poll Title and Description.
   - List of choices (at least 2).
   - Number of expected voters ($N \le 10$).
2. The server:
   - Creates a unique `poll_id`.
   - Inserts choices with `vote_count = 0`.
   - Generates $N$ cryptographically secure random tokens (e.g., 32 hex chars using `rand`).
   - Inserts these tokens into the `unused_tokens` table.
3. The UI presents the admin with $N$ unique voting links: `http://<host>/vote?token=<token>`.
   - Admin can copy individual links or download a `.txt` file containing the list.
   - **Note:** The server has no association between the tokens and any identity. Once distributed, they are blind.

### B. Voting (Participant)
1. Participant visits `http://<host>/vote?token=<token>`.
2. The server verifies if the token exists in `unused_tokens` and checks if the corresponding poll is `active`.
   - **If valid:** Renders the voting form with options. The token is embedded as a hidden input.
   - **If invalid:** Displays "Invalid or already used token".
3. Casting the vote:
   - The user selects an option and submits.
   - In a single SQLite transaction:
     - Check if token is still in `unused_tokens` (prevent double-voting/race conditions).
     - Delete the token from `unused_tokens`.
     - Increment `vote_count` by 1 for the selected option in `poll_choices`.
   - Returns a success screen: "Vote successfully cast. Results will be shown once voting finishes."

### C. Delayed Results Reveal (Blind Voting)
1. **The Rule:** Results (counts, percentages, winner) are **never** shown to anyone while the poll is active *unless* the number of unused tokens for that poll is 0 (i.e. everyone has voted), OR the admin manually closes the poll.
2. The results screen (`/poll/<id>/results`) acts as follows:
   - If `unused_tokens` count is $>0$ and poll status is `active`:
     - Show: "Voting in progress. (X of Y votes cast)."
     - *Alternative (Timing-Attack Resistant):* Simply show "Voting in progress. Results will be revealed when all participants have voted." to avoid showing exactly *when* the count increments. Let's show a static wait page that polls via HTMX.
     - Add `hx-get="/poll/<id>/results" hx-trigger="every 10s" hx-swap="outerHTML"` so the page auto-refreshes seamlessly when completion happens.
   - If `unused_tokens` count is $0$ or poll status is `closed`:
     - Render the poll's choice options with their `vote_count` and visual progress bars.

---

## 3. UI Design System (Tailwind CSS v4 & Maud)

We'll use a premium dark-themed aesthetic with a clean glassmorphism styling to look modern and elegant.

- **Background:** Deep slate/indigo-gray gradient (`bg-gradient-to-br from-slate-900 via-slate-950 to-indigo-950`).
- **Cards:** Semitransparent slate with subtle borders (`bg-slate-900/60 backdrop-blur-md border border-slate-800`).
- **Typography:** Sans-serif (Inter via Google Fonts), clean sizing.
- **Accents:** Neon indigo/violet glow for buttons, interactive active states, and success notifications.

---

## 4. Implementation Steps

1. **Step 1: Setup Cargo Project**
   - Initialize Cargo project `votex` under `/Users/garypen/home_dev/`.
   - Add dependencies: `axum`, `tokio`, `rusqlite`, `r2d2`, `r2d2_sqlite`, `maud`, `serde`, `rand`, `uuid`.
2. **Step 2: Database Layer (`db.rs`)**
   - Establish connection pool.
   - Create tables if they do not exist.
   - Write functions for poll creation, token verification, atomic voting transaction, and results querying.
3. **Step 3: UI Layout & Pages (`templates.rs`)**
   - Define a master page template.
   - Create templates for: Poll Creation (Admin Index), Poll Details/Token Management, Voting Screen, Success State, Results Screen.
4. **Step 4: Request Handlers & Routing (`handlers.rs`, `main.rs`)**
   - Implement handlers.
   - Wire up router, static file serving (for css), and start Server.
5. **Step 5: Verification & Testing**
   - Run the server.
   - Perform end-to-end voting test to ensure atomic consumption and delayed results reveal work correctly.

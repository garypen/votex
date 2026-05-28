# Context: Rust Anonymous Polling App
The goal is to build a web-based anonymous voting poll application with the following constraints and architectural choices:

## Core Constraints
- **Frequency:** Runs roughly every six months.
- **Scale:** Under 10 participants.
- **Primary Requirement:** Absolute anonymity. Small group size means standard real-time updates are vulnerable to timing attacks/process of elimination.

## Tech Stack
- **Backend:** Rust using `axum` and `tokio`.
- **Database:** `sqlite` (embedded, lightweight).
- **UI Paradigm:** `HTMX` + `Tailwind CSS` + `maud` (compile-time HTML templates in Rust). No heavy JS frameworks.

## Anonymity Strategy (Delayed Reveal)
1. **Token System:** Generate high-entropy, single-use tokens saved in an `unused_tokens` table. Tokens are distributed randomly/blindly to participants.
2. **Atomic Consumption:** When a vote is cast, verify the token, delete it atomically, and increment the choice count in a separate aggregate table.
3. **No Timestamps:** Do not log individual vote timestamps or individual database rows to prevent correlation attacks.
4. **Blind Voting:** Hide progress bars during active voting. Results are only revealed via an HTMX swap once all expected participants have voted or an admin closes the poll.

## Security & Authentication
- **Boundary:** All routes are protected by default except `/vote`, `/poll/:id/results`, and `/login`.
- **Mechanism:** Axum middleware (`middleware::from_fn`) intercepting an `HttpOnly`, `Secure`, `SameSite=Strict` cookie named `votex-admin`.
- **Flow:** Unauthorized attempts to hit admin sub-routes trigger a `303 Redirect` back to `/login`.

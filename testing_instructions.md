# Walkthrough & Testing Instructions

This guide provides steps to compile, run, and verify the Rust anonymous polling application.

## 1. Running the Application

In your terminal, navigate to the project directory and run the cargo server:

```bash
cd /Users/garypen/home_dev/votex
cargo run
```

You should see log output starting up:
```
Database initialized successfully at poll.db
Server starting on http://localhost:3000
```

---

## 2. Walkthrough: Testing the Anonymity & Delayed Reveal

Follow these steps to experience the complete anonymous voting flow and test the delayed results reveal.

### Step A: Create a Poll
1. Open your browser and navigate to `http://localhost:3000`.
2. On the left side under **Create New Poll**, fill in the details:
   - **Poll Title:** `Where should we have dinner?`
   - **Description:** `Anonymous choice for the upcoming team lunch.`
   - **Expected Voters:** `3` (keep it small for easy testing)
   - **Choices:**
     ```
     Italian Bistro
     Sushi Lounge
     Taco Garden
     ```
3. Click **Create Poll & Generate Tokens**.
4. You will be redirected to the **Manage Poll** dashboard at `http://localhost:3000/poll/<poll-uuid>`.

---

### Step B: Distribute & Track Blind Links
1. On the **Manage Poll** dashboard, you will see exactly 3 unique **Blind Voting Links**.
2. Click **Download Links (.txt)** to save them locally, or copy them individually.
3. Observe the details card:
   - **Status:** `Active (Accepting Votes)`
   - **Votes Cast:** `0 / 3`
   - **Unused Tokens Remaining:** `3`
4. Click the **View Results** button to go to `/poll/<poll-uuid>/results`.
5. Observe the waiting screen:
   - It displays a pulsing loading indicator: `⏳ Voting is currently in progress.`
   - It shows `Voted: 0 / 3 (0%)`.
   - Keep this page open in one of your browser windows!

---

### Step C: Cast Vote 1 (Partial Voting)
1. Open a new private/incognito window (or use a different browser).
2. Paste the **first** voting link (e.g., `http://localhost:3000/vote?token=<token-1>`).
3. Select `Sushi Lounge` and click **Submit Anonymous Vote**.
4. You will see a success screen: `🎉 Vote Cast Successfully! Your voting token has been atomically destroyed.`
5. Now, check the **Results** page you kept open in the first window.
6. Within 5 seconds, you will notice the progress bar automatically increments via HTMX polling to show:
   - `Voted: 1 / 3 (33%)`
   - **Crucial:** The choice counts and winning choices are still completely hidden! No one knows who or what choice was voted for.

---

### Step D: Try Double Voting
1. Refresh the page on your incognito tab (or press the back button) and try to submit the form again with `<token-1>`.
2. The page will immediately reject the submission and show:
   - `This token has already been consumed or is invalid.`
3. This verifies the **atomic consumption constraint**: the token is deleted from the database in the exact same transaction that increments the vote, preventing double-voting.

---

### Step E: Cast Vote 2
1. In your incognito window, paste the **second** voting link: `http://localhost:3000/vote?token=<token-2>`.
2. Select `Taco Garden` and submit.
3. Check the **Results** page. It will update automatically to `Voted: 2 / 3 (66%)`. The results are still blind.

---

### Step F: Cast Vote 3 & The Automatic Reveal
1. In your incognito window, paste the **third** (and final) voting link: `http://localhost:3000/vote?token=<token-3>`.
2. Select `Sushi Lounge` and submit.
3. Check the **Results** page.
4. **Instantly/within 5 seconds:** The polling loader disappears, and the page swaps in the finalized results:
   - `Sushi Lounge: 2 votes (66%) [Winner]`
   - `Taco Garden: 1 vote (33%)`
   - `Italian Bistro: 0 votes (0%)`
5. At this point, the poll is automatically finalized because all expected tokens have been consumed.

---

### Step G: Alternative (Manual Close)
If you create a poll with 5 expected voters but only 3 show up, you can go to the **Manage Poll** page as an admin and click the **⚠️ Close Poll Early** button. This will force the poll state to `closed`, immediately destroying any remaining tokens and revealing the results on the results page.

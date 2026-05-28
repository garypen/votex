use crate::db::{Choice, Poll};
use maud::{DOCTYPE, Markup, html};

pub fn layout(title: &str, content: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" class="h-full" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (title) }
                // Tailwind CSS v4 Browser Compiler
                script src="https://unpkg.com/@tailwindcss/browser@4" {}
                // HTMX
                script src="https://unpkg.com/htmx.org@1.9.12" {}
                // Google Fonts
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link href="https://fonts.googleapis.com/css2?family=Outfit:wght@300;400;500;600;700&display=swap" rel="stylesheet";
                style {
                    "body { font-family: 'Outfit', sans-serif; }"
                }
            }
            body class="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-indigo-950 text-slate-100 flex flex-col" {
                // Navigation Bar
                header class="border-b border-slate-800/80 bg-slate-950/70 backdrop-blur-md sticky top-0 z-50 shadow-sm" {
                    div class="max-w-5xl mx-auto px-4 py-4 flex items-center justify-between" {
                        a href="/" class="text-2xl font-bold tracking-tight bg-gradient-to-r from-violet-400 via-fuchsia-400 to-indigo-400 bg-clip-text text-transparent hover:opacity-90 transition-opacity flex items-center gap-2" {
                            span { "🔒" }
                            span { "Votex" }
                        }
                        nav class="flex gap-4" {
                            a href="/" class="text-sm font-medium text-slate-400 hover:text-slate-100 transition-colors py-1 px-3 rounded-lg hover:bg-slate-900/60" { "Dashboard" }
                        }
                    }
                }

                // Main Content
                main class="flex-grow max-w-5xl mx-auto px-4 py-8 w-full" {
                    (content)
                }

                // Footer
                footer class="border-t border-slate-900/80 bg-slate-950/40 py-6 text-center text-xs text-slate-500" {
                    p { "Votex • Cryptographically Blind Delayed-Reveal Polling" }
                    p class="mt-1 text-slate-600" { "Rust + Axum + HTMX + SQLite" }
                }
            }
        }
    }
}

pub fn admin_dashboard(polls: &[(Poll, i32)]) -> Markup {
    html! {
        div class="grid grid-cols-1 lg:grid-cols-3 gap-8" {
            // Left Column - Poll Creation
            div class="lg:col-span-1" {
                div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-2xl p-6 shadow-xl sticky top-24" {
                    h2 class="text-xl font-bold text-slate-100 mb-6 flex items-center gap-2" {
                        span class="text-violet-400" { "📝" }
                        span { "Create New Poll" }
                    }

                    form action="/poll/create" method="POST" class="space-y-5" {
                        div class="flex flex-col gap-1.5" {
                            label for="title" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Poll Title" }
                            input type="text" id="title" name="title" required
                                placeholder="e.g., Where should we go for lunch?"
                                class="bg-slate-950/80 border border-slate-800 rounded-xl px-4 py-2.5 text-sm text-slate-100 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all";
                        }

                        div class="flex flex-col gap-1.5" {
                            label for="description" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Description (Optional)" }
                            textarea id="description" name="description" rows="2"
                                placeholder="Provide context for the voters..."
                                class="bg-slate-950/80 border border-slate-800 rounded-xl px-4 py-2.5 text-sm text-slate-100 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all" {}
                        }

                        div class="flex flex-col gap-1.5" {
                            label for="total_voters" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Number of Expected Voters" }
                            input type="number" id="total_voters" name="total_voters" min="2" max="100" required value="5"
                                class="bg-slate-950/80 border border-slate-800 rounded-xl px-4 py-2.5 text-sm text-slate-100 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all";
                            span class="text-[11px] text-slate-500" { "Used to determine when to reveal results automatically." }
                        }

                        div class="flex flex-col gap-1.5" {
                            label for="choices" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Choices (One per line)" }
                            textarea id="choices" name="choices" rows="4" required
                                placeholder="Option A\nOption B\nOption C"
                                class="bg-slate-950/80 border border-slate-800 rounded-xl px-4 py-2.5 text-sm text-slate-100 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all" {}
                            span class="text-[11px] text-slate-500" { "Enter at least 2 choices." }
                        }

                        button type="submit" class="w-full bg-gradient-to-r from-violet-600 to-indigo-600 hover:from-violet-500 hover:to-indigo-500 text-white font-medium text-sm py-3 px-4 rounded-xl shadow-lg shadow-indigo-500/10 active:scale-[0.98] transition-all cursor-pointer text-center" {
                            "Create Poll & Generate Tokens"
                        }
                    }
                }
            }

            // Right Column - Polls List
            div class="lg:col-span-2 space-y-6" {
                h2 class="text-xl font-bold text-slate-100 flex items-center justify-between" {
                    div class="flex items-center gap-2" {
                        span class="text-indigo-400" { "📊" }
                        span { "Active & Past Polls" }
                    }
                    a href="/logout" class="bg-rose-950/40 hover:bg-rose-900/40 text-rose-400 hover:text-rose-350 text-xs font-semibold py-1.5 px-3 rounded-xl border border-rose-900/50 transition-colors" {
                        "🔒 Logout"
                    }
                }

                @if polls.is_empty() {
                    div class="bg-slate-900/30 border border-dashed border-slate-800 rounded-2xl p-12 text-center text-slate-500" {
                        p class="text-lg" { "No polls created yet." }
                        p class="text-sm mt-1" { "Create a poll using the form on the left to get started." }
                    }
                } @else {
                    div class="grid grid-cols-1 gap-4" {
                        @for (poll, unused) in polls {
                            div class="bg-slate-900/40 hover:bg-slate-900/60 border border-slate-800/80 rounded-2xl p-6 transition-all duration-200 shadow-md flex flex-col md:flex-row md:items-center justify-between gap-6 hover:scale-[1.01]" {
                                div class="space-y-2" {
                                    div class="flex items-center gap-2.5" {
                                        h3 class="text-lg font-bold text-slate-100" { (poll.title) }
                                        @if poll.status == "active" {
                                            span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-400 border border-emerald-500/20" { "Active" }
                                        } @else {
                                            span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium bg-slate-800 text-slate-400 border border-slate-700" { "Closed" }
                                        }
                                    }
                                    @if !poll.description.is_empty() {
                                        p class="text-sm text-slate-400 line-clamp-2" { (poll.description) }
                                    }
                                    div class="flex items-center gap-4 text-xs text-slate-500" {
                                        span { "Voters: " (poll.total_voters) }
                                        span { "•" }
                                        @if poll.status == "active" {
                                            @let voted = poll.total_voters - unused;
                                            span { (voted) " of " (poll.total_voters) " votes cast" }
                                        } @else {
                                            span { "All votes finalized" }
                                        }
                                    }
                                }
                                div class="flex items-center gap-2 shrink-0" {
                                    a href={"/poll/" (poll.id)} class="bg-slate-800 hover:bg-slate-700 text-slate-200 hover:text-slate-100 text-xs font-medium py-2.5 px-4 rounded-xl border border-slate-700/60 transition-colors" {
                                        "Manage & Tokens"
                                    }
                                    a href={"/poll/" (poll.id) "/results"} class="bg-indigo-600/25 hover:bg-indigo-600/40 text-indigo-300 hover:text-indigo-200 text-xs font-medium py-2.5 px-4 rounded-xl border border-indigo-500/30 transition-colors" {
                                        "View Results"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn poll_management(poll: &Poll, unused_tokens: &[String], host: &str) -> Markup {
    let total_voters = poll.total_voters;
    let unused_count = unused_tokens.len() as i32;
    let votes_cast = total_voters - unused_count;

    html! {
        div class="space-y-8" {
            // Header / Details Card
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-2xl p-6 shadow-xl" {
                div class="flex flex-col md:flex-row justify-between items-start md:items-center gap-4 border-b border-slate-800/60 pb-6" {
                    div class="space-y-1.5" {
                        div class="flex items-center gap-3" {
                            h1 class="text-2xl font-bold text-slate-100" { (poll.title) }
                            @if poll.status == "active" {
                                span class="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-400 border border-emerald-500/20" { "Active" }
                            } @else {
                                span class="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-slate-800 text-slate-400 border border-slate-700" { "Closed" }
                            }
                        }
                        @if !poll.description.is_empty() {
                            p class="text-slate-400 text-sm" { (poll.description) }
                        }
                    }

                    div class="flex items-center gap-3" {
                        @if poll.status == "active" {
                            form action={"/poll/" (poll.id) "/close"} method="POST" class="m-0" {
                                button type="submit" class="bg-amber-600/20 hover:bg-amber-600/35 text-amber-300 hover:text-amber-200 border border-amber-500/30 text-xs font-semibold py-2.5 px-4 rounded-xl transition-all cursor-pointer" {
                                    "⚠️ Close Poll Early"
                                }
                            }
                        }
                        form action={"/poll/" (poll.id) "/delete"} method="POST" class="m-0"
                              onsubmit="return confirm('Are you sure you want to permanently delete this poll and all associated data? This action cannot be undone.');" {
                            button type="submit" class="bg-rose-950/60 hover:bg-rose-900/60 text-rose-400 hover:text-rose-300 border border-rose-900/60 text-xs font-semibold py-2.5 px-4 rounded-xl transition-all cursor-pointer" {
                                "🗑️ Delete Poll"
                            }
                        }
                    }
                }

                div class="grid grid-cols-2 md:grid-cols-4 gap-6 pt-6" {
                    div {
                        p class="text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Status" }
                        p class="text-sm font-semibold text-slate-200 mt-1" {
                            @if poll.status == "active" {
                                "Active (Accepting Votes)"
                            } @else {
                                "Closed (Results Finalized)"
                            }
                        }
                    }
                    div {
                        p class="text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Total Expected Voters" }
                        p class="text-sm font-semibold text-slate-200 mt-1" { (total_voters) }
                    }
                    div {
                        p class="text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Votes Cast" }
                        p class="text-sm font-semibold text-slate-200 mt-1" { (votes_cast) " / " (total_voters) }
                    }
                    div {
                        p class="text-xs font-semibold text-slate-500 uppercase tracking-wider" { "Unused Tokens Remaining" }
                        p class="text-sm font-semibold text-slate-200 mt-1" { (unused_count) }
                    }
                }
            }

            // Tokens Section
            @if poll.status == "active" {
                div class="bg-slate-900/40 border border-slate-800/80 rounded-2xl p-6" {
                    div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 mb-6" {
                        div class="space-y-1" {
                            h2 class="text-lg font-bold text-slate-100" { "Blind Voting Links" }
                            p class="text-xs text-slate-400" {
                                "Distribute these URLs randomly. Each link can be used exactly once."
                            }
                        }
                        a href={"/poll/" (poll.id) "/tokens/download"} class="bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs font-semibold py-2.5 px-4 rounded-xl border border-slate-750 flex items-center gap-2 transition-colors cursor-pointer" {
                            span { "📥" }
                            span { "Download Links (.txt)" }
                        }
                    }

                    @if unused_tokens.is_empty() {
                        div class="p-8 text-center text-slate-500 border border-dashed border-slate-800 rounded-xl bg-slate-950/20" {
                            "All tokens have been used. No active voting links remaining."
                        }
                    } @else {
                        div class="grid grid-cols-1 gap-3" {
                            @for token in unused_tokens {
                                @let vote_url = format!("http://{}/vote?poll_id={}&token={}", host, poll.id, token);
                                div class="flex items-center gap-3 bg-slate-950/50 border border-slate-850 p-3 rounded-xl hover:border-slate-800 transition-colors" {
                                    input type="text" readonly value=(vote_url)
                                        class="bg-transparent border-none text-xs text-slate-300 flex-grow focus:outline-none select-all font-mono";
                                    button onclick={"navigator.clipboard.writeText('" (vote_url) "'); this.textContent = 'Copied!'; setTimeout(() => this.textContent = 'Copy', 1500);" }
                                        class="bg-indigo-600/20 hover:bg-indigo-600/45 border border-indigo-500/20 hover:border-indigo-500/40 text-indigo-300 text-xs font-semibold py-1.5 px-3 rounded-lg cursor-pointer transition-colors active:scale-95 shrink-0" {
                                        "Copy"
                                    }
                                }
                            }
                        }
                    }
                }
            } @else {
                div class="bg-slate-900/20 border border-slate-800/80 rounded-2xl p-6 text-center text-slate-500" {
                    p { "This poll is closed. All unused tokens are disabled or deleted." }
                    a href={"/poll/" (poll.id) "/results"} class="mt-4 inline-block bg-indigo-600 hover:bg-indigo-500 text-slate-100 text-sm font-semibold py-2.5 px-6 rounded-xl transition-colors" {
                        "Go to Results Page"
                    }
                }
            }
        }
    }
}

pub fn voting_page(poll: &Poll, choices: &[Choice], token: &str, error: Option<&str>) -> Markup {
    html! {
        div class="max-w-xl mx-auto" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6" {
                // Header
                div class="text-center space-y-2 border-b border-slate-800/60 pb-6" {
                    span class="text-4xl" { "🗳️" }
                    h1 class="text-2xl font-bold text-slate-100 tracking-tight" { (poll.title) }
                    @if !poll.description.is_empty() {
                        p class="text-slate-400 text-sm mt-2 leading-relaxed" { (poll.description) }
                    }
                    p class="text-[11px] text-slate-500 uppercase tracking-widest mt-4 font-semibold" { "🔒 100% Anonymous Vote" }
                }

                @if let Some(err) = error {
                    div class="bg-rose-500/10 border border-rose-500/20 rounded-xl p-4 text-sm text-rose-400 text-center" {
                        (err)
                    }
                }

                form action="/vote" method="POST" class="space-y-6" {
                    input type="hidden" name="token" value=(token);
                    input type="hidden" name="poll_id" value=(poll.id);

                    div class="space-y-3" {
                        p class="text-xs font-semibold text-slate-400 uppercase tracking-wider mb-2" { "Select one option:" }
                        @for choice in choices {
                            label class="flex items-center justify-between p-4 bg-slate-950/40 hover:bg-slate-900/50 border border-slate-800/80 hover:border-violet-500/40 rounded-2xl cursor-pointer transition-all duration-150 group" {
                                div class="flex items-center gap-3.5" {
                                    input type="radio" name="choice_id" value=(choice.id) required
                                        class="w-4 h-4 text-violet-600 bg-slate-950 border-slate-800 focus:ring-violet-500 focus:ring-offset-slate-950";
                                    span class="text-slate-200 group-hover:text-slate-100 font-medium transition-colors" { (choice.choice_text) }
                                }
                            }
                        }
                    }

                    div class="pt-4 border-t border-slate-800/60" {
                        button type="submit" class="w-full bg-gradient-to-r from-violet-600 to-indigo-600 hover:from-violet-500 hover:to-indigo-500 text-white font-semibold py-3.5 px-6 rounded-2xl shadow-lg shadow-indigo-500/10 active:scale-[0.98] transition-all cursor-pointer text-center" {
                            "Submit Anonymous Vote"
                        }
                        p class="text-center text-[10px] text-slate-500 mt-3" {
                            "Once clicked, your single-use token will be atomically deleted, and the selected choice count will increment."
                        }
                    }
                }
            }
        }
    }
}

pub fn enter_token_page(error: Option<&str>, poll_id: Option<&str>) -> Markup {
    html! {
        div class="max-w-md mx-auto" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6" {
                div class="text-center space-y-2" {
                    span class="text-4xl" { "🔑" }
                    h1 class="text-xl font-bold text-slate-100" { "Enter Voting Token" }
                    p class="text-xs text-slate-400" { "Enter your secret single-use voting token to access the poll." }
                }

                @if let Some(err) = error {
                    div class="bg-rose-500/10 border border-rose-500/20 rounded-xl p-3 text-xs text-rose-400 text-center space-y-3" {
                        p { (err) }
                        @if let Some(pid) = poll_id {
                            div class="pt-2 border-t border-rose-500/10" {
                                a href={"/poll/" (pid) "/results"} class="inline-block bg-rose-500/20 hover:bg-rose-500/30 text-rose-300 text-xs font-semibold py-1.5 px-4 rounded-xl border border-rose-500/30 transition-colors" {
                                    "📊 View Poll Results"
                                }
                            }
                        }
                    }
                }

                form action="/vote" method="GET" class="space-y-4" {
                    div class="flex flex-col gap-2" {
                        input type="text" name="token" required placeholder="e.g. 7f83e2a..."
                            class="bg-slate-950/80 border border-slate-850 rounded-xl px-4 py-3 text-sm text-slate-200 text-center font-mono focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all";
                    }

                    button type="submit" class="w-full bg-slate-800 hover:bg-slate-700 text-slate-200 font-semibold text-sm py-3 px-4 rounded-xl border border-slate-700 transition-colors cursor-pointer" {
                        "Proceed to Vote"
                    }
                }
            }
        }
    }
}

pub fn vote_success_page(poll_id: &str) -> Markup {
    html! {
        div class="max-w-md mx-auto text-center" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6" {
                span class="text-5xl inline-block animate-bounce" { "🎉" }
                h1 class="text-2xl font-bold text-slate-100" { "Vote Cast Successfully!" }

                div class="text-sm text-slate-400 space-y-3 px-2 text-center" {
                    p { "Your voting token has been atomically destroyed." }
                    p { "To prevent timing attacks, results are kept secret until everyone has voted." }
                }

                div class="pt-4 border-t border-slate-800/60 flex flex-col gap-3" {
                    a href={"/poll/" (poll_id) "/results"} class="w-full bg-gradient-to-r from-violet-600 to-indigo-600 hover:from-violet-500 hover:to-indigo-500 text-white font-semibold py-3 px-4 rounded-xl shadow-lg shadow-indigo-500/10 transition-all text-center" {
                        "Check Results Status"
                    }
                    a href="/" class="text-xs text-slate-400 hover:text-slate-300 transition-colors" {
                        "Back to Dashboard"
                    }
                }
            }
        }
    }
}

pub fn results_waiting_page(poll: &Poll, votes_cast: i32, total_voters: i32) -> Markup {
    html! {
        div class="max-w-xl mx-auto" hx-get={"/poll/" (poll.id) "/results"} hx-trigger="every 5s" hx-swap="outerHTML" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6 text-center" {
                div class="space-y-2" {
                    span class="text-4xl inline-block animate-pulse" { "⏳" }
                    h1 class="text-2xl font-bold text-slate-100" { (poll.title) }
                    p class="text-sm text-slate-400" { "Voting is currently in progress." }
                }

                // Progress Bar of voters
                @let pct = if total_voters > 0 { (votes_cast as f32 / total_voters as f32 * 100.0) as i32 } else { 0 };
                div class="space-y-2 py-4" {
                    div class="flex justify-between text-xs text-slate-400 px-1 font-semibold" {
                        span { "Voted: " (votes_cast) " / " (total_voters) }
                        span { (pct) "%" }
                    }
                    div class="w-full bg-slate-950 rounded-full h-3 overflow-hidden border border-slate-850" {
                        div class="bg-gradient-to-r from-violet-500 to-indigo-500 h-full rounded-full transition-all duration-500" style={"width: " (pct) "%"} {}
                    }
                }

                div class="bg-slate-950/40 border border-slate-850 p-4 rounded-2xl text-xs text-slate-400 leading-relaxed text-center" {
                    p { "🔒 Results will be automatically revealed here once all expected participants have voted." }
                    p class="mt-2 text-[10px] text-slate-500" { "Page will automatically refresh. Keep this tab open." }
                }

                div class="pt-4 border-t border-slate-800/60" {
                    a href="/" class="text-xs text-slate-400 hover:text-slate-300 transition-colors" {
                        "Back to Dashboard"
                    }
                }
            }
        }
    }
}

pub fn results_revealed_page(poll: &Poll, choices: &[Choice]) -> Markup {
    let total_votes: i32 = choices.iter().map(|c| c.vote_count).sum();

    // Find winner to highlight it
    let max_votes = choices.iter().map(|c| c.vote_count).max().unwrap_or(0);

    html! {
        div class="max-w-xl mx-auto" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6" {
                // Header
                div class="text-center space-y-2 border-b border-slate-800/60 pb-6" {
                    span class="text-4xl" { "🏆" }
                    h1 class="text-2xl font-bold text-slate-100" { (poll.title) }
                    @if !poll.description.is_empty() {
                        p class="text-slate-400 text-sm mt-1" { (poll.description) }
                    }
                    p class="text-[11px] text-emerald-400 font-bold uppercase tracking-widest mt-3 flex items-center justify-center gap-1.5" {
                        span { "✓" }
                        span { "Results Finalized" }
                    }
                }

                // Results list
                div class="space-y-5" {
                    @for choice in choices {
                        @let is_winner = choice.vote_count == max_votes && total_votes > 0;
                        @let pct = if total_votes > 0 { (choice.vote_count as f32 / total_votes as f32 * 100.0) as i32 } else { 0 };

                        div class="space-y-1.5" {
                            div class="flex justify-between items-center text-sm" {
                                div class="flex items-center gap-2" {
                                    span class="font-medium text-slate-200" { (choice.choice_text) }
                                    @if is_winner {
                                        span class="text-[10px] bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 px-1.5 py-0.5 rounded-md font-semibold" { "Winner" }
                                    }
                                }
                                span class="font-bold text-slate-100" { (choice.vote_count) " votes (" (pct) "%)" }
                            }
                            div class="w-full bg-slate-950 rounded-full h-3 overflow-hidden border border-slate-850" {
                                @if is_winner {
                                    div class="bg-gradient-to-r from-emerald-500 to-teal-500 h-full rounded-full transition-all duration-500" style={"width: " (pct) "%"} {}
                                } @else {
                                    div class="bg-slate-700 h-full rounded-full transition-all duration-500" style={"width: " (pct) "%"} {}
                                }
                            }
                        }
                    }
                }

                div class="text-center text-xs text-slate-500 pt-6 border-t border-slate-800/60" {
                    "Total Votes Cast: " (total_votes)
                }

                div class="pt-2 text-center" {
                    a href="/" class="inline-block text-xs text-indigo-400 hover:text-indigo-300 font-medium transition-colors" {
                        "← Return to Dashboard"
                    }
                }
            }
        }
    }
}

pub fn login_page(error: Option<&str>) -> Markup {
    html! {
        div class="max-w-md mx-auto" {
            div class="bg-slate-900/60 backdrop-blur-md border border-slate-800/80 rounded-3xl p-8 shadow-2xl space-y-6" {
                div class="text-center space-y-2" {
                    span class="text-4xl" { "🔒" }
                    h1 class="text-2xl font-bold text-slate-100" { "Admin Login" }
                    p class="text-xs text-slate-400" { "Authenticate to manage polls and view results" }
                }

                @if let Some(err) = error {
                    div class="bg-rose-500/10 border border-rose-500/20 rounded-xl p-3 text-xs text-rose-400 text-center" {
                        (err)
                    }
                }

                form action="/login" method="POST" class="space-y-4" {
                    div class="flex flex-col gap-2" {
                        label for="username" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Username" }
                        input type="text" id="username" name="username" required placeholder="admin"
                            class="bg-slate-950/80 border border-slate-850 rounded-xl px-4 py-3 text-sm text-slate-200 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all";
                    }

                    div class="flex flex-col gap-2" {
                        label for="password" class="text-xs font-semibold text-slate-400 uppercase tracking-wider" { "Password" }
                        input type="password" id="password" name="password" required placeholder="••••••••"
                            class="bg-slate-950/80 border border-slate-850 rounded-xl px-4 py-3 text-sm text-slate-200 focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent transition-all";
                    }

                    button type="submit" class="w-full bg-gradient-to-r from-violet-600 to-indigo-600 hover:from-violet-500 hover:to-indigo-500 text-white font-semibold text-sm py-3 px-4 rounded-xl shadow-lg shadow-indigo-500/10 transition-all cursor-pointer text-center" {
                        "Log In"
                    }
                }
            }
        }
    }
}


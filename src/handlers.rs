use axum::{
    Form,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, Request, StatusCode},
    middleware::Next,
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_extra::extract::CookieJar;
use maud::html;
use serde::Deserialize;

use crate::db::{self, DbPool, VoteError};
use crate::templates;

static SESSION_KEY: &str = "019e6ecd-4b76-7125-8778-68acf1b538a3";
static SESSION_NAME: &str = "votex-admin";

tokio::task_local! {
    pub static IS_AUTHENTICATED: bool;
}

fn is_logged_in(cookie_jar: &CookieJar) -> bool {
    cookie_jar
        .get(SESSION_NAME)
        .map(|c| c.value() == SESSION_KEY)
        .unwrap_or(false)
}

// Form payload structures
#[derive(Deserialize)]
pub struct CreatePollForm {
    pub title: String,
    pub description: String,
    pub total_voters: i32,
    pub choices: String,
}

#[derive(Deserialize)]
pub struct VoteForm {
    pub token: String,
    pub choice_id: String,
    pub poll_id: Option<String>,
}

#[derive(Deserialize)]
pub struct TokenQuery {
    pub token: Option<String>,
    pub poll_id: Option<String>,
}

// Custom error wrapper to return user-friendly error responses
#[derive(Debug)]
pub struct AppError(StatusCode, String);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let is_authenticated = IS_AUTHENTICATED.try_with(|&auth| auth).unwrap_or(false);
        let markup = templates::layout(
            "Error",
            html! {
                div class="max-w-md mx-auto text-center py-12" {
                    div class="bg-slate-900/60 backdrop-blur-md border border-slate-850 rounded-3xl p-8 shadow-2xl space-y-6" {
                        span class="text-5xl inline-block" { "⚠️" }
                        h1 class="text-2xl font-bold text-rose-400" { "An Error Occurred" }
                        p class="text-sm text-slate-400" { (self.1) }
                        div class="pt-4 border-t border-slate-800/60" {
                            a href="/" class="inline-block bg-slate-800 hover:bg-slate-700 text-slate-200 text-sm font-semibold py-2.5 px-6 rounded-xl border border-slate-700 transition-colors" {
                                "Return to Dashboard"
                            }
                        }
                    }
                }
            },
            is_authenticated,
        );
        (self.0, Html(markup.into_string())).into_response()
    }
}

fn map_db_error<E: std::fmt::Display>(err: E) -> AppError {
    AppError(
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("Database error: {}", err),
    )
}

pub async fn admin_auth_middleware(
    cookie_jar: CookieJar,
    request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check for your session token/cookie name
    if let Some(cookie) = cookie_jar.get(SESSION_NAME)
        && cookie.value() == SESSION_KEY
    {
        // Token is valid, proceed to the protected route
        let response = IS_AUTHENTICATED
            .scope(true, async move { next.run(request).await })
            .await;
        return Ok(response);
    }

    // If unauthorized, redirect them to the admin login page
    // (Or return StatusCode::UNAUTHORIZED if it's an API route)
    Ok(Redirect::to("/login").into_response())
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

pub async fn login_get_handler(cookie_jar: CookieJar) -> impl IntoResponse {
    // If already logged in, redirect to dashboard "/"
    if let Some(cookie) = cookie_jar.get(SESSION_NAME)
        && cookie.value() == SESSION_KEY
    {
        return Redirect::to("/").into_response();
    }

    let markup = templates::login_page(None);
    Html(templates::layout("Admin Login | Votex", markup, false).into_string()).into_response()
}

pub async fn login_post_handler(
    cookie_jar: CookieJar,
    Form(payload): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let expected_password = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin".to_string());

    if payload.username == "admin" && payload.password == expected_password {
        let cookie = axum_extra::extract::cookie::Cookie::build((SESSION_NAME, SESSION_KEY))
            .path("/")
            .http_only(true)
            .same_site(axum_extra::extract::cookie::SameSite::Strict)
            .secure(true)
            .build();

        let updated_jar = cookie_jar.add(cookie);
        Ok((updated_jar, Redirect::to("/")).into_response())
    } else {
        let markup = templates::login_page(Some("Invalid username or password."));
        Ok(
            Html(templates::layout("Admin Login | Votex", markup, false).into_string())
                .into_response(),
        )
    }
}

pub async fn logout_handler(cookie_jar: CookieJar) -> impl IntoResponse {
    let updated_jar = cookie_jar.remove(axum_extra::extract::cookie::Cookie::new(SESSION_NAME, ""));
    (updated_jar, Redirect::to("/login"))
}
// 1. Admin Dashboard
pub async fn admin_dashboard_handler(
    State(pool): State<DbPool>,
) -> Result<impl IntoResponse, AppError> {
    let polls = db::list_polls(&pool).map_err(map_db_error)?;
    let mut polls_with_tokens = Vec::new();

    for poll in polls {
        let unused_count = db::get_unused_tokens_count(&pool, &poll.id).map_err(map_db_error)?;
        polls_with_tokens.push((poll, unused_count));
    }

    let markup = templates::admin_dashboard(&polls_with_tokens);
    Ok(Html(
        templates::layout("Dashboard | Votex", markup, true).into_string(),
    ))
}

// 2. Create Poll Action
pub async fn create_poll_handler(
    State(pool): State<DbPool>,
    Form(payload): Form<CreatePollForm>,
) -> Result<impl IntoResponse, AppError> {
    let choices: Vec<String> = payload
        .choices
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if choices.len() < 2 {
        return Err(AppError(
            StatusCode::BAD_REQUEST,
            "Please provide at least 2 choices.".to_string(),
        ));
    }

    if payload.total_voters < 1 {
        return Err(AppError(
            StatusCode::BAD_REQUEST,
            "Expected voters must be at least 1.".to_string(),
        ));
    }

    let (poll_id, _) = db::create_poll(
        &pool,
        &payload.title,
        &payload.description,
        payload.total_voters,
        choices,
    )
    .map_err(map_db_error)?;

    // Redirect to management page for the newly created poll
    let headers = [("Location", format!("/poll/{}", poll_id))];
    Ok((StatusCode::SEE_OTHER, headers))
}

// 3. Poll Management (View details and tokens)
pub async fn poll_management_handler(
    State(pool): State<DbPool>,
    Path(poll_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let poll = db::get_poll(&pool, &poll_id)
        .map_err(map_db_error)?
        .ok_or_else(|| AppError(StatusCode::NOT_FOUND, "Poll not found.".to_string()))?;

    let unused_tokens = db::get_unused_tokens(&pool, &poll_id).map_err(map_db_error)?;

    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("http");

    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:3000");

    let markup = templates::poll_management(&poll, &unused_tokens, host, scheme);
    Ok(Html(
        templates::layout("Manage Poll | Votex", markup, true).into_string(),
    ))
}

// 4. Download Tokens as JSON file
pub async fn download_tokens_handler(
    State(pool): State<DbPool>,
    Path(poll_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let poll = db::get_poll(&pool, &poll_id)
        .map_err(map_db_error)?
        .ok_or_else(|| AppError(StatusCode::NOT_FOUND, "Poll not found.".to_string()))?;

    let unused_tokens = db::get_unused_tokens(&pool, &poll_id).map_err(map_db_error)?;

    let host = headers
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost:3000");

    let mut links = Vec::new();
    for token in unused_tokens {
        links.push(format!(
            "http://{}/vote?poll_id={}&token={}",
            host, poll_id, token
        ));
    }

    let line1 = serde_json::json!({ "subject": poll.title }).to_string();
    let line2 = serde_json::json!({ "links": links }).to_string();
    let body = format!("{}\n{}\n", line1, line2);

    let filename = format!(
        "poll_links_{}.json",
        poll.title.to_lowercase().replace(' ', "_")
    );

    let mut response = Response::new(axum::body::Body::from(body));
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static("application/json; charset=utf-8"),
    );
    if let Ok(value) =
        axum::http::HeaderValue::from_str(&format!("attachment; filename=\"{}\"", filename))
    {
        response
            .headers_mut()
            .insert(axum::http::header::CONTENT_DISPOSITION, value);
    }

    Ok(response)
}

// 5. Close Poll Early Action
pub async fn close_poll_handler(
    State(pool): State<DbPool>,
    Path(poll_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    db::close_poll(&pool, &poll_id).map_err(map_db_error)?;

    let headers = [("Location", format!("/poll/{}", poll_id))];
    Ok((StatusCode::SEE_OTHER, headers))
}

// 6. Delete Poll Action
pub async fn delete_poll_handler(
    State(pool): State<DbPool>,
    Path(poll_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    db::delete_poll(&pool, &poll_id).map_err(map_db_error)?;

    let headers = [("Location", "/".to_string())];
    Ok((StatusCode::SEE_OTHER, headers))
}

// 7. Voting GET Form
pub async fn voting_get_handler(
    cookie_jar: CookieJar,
    State(pool): State<DbPool>,
    Query(query): Query<TokenQuery>,
) -> Result<impl IntoResponse, AppError> {
    let logged_in = is_logged_in(&cookie_jar);
    let token = match query.token {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => {
            let markup = templates::enter_token_page(None, query.poll_id.as_deref());
            return Ok(Html(
                templates::layout("Enter Token | Votex", markup, logged_in).into_string(),
            ));
        }
    };

    // Verify token
    let poll_id = match db::verify_token(&pool, &token).map_err(map_db_error)? {
        Some(id) => id,
        None => {
            let markup = templates::enter_token_page(
                Some("Invalid, used, or expired token."),
                query.poll_id.as_deref(),
            );
            return Ok(Html(
                templates::layout("Enter Token | Votex", markup, logged_in).into_string(),
            ));
        }
    };

    let poll = db::get_poll(&pool, &poll_id)
        .map_err(map_db_error)?
        .ok_or_else(|| {
            AppError(
                StatusCode::NOT_FOUND,
                "Poll associated with token not found.".to_string(),
            )
        })?;

    if poll.status != "active" {
        let markup =
            templates::enter_token_page(Some("This poll has been closed."), Some(&poll_id));
        return Ok(Html(
            templates::layout("Enter Token | Votex", markup, logged_in).into_string(),
        ));
    }

    let choices = db::get_poll_choices(&pool, &poll_id).map_err(map_db_error)?;

    let markup = templates::voting_page(&poll, &choices, &token, None);
    Ok(Html(
        templates::layout("Cast Vote | Votex", markup, logged_in).into_string(),
    ))
}

// 8. Voting POST Action (Cast vote and delete token)
pub async fn voting_post_handler(
    cookie_jar: CookieJar,
    State(pool): State<DbPool>,
    Form(payload): Form<VoteForm>,
) -> Result<impl IntoResponse, AppError> {
    let logged_in = is_logged_in(&cookie_jar);
    // Determine the poll ID from token BEFORE casting, in case we need to re-render error
    let poll_id_res = db::verify_token(&pool, &payload.token).map_err(map_db_error)?;

    match db::cast_vote(&pool, &payload.token, &payload.choice_id) {
        Ok(_) => {
            // Vote succeeded! Renders the success page
            if let Some(poll_id) = poll_id_res {
                let markup = templates::vote_success_page(&poll_id);
                Ok(Html(
                    templates::layout("Vote Cast | Votex", markup, logged_in).into_string(),
                ))
            } else {
                Err(AppError(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Failed to resolve poll ID.".to_string(),
                ))
            }
        }
        Err(VoteError::InvalidToken) => {
            let markup = templates::enter_token_page(
                Some("This token has already been consumed or is invalid."),
                payload.poll_id.as_deref(),
            );
            Ok(Html(
                templates::layout("Enter Token | Votex", markup, logged_in).into_string(),
            ))
        }
        Err(VoteError::PollClosed) => {
            let markup = templates::enter_token_page(
                Some("This poll is closed."),
                payload.poll_id.as_deref(),
            );
            Ok(Html(
                templates::layout("Enter Token | Votex", markup, logged_in).into_string(),
            ))
        }
        Err(VoteError::DatabaseError(e)) => Err(AppError(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to record vote: {}", e),
        )),
    }
}

// 9. Results Page (With HTMX conditional rendering)
pub async fn poll_results_handler(
    cookie_jar: CookieJar,
    State(pool): State<DbPool>,
    Path(poll_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let poll = db::get_poll(&pool, &poll_id)
        .map_err(map_db_error)?
        .ok_or_else(|| AppError(StatusCode::NOT_FOUND, "Poll not found.".to_string()))?;

    let choices = db::get_poll_choices(&pool, &poll_id).map_err(map_db_error)?;
    let unused_count = db::get_unused_tokens_count(&pool, &poll_id).map_err(map_db_error)?;

    // Check if HTMX is fetching this content (has HX-Request header)
    let is_htmx = headers.contains_key("hx-request");

    let total_voters = poll.total_voters;
    let votes_cast = total_voters - unused_count;

    // Delayed Reveal Logic:
    // If poll is active and there are still unused tokens, show wait/progress page.
    // If poll is closed OR there are no unused tokens (everyone voted), show revealed results.
    let is_waiting = poll.status == "active" && unused_count > 0;

    let content_markup = if is_waiting {
        templates::results_waiting_page(&poll, votes_cast, total_voters)
    } else {
        templates::results_revealed_page(&poll, &choices)
    };

    if is_htmx {
        // HTMX request: return raw markup without layout for clean swap
        Ok(Html(content_markup.into_string()))
    } else {
        // Standard request: return full page wrapper
        let title = if is_waiting {
            "Voting Progress | Votex"
        } else {
            "Results | Votex"
        };
        let logged_in = is_logged_in(&cookie_jar);
        Ok(Html(
            templates::layout(title, content_markup, logged_in).into_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Form;
    use axum::extract::{Path, State};
    use axum::http::HeaderMap;
    use r2d2::Pool;
    use r2d2_sqlite::SqliteConnectionManager;

    fn setup_test_db() -> DbPool {
        let manager = SqliteConnectionManager::memory();
        let pool = Pool::new(manager).expect("Failed to create in-memory pool");
        db::init_db(&pool).expect("Failed to initialize database");
        pool
    }

    #[tokio::test]
    async fn test_admin_dashboard_handler() {
        let pool = setup_test_db();
        let res = admin_dashboard_handler(State(pool)).await;
        assert!(res.is_ok());
        if let Ok(r) = res {
            let response = r.into_response();
            assert_eq!(response.status(), StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn test_create_poll_handler_validation() {
        let pool = setup_test_db();

        // 1. Failure with too few choices
        let form = CreatePollForm {
            title: "Test Poll".to_string(),
            description: "Some description".to_string(),
            total_voters: 5,
            choices: "Choice A".to_string(), // Only 1 choice
        };
        let res = create_poll_handler(State(pool.clone()), Form(form)).await;
        assert!(res.is_err());
        if let Err(err) = res {
            assert_eq!(err.0, StatusCode::BAD_REQUEST);
            assert!(err.1.contains("at least 2 choices"));
        }

        // 2. Failure with invalid voter count
        let form = CreatePollForm {
            title: "Test Poll".to_string(),
            description: "Some description".to_string(),
            total_voters: 0, // Invalid count
            choices: "Choice A\nChoice B".to_string(),
        };
        let res = create_poll_handler(State(pool.clone()), Form(form)).await;
        assert!(res.is_err());
        if let Err(err) = res {
            assert_eq!(err.0, StatusCode::BAD_REQUEST);
            assert!(err.1.contains("must be at least 1"));
        }

        // 3. Success
        let form = CreatePollForm {
            title: "Successful Poll".to_string(),
            description: "Some description".to_string(),
            total_voters: 2,
            choices: "Choice A\nChoice B".to_string(),
        };
        let res = create_poll_handler(State(pool.clone()), Form(form)).await;
        assert!(res.is_ok());
        if let Ok(r) = res {
            let response = r.into_response();
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            let loc = response
                .headers()
                .get("Location")
                .unwrap()
                .to_str()
                .unwrap();
            assert!(loc.starts_with("/poll/"));
        }
    }

    #[tokio::test]
    async fn test_poll_management_and_download_handlers() {
        let pool = setup_test_db();

        // Setup a poll
        let choices = vec!["A".to_string(), "B".to_string()];
        let (poll_id, _) = db::create_poll(&pool, "Poll X", "Desc X", 3, choices).unwrap();

        // 1. Poll Management Handler (Success)
        let mut headers = HeaderMap::new();
        headers.insert("host", "localhost:3000".parse().unwrap());
        let res =
            poll_management_handler(State(pool.clone()), Path(poll_id.clone()), headers.clone())
                .await;
        assert!(res.is_ok());
        if let Ok(r) = res {
            let response = r.into_response();
            assert_eq!(response.status(), StatusCode::OK);
        }

        // 2. Poll Management Handler (Not found)
        let res_missing = poll_management_handler(
            State(pool.clone()),
            Path("invalid-id".to_string()),
            headers.clone(),
        )
        .await;
        assert!(res_missing.is_err());
        if let Err(err) = res_missing {
            assert_eq!(err.0, StatusCode::NOT_FOUND);
        }

        // 3. Download Tokens Handler
        let res_download =
            download_tokens_handler(State(pool.clone()), Path(poll_id.clone()), headers).await;
        assert!(res_download.is_ok());
        if let Ok(r) = res_download {
            let response_download = r.into_response();
            assert_eq!(response_download.status(), StatusCode::OK);
            assert_eq!(
                response_download.headers().get("content-type").unwrap(),
                "application/json; charset=utf-8"
            );
            assert!(
                response_download
                    .headers()
                    .get("content-disposition")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .contains("poll_links_poll_x.json")
            );

            // Verify body content
            let body_bytes = axum::body::to_bytes(response_download.into_body(), 1024 * 1024)
                .await
                .unwrap();
            let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
            let lines: Vec<&str> = body_str.trim().lines().collect();
            assert_eq!(lines.len(), 2);
            assert!(lines[0].contains("\"subject\":\"Poll X\""));
            assert!(lines[1].contains("\"links\":["));
        }
    }

    #[tokio::test]
    async fn test_voting_flow_handlers() {
        let pool = setup_test_db();

        // Setup a poll
        let choices = vec!["A".to_string(), "B".to_string()];
        let (poll_id, tokens) = db::create_poll(&pool, "Vote Poll", "", 2, choices).unwrap();
        let token = &tokens[0];

        // 1. Voting Get Page with no token (should display enter token page)
        let query = TokenQuery {
            token: None,
            poll_id: None,
        };
        let res = voting_get_handler(CookieJar::new(), State(pool.clone()), Query(query)).await;
        assert!(res.is_ok());

        // 2. Voting Get Page with invalid token
        let query = TokenQuery {
            token: Some("invalid-token".to_string()),
            poll_id: None,
        };
        let res = voting_get_handler(CookieJar::new(), State(pool.clone()), Query(query)).await;
        assert!(res.is_ok()); // Still OK because it renders the enter token page with an error message

        // 3. Voting Get Page with valid token
        let query = TokenQuery {
            token: Some(token.clone()),
            poll_id: None,
        };
        let res = voting_get_handler(CookieJar::new(), State(pool.clone()), Query(query)).await;
        assert!(res.is_ok());

        // Get choices to vote on
        let poll_choices = db::get_poll_choices(&pool, &poll_id).unwrap();
        let choice_id = &poll_choices[0].id;

        // 4. Cast Vote
        let vote_form = VoteForm {
            token: token.clone(),
            choice_id: choice_id.clone(),
            poll_id: None,
        };
        let res_vote =
            voting_post_handler(CookieJar::new(), State(pool.clone()), Form(vote_form)).await;
        assert!(res_vote.is_ok());
        if let Ok(r) = res_vote {
            let response_vote = r.into_response();
            assert_eq!(response_vote.status(), StatusCode::OK);
        }

        // 5. Cast Vote with already used token (should fail/show enter token page)
        let vote_form_dup = VoteForm {
            token: token.clone(),
            choice_id: choice_id.clone(),
            poll_id: None,
        };
        let res_vote_dup =
            voting_post_handler(CookieJar::new(), State(pool.clone()), Form(vote_form_dup)).await;
        assert!(res_vote_dup.is_ok()); // Re-renders the enter token page with error message (so HTTP status is OK)
        if let Ok(r) = res_vote_dup {
            let response_vote_dup = r.into_response();
            assert_eq!(response_vote_dup.status(), StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn test_results_handler() {
        let pool = setup_test_db();

        // Setup a poll with 1 expected voter
        let choices = vec!["A".to_string(), "B".to_string()];
        let (poll_id, tokens) = db::create_poll(&pool, "Results Poll", "", 1, choices).unwrap();
        let token = &tokens[0];

        // 1. Get results while poll is waiting (voters_cast = 0 / 1)
        let mut headers = HeaderMap::new();
        let res = poll_results_handler(
            CookieJar::new(),
            State(pool.clone()),
            Path(poll_id.clone()),
            headers.clone(),
        )
        .await;
        assert!(res.is_ok());

        // 2. Cast vote to finalize poll
        let poll_choices = db::get_poll_choices(&pool, &poll_id).unwrap();
        db::cast_vote(&pool, token, &poll_choices[0].id).unwrap();

        // 3. Get results after poll is completed (reveal results)
        let res_revealed = poll_results_handler(
            CookieJar::new(),
            State(pool.clone()),
            Path(poll_id.clone()),
            headers.clone(),
        )
        .await;
        assert!(res_revealed.is_ok());

        // 4. Get results using HTMX request (HX-Request header present)
        headers.insert("hx-request", "true".parse().unwrap());
        let res_htmx = poll_results_handler(
            CookieJar::new(),
            State(pool.clone()),
            Path(poll_id.clone()),
            headers,
        )
        .await;
        assert!(res_htmx.is_ok());
    }

    #[tokio::test]
    async fn test_login_flow() {
        let jar = CookieJar::new();

        // 1. GET /login with no session cookie (should display login page)
        let res_get = login_get_handler(jar.clone()).await.into_response();
        assert_eq!(res_get.status(), StatusCode::OK);

        // 2. GET /login with a valid session cookie (should redirect to dashboard)
        use axum::extract::FromRequestParts;
        let request = axum::http::Request::builder()
            .header("cookie", format!("{}={}", SESSION_NAME, SESSION_KEY))
            .body(axum::body::Body::empty())
            .unwrap();
        let (mut parts, _) = request.into_parts();
        let jar_with_session = CookieJar::from_request_parts(&mut parts, &())
            .await
            .unwrap();
        let res_get_auth = login_get_handler(jar_with_session.clone())
            .await
            .into_response();
        assert_eq!(res_get_auth.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            res_get_auth
                .headers()
                .get("Location")
                .unwrap()
                .to_str()
                .unwrap(),
            "/"
        );

        // 3. POST /login with incorrect credentials
        let form_bad = Form(LoginForm {
            username: "admin".to_string(),
            password: "wrong-password".to_string(),
        });
        let res_post_bad = login_post_handler(jar.clone(), form_bad)
            .await
            .unwrap()
            .into_response();
        assert_eq!(res_post_bad.status(), StatusCode::OK);

        // 4. POST /login with correct credentials
        let form_good = Form(LoginForm {
            username: "admin".to_string(),
            password: "admin".to_string(),
        });
        let res_post_good = login_post_handler(jar.clone(), form_good)
            .await
            .unwrap()
            .into_response();
        assert_eq!(res_post_good.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            res_post_good
                .headers()
                .get("Location")
                .unwrap()
                .to_str()
                .unwrap(),
            "/"
        );

        let cookies: Vec<_> = res_post_good
            .headers()
            .get_all("set-cookie")
            .iter()
            .collect();
        assert!(!cookies.is_empty());
        let cookie_str = cookies[0].to_str().unwrap();
        assert!(cookie_str.contains("votex-admin=019e6ecd-4b76-7125-8778-68acf1b538a3"));
        assert!(cookie_str.contains("HttpOnly"));
        assert!(cookie_str.contains("SameSite=Strict"));
        assert!(cookie_str.contains("Secure"));

        // 5. GET /logout should clear the cookie and redirect to /login
        let res_logout = logout_handler(jar_with_session).await.into_response();
        assert_eq!(res_logout.status(), StatusCode::SEE_OTHER);
        assert_eq!(
            res_logout
                .headers()
                .get("Location")
                .unwrap()
                .to_str()
                .unwrap(),
            "/login"
        );

        let logout_cookies: Vec<_> = res_logout.headers().get_all("set-cookie").iter().collect();
        assert!(!logout_cookies.is_empty());
    }
}

use std::{collections::HashSet, path::Path};

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use kerst_backend::{AppState, open_memory_database, routes};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tower::ServiceExt;

struct TestApp {
    router: Router,
    db: SqlitePool,
}

struct Reply {
    status: StatusCode,
    bytes: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap()
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    #[track_caller]
    fn ok(self) -> Self {
        assert!(self.status.is_success(), "{} {}", self.status, self.text());
        self
    }

    #[track_caller]
    fn fails(self, status: StatusCode, code: &str) {
        assert_eq!(
            (self.status, self.text()),
            (status, json!({ "error": code }).to_string())
        );
    }
}

impl TestApp {
    async fn new() -> Self {
        let db = open_memory_database().await.unwrap();
        let state = AppState::new(db.clone(), "kerst".into(), Some("baas".into()));
        Self {
            router: routes::app(state, Path::new("does-not-exist")),
            db,
        }
    }

    async fn call(&self, method: Method, path: &str, token: &str, body: Value) -> Reply {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api{path}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        self.send(request).await
    }

    async fn send(&self, request: Request<Body>) -> Reply {
        let response = self.router.clone().oneshot(request).await.unwrap();
        Reply {
            status: response.status(),
            bytes: response
                .into_body()
                .collect()
                .await
                .unwrap()
                .to_bytes()
                .to_vec(),
        }
    }

    async fn get(&self, path: &str, token: &str) -> Reply {
        self.call(Method::GET, path, token, Value::Null).await
    }

    async fn post(&self, path: &str, token: &str, body: Value) -> Reply {
        self.call(Method::POST, path, token, body).await
    }

    async fn patch(&self, path: &str, token: &str, body: Value) -> Reply {
        self.call(Method::PATCH, path, token, body).await
    }

    async fn put(&self, path: &str, token: &str, body: Value) -> Reply {
        self.call(Method::PUT, path, token, body).await
    }

    async fn delete(&self, path: &str, token: &str) -> Reply {
        self.call(Method::DELETE, path, token, Value::Null).await
    }

    async fn delete_seen(&self, path: &str, token: &str, seen: Value) -> Reply {
        self.call(Method::DELETE, path, token, seen).await
    }

    async fn view(&self, token: &str) -> Value {
        self.get("/game", token).await.ok().json()
    }

    async fn add_mission(&self, token: &str, text: &str, target: Option<i64>) {
        self.post(
            "/missions",
            token,
            json!({ "text": text, "targetId": target }),
        )
        .await
        .ok();
    }
}

/// Anna organises, Bram moderates, Cees and Daan only play.
struct Game {
    app: TestApp,
    anna: String,
    bram: String,
}

impl Game {
    async fn new() -> Self {
        let app = TestApp::new().await;
        let body = json!({ "name": "Kerst 2026", "organiserName": "Anna", "password": "kerst" });
        let created = app.post("/games", "", body).await.ok().json();
        let anna = created["token"].as_str().unwrap().to_owned();
        for (name, is_moderator) in [("Bram", true), ("Cees", false), ("Daan", false)] {
            app.post(
                "/players",
                &anna,
                json!({ "name": name, "isModerator": is_moderator }),
            )
            .await
            .ok();
        }
        let bram = player(&app.view(&anna).await, "Bram")["token"]
            .as_str()
            .unwrap()
            .to_owned();
        Self { app, anna, bram }
    }

    async fn id(&self, name: &str) -> i64 {
        player(&self.app.view(&self.anna).await, name)["id"]
            .as_i64()
            .unwrap()
    }

    /// Enough missions to start: one personal per moderator, two general.
    async fn fill(&self) {
        let (anna, bram) = (self.id("Anna").await, self.id("Bram").await);
        self.app
            .add_mission(&self.bram, "GEHEIM-ANNA", Some(anna))
            .await;
        self.app
            .add_mission(&self.anna, "GEHEIM-BRAM", Some(bram))
            .await;
        self.app.add_mission(&self.anna, "ALGEMEEN-1", None).await;
        self.app.add_mission(&self.bram, "ALGEMEEN-2", None).await;
    }

    async fn start(&self) {
        self.app
            .post("/game/start", &self.bram, Value::Null)
            .await
            .ok();
    }

    /// Code currently in play against `target`, read straight from the database.
    async fn code_against(&self, target: &str) -> String {
        sqlx::query_scalar(
            "SELECT m.code FROM assignments a JOIN missions m ON m.id = a.mission_id
             JOIN players p ON p.id = a.target_id WHERE p.name = ?",
        )
        .bind(target)
        .fetch_one(&self.app.db)
        .await
        .unwrap()
    }

    async fn text_of(&self, code: &str) -> String {
        sqlx::query_scalar("SELECT text FROM missions WHERE code = ?")
            .bind(code)
            .fetch_one(&self.app.db)
            .await
            .unwrap()
    }
}

fn player<'a>(view: &'a Value, name: &str) -> &'a Value {
    view["players"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == name)
        .unwrap()
}

#[tokio::test]
async fn creating_a_game_needs_the_password_and_is_rate_limited() {
    let app = TestApp::new().await;
    let body = |password| json!({ "name": "Kerst", "organiserName": "Anna", "password": password });
    app.post("/games", "", body("kerst")).await.ok();
    for _ in 0..10 {
        app.post("/games", "", body("fout"))
            .await
            .fails(StatusCode::FORBIDDEN, "wrong_password");
    }
    app.post("/games", "", body("kerst"))
        .await
        .fails(StatusCode::TOO_MANY_REQUESTS, "too_many_attempts");
}

#[tokio::test]
async fn moderators_only_learn_the_number_of_missions_about_themselves() {
    let game = Game::new().await;
    game.fill().await;

    let for_anna = game.app.get("/game", &game.anna).await.ok();
    assert!(!for_anna.text().contains("GEHEIM-ANNA"));
    assert!(for_anna.text().contains("GEHEIM-BRAM"));
    assert_eq!(for_anna.json()["hiddenAboutMe"], 1);
    assert_eq!(for_anna.json()["missions"].as_array().unwrap().len(), 3);

    let for_bram = game.app.get("/game", &game.bram).await.ok();
    assert!(!for_bram.text().contains("GEHEIM-BRAM"));
    assert!(for_bram.text().contains("GEHEIM-ANNA"));
}

#[tokio::test]
async fn a_hidden_mission_behaves_like_a_missing_one() {
    let game = Game::new().await;
    game.fill().await;
    let hidden: i64 = sqlx::query_scalar("SELECT id FROM missions WHERE text = 'GEHEIM-ANNA'")
        .fetch_one(&game.app.db)
        .await
        .unwrap();
    for id in [hidden, 9999] {
        let path = format!("/missions/{id}");
        // Even someone who guesses the text learns nothing.
        let seen = json!({ "text": "GEHEIM-ANNA", "targetId": game.id("Anna").await });
        let body = json!({ "text": "x", "targetId": null, "seen": seen.clone() });
        game.app
            .patch(&path, &game.anna, body)
            .await
            .fails(StatusCode::NOT_FOUND, "not_found");
        game.app
            .delete_seen(&path, &game.anna, seen)
            .await
            .fails(StatusCode::NOT_FOUND, "not_found");
    }
    // Other moderators can correct and remove it.
    let path = format!("/missions/{hidden}");
    let anna = game.id("Anna").await;
    let seen = json!({ "text": "GEHEIM-ANNA", "targetId": anna });
    let body = json!({ "text": "beter", "targetId": anna, "seen": seen });
    game.app.patch(&path, &game.bram, body).await.ok();
    let seen = json!({ "text": "beter", "targetId": anna });
    game.app.delete_seen(&path, &game.bram, seen).await.ok();
}

#[tokio::test]
async fn a_mission_cannot_become_a_secret_its_target_already_saw() {
    let game = Game::new().await;
    let anna = game.id("Anna").await;
    game.app
        .post(
            "/missions",
            &game.anna,
            json!({ "text": "x", "targetId": anna }),
        )
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "mission_about_self");

    game.app.add_mission(&game.anna, "algemeen", None).await;
    let id = game.app.view(&game.bram).await["missions"][0]["id"].clone();
    let path = format!("/missions/{id}");
    let edit = |target: i64| {
        let seen = json!({ "text": "algemeen", "targetId": null });
        json!({ "text": "x", "targetId": target, "seen": seen })
    };
    game.app
        .patch(&path, &game.bram, edit(anna))
        .await
        .fails(StatusCode::CONFLICT, "moderator_saw_mission");
    let cees = game.id("Cees").await;
    game.app.patch(&path, &game.bram, edit(cees)).await.ok();
}

#[tokio::test]
async fn an_edit_or_removal_never_discards_a_newer_version() {
    let game = Game::new().await;
    let cees = game.id("Cees").await;
    game.app.add_mission(&game.anna, "eerst", None).await;
    let id = game.app.view(&game.anna).await["missions"][0]["id"].clone();
    let path = format!("/missions/{id}");
    let edit = |text: &str, target: Option<i64>, seen: Value| json!({ "text": text, "targetId": target, "seen": seen });
    let first = json!({ "text": "eerst", "targetId": null });

    // Bram only changes the target; Anna still has the old version open.
    let body = edit("eerst", Some(cees), first.clone());
    game.app.patch(&path, &game.bram, body).await.ok();
    game.app
        .patch(&path, &game.anna, edit("nieuw", None, first.clone()))
        .await
        .fails(StatusCode::CONFLICT, "mission_changed");
    game.app
        .delete_seen(&path, &game.anna, first)
        .await
        .fails(StatusCode::CONFLICT, "mission_changed");
    let mission = game.app.view(&game.anna).await["missions"][0].clone();
    assert_eq!(mission["text"], "eerst");
    assert_eq!(mission["targetId"], cees);

    let seen = json!({ "text": "eerst", "targetId": cees });
    let body = edit("nieuw", None, seen);
    game.app.patch(&path, &game.anna, body).await.ok();
    let seen = json!({ "text": "nieuw", "targetId": null });
    game.app.delete_seen(&path, &game.anna, seen).await.ok();
}

#[tokio::test]
async fn oversized_requests_are_refused() {
    let app = TestApp::new().await;
    let reply = app
        .post("/games", "", json!({ "name": "x".repeat(70_000) }))
        .await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn moderators_manage_ordinary_players() {
    let game = Game::new().await;
    let named = |name: &str| json!({ "name": name });
    let path = async |name: &str| format!("/players/{}", game.id(name).await);

    game.app
        .post("/players", &game.bram, named("Eva"))
        .await
        .ok();
    let cees = path("Cees").await;
    game.app.patch(&cees, &game.bram, named("Kees")).await.ok();
    let daan = path("Daan").await;
    game.app.delete(&daan, &game.bram).await.ok();
    let view = game.app.view(&game.anna).await;
    assert_eq!(names(&view["players"]), ["Anna", "Bram", "Eva", "Kees"]);

    // Not other moderators, nor themselves.
    game.app
        .post(
            "/players",
            &game.anna,
            json!({ "name": "Fien", "isModerator": true }),
        )
        .await
        .ok();
    for name in ["Anna", "Bram", "Fien"] {
        let path = path(name).await;
        for reply in [
            game.app.patch(&path, &game.bram, named("Gijs")).await,
            game.app.delete(&path, &game.bram).await,
        ] {
            reply.fails(StatusCode::FORBIDDEN, "organiser_only");
        }
    }

    game.app
        .post("/players", &game.anna, named("kees"))
        .await
        .fails(StatusCode::CONFLICT, "name_taken");
    let anna = path("Anna").await;
    game.app
        .delete(&anna, &game.anna)
        .await
        .fails(StatusCode::CONFLICT, "organiser_is_fixed");
}

#[tokio::test]
async fn only_the_organiser_gives_the_role_and_sees_links() {
    let game = Game::new().await;
    // Also not to a player Bram added.
    game.app
        .post("/players", &game.bram, json!({ "name": "Eva" }))
        .await
        .ok();
    let before = game.app.view(&game.anna).await;
    game.app
        .post(
            "/players",
            &game.bram,
            json!({ "name": "Fien", "isModerator": true }),
        )
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
    for name in ["Anna", "Bram", "Cees", "Eva"] {
        let path = format!("/players/{}", game.id(name).await);
        for is_moderator in [true, false] {
            // An allowed change along with it doesn't go through either.
            let body = json!({ "name": "Gijs", "isModerator": is_moderator });
            game.app
                .patch(&path, &game.bram, body)
                .await
                .fails(StatusCode::FORBIDDEN, "organiser_only");
        }
    }
    assert_eq!(game.app.view(&game.anna).await, before);

    let eva = format!("/players/{}", game.id("Eva").await);
    game.app
        .patch(&eva, &game.anna, json!({ "isModerator": true }))
        .await
        .ok();
    let for_anna = game.app.view(&game.anna).await;
    assert!(player(&for_anna, "Eva")["token"].is_string());
    let for_bram = game.app.view(&game.bram).await;
    for p in for_bram["players"].as_array().unwrap() {
        assert!(p.get("token").is_none());
    }
}

#[tokio::test]
async fn moderators_cannot_change_players_after_the_start() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    let cees = format!("/players/{}", game.id("Cees").await);
    let eva = json!({ "name": "Eva" });
    for reply in [
        game.app.post("/players", &game.bram, eva.clone()).await,
        game.app
            .post("/players/import", &game.bram, json!({ "names": ["Eva"] }))
            .await,
        game.app.patch(&cees, &game.bram, eva).await,
        game.app.delete(&cees, &game.bram).await,
    ] {
        reply.fails(StatusCode::CONFLICT, "already_started");
    }
}

#[tokio::test]
async fn taking_the_role_revokes_the_link() {
    let game = Game::new().await;
    let path = format!("/players/{}", game.id("Bram").await);
    game.app
        .patch(&path, &game.anna, json!({ "isModerator": false }))
        .await
        .ok();
    game.app
        .get("/game", &game.bram)
        .await
        .fails(StatusCode::UNAUTHORIZED, "invalid_link");

    game.app
        .patch(&path, &game.anna, json!({ "isModerator": true }))
        .await
        .ok();
    let view = game.app.view(&game.anna).await;
    let new_token = player(&view, "Bram")["token"].as_str().unwrap().to_owned();
    assert_ne!(new_token, game.bram);
    game.app.get("/game", &new_token).await.ok();
}

#[tokio::test]
async fn games_are_separate() {
    let game = Game::new().await;
    game.fill().await;
    let body = json!({ "name": "Ander", "organiserName": "Eva", "password": "kerst" });
    let other = game.app.post("/games", "", body).await.ok().json();
    let eva = other["token"].as_str().unwrap();

    let cees = game.id("Cees").await;
    let mission = game.app.view(&game.anna).await["missions"][0]["id"].clone();
    for reply in [
        game.app.delete(&format!("/players/{cees}"), eva).await,
        game.app
            .delete_seen(
                &format!("/missions/{mission}"),
                eva,
                json!({ "text": "x", "targetId": null }),
            )
            .await,
    ] {
        reply.fails(StatusCode::NOT_FOUND, "not_found");
    }
    game.app
        .post("/missions", eva, json!({ "text": "x", "targetId": cees }))
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "unknown_target");
    assert_eq!(
        game.app.view(eva).await["players"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn start_is_blocked_until_everything_is_ready() {
    let game = Game::new().await;
    let (anna, bram) = (game.id("Anna").await, game.id("Bram").await);
    let blocked = async || {
        game.app
            .post("/game/start", &game.anna, Value::Null)
            .await
            .fails(StatusCode::CONFLICT, "not_ready");
    };
    for text in ["een", "twee", "drie", "vier"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    blocked().await;
    game.app
        .add_mission(&game.anna, "over bram", Some(bram))
        .await;
    blocked().await;
    let readiness = game.app.view(&game.bram).await["readiness"].clone();
    assert_eq!(readiness["moderatorsWithoutMission"], json!([anna]));
    game.app
        .add_mission(&game.bram, "over anna", Some(anna))
        .await;
    assert_eq!(game.app.view(&game.bram).await["readiness"]["ready"], true);
    game.start().await;
    game.app
        .post("/game/start", &game.anna, Value::Null)
        .await
        .fails(StatusCode::CONFLICT, "already_started");
}

#[tokio::test]
async fn after_the_start_only_codes_by_name_are_visible_and_setup_is_locked() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;

    for token in [&game.anna, &game.bram] {
        let reply = game.app.get("/game", token).await.ok();
        assert!(!reply.text().contains("GEHEIM") && !reply.text().contains("ALGEMEEN"));
        assert!(!reply.text().to_lowercase().contains("target"));
        let view = reply.json();
        let codes = view["living"].as_array().unwrap();
        let names: Vec<_> = codes.iter().map(|c| c["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Anna", "Bram", "Cees", "Daan"]);
        let unique: HashSet<_> = codes
            .iter()
            .map(|c| c["codes"][0].as_str().unwrap())
            .collect();
        assert_eq!(unique.len(), 4);
    }

    let locked = |reply: Reply| reply.fails(StatusCode::CONFLICT, "already_started");
    locked(
        game.app
            .post("/missions", &game.anna, json!({ "text": "x" }))
            .await,
    );
    locked(
        game.app
            .post("/players", &game.anna, json!({ "name": "Eva" }))
            .await,
    );
    let cees = format!("/players/{}", game.id("Cees").await);
    locked(game.app.delete(&cees, &game.anna).await);
}

#[tokio::test]
async fn swap_prefers_a_personal_spare_and_reveals_only_codes() {
    let game = Game::new().await;
    game.fill().await;
    let anna = game.id("Anna").await;
    game.app
        .add_mission(&game.bram, "GEHEIM-ANNA", Some(anna))
        .await;
    game.app.add_mission(&game.bram, "RESERVE", None).await;
    game.start().await;

    let first = game.code_against("Anna").await;
    let swap = async |code: &str| {
        game.app
            .post("/game/swap", &game.anna, json!({ "code": code }))
            .await
    };
    let reply = swap(&format!(" {} ", first.to_lowercase()))
        .await
        .ok()
        .json();
    let second = game.code_against("Anna").await;
    assert_eq!(reply, json!({ "oldCode": first, "newCode": second }));
    assert_eq!(game.text_of(&second).await, "GEHEIM-ANNA");

    // Asking again for the old card must not use up another spare.
    swap(&first)
        .await
        .fails(StatusCode::CONFLICT, "code_already_swapped");

    swap(&second).await.ok();
    let third = game.code_against("Anna").await;
    // Only a general mission is left; which one depends on the draw.
    assert!(["ALGEMEEN-1", "ALGEMEEN-2", "RESERVE"].contains(&&*game.text_of(&third).await));
    let view = game.app.view(&game.bram).await;
    assert_eq!(view["spareCount"], 0);
    let chain = json!([first, second, third]);
    assert!(
        view["living"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["codes"] == chain)
    );

    swap(&third)
        .await
        .fails(StatusCode::CONFLICT, "no_spare_left");
    swap("????")
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "unknown_code");
}

#[tokio::test]
async fn swap_does_not_hand_out_someone_elses_personal_spare() {
    let game = Game::new().await;
    game.fill().await;
    let bram = game.id("Bram").await;
    game.app
        .add_mission(&game.anna, "GEHEIM-BRAM", Some(bram))
        .await;
    game.start().await;
    let code = game.code_against("Cees").await;
    game.app
        .post("/game/swap", &game.anna, json!({ "code": code }))
        .await
        .fails(StatusCode::CONFLICT, "no_spare_left");
    let spare: String = sqlx::query_scalar("SELECT code FROM missions WHERE state = 'spare'")
        .fetch_one(&game.app.db)
        .await
        .unwrap();
    game.app
        .post("/game/swap", &game.anna, json!({ "code": spare }))
        .await
        .fails(StatusCode::CONFLICT, "code_not_in_play");
}

#[tokio::test]
async fn reopening_needs_the_organiser_and_the_game_name() {
    let game = Game::new().await;
    game.fill().await;
    game.app.add_mission(&game.anna, "RESERVE", None).await;
    game.start().await;
    let code = game.code_against("Cees").await;
    game.app
        .post("/game/swap", &game.anna, json!({ "code": code }))
        .await
        .ok();

    let reopen = async |token: &str, name: &str| {
        game.app
            .post("/game/reopen", token, json!({ "confirmName": name }))
            .await
    };
    reopen(&game.bram, "Kerst 2026")
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
    reopen(&game.anna, "Pasen")
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "wrong_confirmation");
    // Phones type curly quotes, which look the same.
    game.app
        .patch("/game", &game.anna, json!({ "name": "Oma's \"Kerst\"" }))
        .await
        .ok();
    reopen(&game.anna, "oma’s “kerst” ").await.ok();

    let view = game.app.view(&game.anna).await;
    assert_eq!(view["status"], "setup");
    assert_eq!(view["missions"].as_array().unwrap().len(), 4);
    let cees = format!("/players/{}", game.id("Cees").await);
    game.app.delete(&cees, &game.anna).await.ok();
    game.start().await;
}

#[tokio::test]
async fn the_pdf_is_available_to_moderators_after_the_start() {
    let game = Game::new().await;
    game.fill().await;
    game.app
        .get("/game/cards.pdf", &game.bram)
        .await
        .fails(StatusCode::CONFLICT, "not_started");
    game.start().await;
    let reply = game.app.get("/game/cards.pdf", &game.bram).await.ok();
    assert!(reply.bytes.starts_with(b"%PDF"));
    game.app
        .get("/game/cards.pdf", "fout")
        .await
        .fails(StatusCode::UNAUTHORIZED, "invalid_link");
}

/// The circle as (holder, target) names, starting with Anna. Straight from the
/// database, because the API never shows it.
async fn circle(game: &Game) -> Vec<String> {
    let pairs: Vec<(String, String)> = sqlx::query_as(
        "SELECT h.name, t.name FROM assignments a
         JOIN players h ON h.id = a.holder_id JOIN players t ON t.id = a.target_id",
    )
    .fetch_all(&game.app.db)
    .await
    .unwrap();
    let mut circle = vec!["Anna".to_owned()];
    while circle.len() < pairs.len() {
        let last = circle.last().unwrap();
        let next = pairs.iter().find(|(holder, _)| holder == last).unwrap();
        circle.push(next.1.clone());
    }
    circle
}

impl Game {
    async fn eliminate(&self, victim: &str, killer: Option<&str>) -> Reply {
        let victim_id = self.id(victim).await;
        let killer_id = match killer {
            Some(name) => Some(self.id(name).await),
            None => None,
        };
        let body = json!({ "victimId": victim_id, "killerId": killer_id });
        self.app.post("/game/eliminations", &self.bram, body).await
    }

    async fn undo(&self, victim: &str) -> Reply {
        let path = format!("/game/eliminations/{}", self.id(victim).await);
        self.app.delete(&path, &self.bram).await
    }

    async fn dashboard_token(&self) -> String {
        let token: String = sqlx::query_scalar("SELECT dashboard_token FROM games WHERE id = 1")
            .fetch_one(&self.app.db)
            .await
            .unwrap();
        token
    }

    async fn dashboard(&self) -> Value {
        let token = self.dashboard_token().await;
        self.app.get("/dashboard", &token).await.ok().json()
    }
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn eliminations_move_cards_along_the_circle_until_one_is_left() {
    let game = Game::new().await;
    game.fill().await;
    game.app
        .post("/game/eliminations", &game.anna, json!({ "victimId": 1 }))
        .await
        .fails(StatusCode::CONFLICT, "not_started");
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);
    let conflict = StatusCode::CONFLICT;
    let unknown = StatusCode::UNPROCESSABLE_ENTITY;

    // Only the hunter can kill: not the victim, nor anyone else.
    for wrong in [b, c, d] {
        game.eliminate(b, Some(wrong))
            .await
            .fails(conflict, "wrong_killer");
    }
    let body = json!({ "victimId": 9999, "killerId": null });
    game.app
        .post("/game/eliminations", &game.bram, body)
        .await
        .fails(unknown, "unknown_player");

    let card_c = game.code_against(c).await;
    game.eliminate(b, Some(a)).await.ok();
    game.eliminate(b, None).await.fails(conflict, "already_out");
    // d never held the card about c, and b can't come back for d.
    for (victim, killer) in [(c, d), (d, b)] {
        game.eliminate(victim, Some(killer))
            .await
            .fails(conflict, "wrong_killer");
    }

    // Player a now holds b's old card, about c.
    let view = game.app.view(&game.anna).await;
    let living = view["living"].as_array().unwrap();
    let holder = living.iter().find(|p| p["name"] == a).unwrap();
    assert_eq!(holder["codes"], json!([card_c]));
    assert_eq!(
        view["out"],
        json!([{ "id": game.id(b).await, "name": b, "killer": a }])
    );

    // c stops, so a hunts d; then a wins.
    game.eliminate(c, None).await.ok();
    game.eliminate(d, Some(a)).await.ok();
    let view = game.app.view(&game.anna).await;
    assert_eq!(names(&view["living"]), [a]);
    assert_eq!(names(&view["out"]), [d, c, b]);
    assert_eq!(view["out"][1]["killer"], Value::Null);
    game.eliminate(a, None)
        .await
        .fails(conflict, "game_finished");
}

#[tokio::test]
async fn a_kill_can_be_reported_after_its_killer_is_out() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);
    let card_d = game.code_against(d).await;

    // b killed c, and then a killed b, but a was the first to report.
    game.eliminate(b, Some(a)).await.ok();
    let before = game.app.view(&game.anna).await;
    game.eliminate(c, Some(b)).await.ok();

    // b keeps the kill, while a holds the card that came from c.
    let board = game.dashboard().await;
    let mut scores = [
        json!({ "name": a, "kills": 1, "out": false }),
        json!({ "name": b, "kills": 1, "out": true }),
    ];
    scores.sort_by_key(|s| s["name"].as_str().unwrap().to_owned());
    assert_eq!(board["leaderboard"], json!(scores));
    let view = game.app.view(&game.anna).await;
    let living = view["living"].as_array().unwrap();
    let holder = living.iter().find(|p| p["name"] == a).unwrap();
    assert_eq!(holder["codes"], json!([card_d]));

    game.undo(c).await.ok();
    assert_eq!(game.app.view(&game.anna).await, before);
}

#[tokio::test]
async fn only_the_latest_elimination_can_be_undone() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    let before = game.app.view(&game.anna).await;
    let order = circle(&game).await;
    game.eliminate(&order[1], Some(&order[0])).await.ok();
    game.eliminate(&order[2], Some(&order[0])).await.ok();

    game.undo(&order[1])
        .await
        .fails(StatusCode::CONFLICT, "not_latest");
    game.undo(&order[3])
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    game.undo(&order[2]).await.ok();
    game.undo(&order[1]).await.ok();
    assert_eq!(game.app.view(&game.anna).await, before);
}

#[tokio::test]
async fn a_card_about_someone_who_is_out_cannot_be_swapped() {
    let game = Game::new().await;
    game.fill().await;
    game.app.add_mission(&game.anna, "RESERVE", None).await;
    game.start().await;
    let order = circle(&game).await;
    let finished = game.code_against(&order[1]).await;
    game.eliminate(&order[1], Some(&order[0])).await.ok();
    game.app
        .post("/game/swap", &game.anna, json!({ "code": finished }))
        .await
        .fails(StatusCode::CONFLICT, "card_finished");

    // The inherited card can be, and the new code shows up at its new holder.
    let old = game.code_against(&order[2]).await;
    let reply = game
        .app
        .post("/game/swap", &game.anna, json!({ "code": old }))
        .await
        .ok()
        .json();
    let view = game.app.view(&game.anna).await;
    let living = view["living"].as_array().unwrap();
    let holder = living.iter().find(|p| p["name"] == order[0]).unwrap();
    assert_eq!(holder["codes"], json!([old, reply["newCode"]]));
}

#[tokio::test]
async fn reopening_clears_the_eliminations() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    let order = circle(&game).await;
    game.eliminate(&order[1], Some(&order[0])).await.ok();
    game.app
        .post(
            "/game/reopen",
            &game.anna,
            json!({ "confirmName": "Kerst 2026" }),
        )
        .await
        .ok();
    let cees = format!("/players/{}", game.id("Cees").await);
    game.app.delete(&cees, &game.anna).await.ok();
    game.start().await;
    let view = game.app.view(&game.anna).await;
    assert_eq!(view["out"], json!([]));
    assert_eq!(names(&view["living"]), ["Anna", "Bram", "Daan"]);
}

#[tokio::test]
async fn the_dashboard_shows_names_and_kills_and_nothing_else() {
    let game = Game::new().await;
    game.fill().await;
    // Before the start: who signed up, by name rather than by when.
    game.app
        .post("/players", &game.anna, json!({ "name": "anton" }))
        .await
        .ok();
    assert_eq!(
        game.dashboard().await,
        json!({
            "name": "Kerst 2026", "started": false,
            "living": ["Anna", "anton", "Bram", "Cees", "Daan"],
            "out": [], "leaderboard": [], "winners": [], "recap": null,
            "soulmatesEnded": false
        })
    );
    let anton = format!("/players/{}", game.id("anton").await);
    game.app.delete(&anton, &game.anna).await.ok();
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);

    // c kills d, b stops, a kills c: a and c both have 1, but c is out.
    game.eliminate(d, Some(c)).await.ok();
    let mut expected_living = [a, b, c];
    expected_living.sort();
    assert_eq!(game.dashboard().await["living"], json!(expected_living));
    game.eliminate(b, None).await.ok();
    let running = game.dashboard().await;
    assert_eq!(running["winners"], json!([]));
    assert_eq!(running["recap"], Value::Null);
    let mut missions = vec![];
    for name in [a, b, c, d] {
        missions.push(game.text_of(&game.code_against(name).await).await);
    }
    for mission in &missions {
        assert!(!running.to_string().contains(mission));
    }
    game.eliminate(c, Some(a)).await.ok();

    // Compared as a whole, so any extra field would fail here.
    let mut tied = [(a, false), (c, true)];
    tied.sort();
    assert_eq!(
        game.dashboard().await,
        json!({
            "name": "Kerst 2026",
            "started": true,
            "living": [a],
            "out": [
                { "name": c, "killed": true },
                { "name": b, "killed": false },
                { "name": d, "killed": true },
            ],
            "leaderboard": tied.map(|(name, out)| json!({ "name": name, "kills": 1, "out": out })),
            "winners": [a],
            "recap": {
                "circle": [
                    { "name": a, "missions": [missions[0]] },
                    { "name": b, "missions": [missions[1]] },
                    { "name": c, "missions": [missions[2]] },
                    { "name": d, "missions": [missions[3]] },
                ],
                "steps": [
                    { "victim": 3, "killer": 2 },
                    { "victim": 1, "killer": null },
                    { "victim": 2, "killer": 0 },
                ],
            },
            "soulmatesEnded": false,
        })
    );

    // A wrong last report can still be undone, and hides everything again.
    game.undo(c).await.ok();
    assert_eq!(game.dashboard().await, running);
}

#[tokio::test]
async fn the_recap_replays_late_reports_and_remembers_swapped_missions() {
    let game = Game::new().await;
    game.fill().await;
    for text in ["RESERVE-1", "RESERVE-2"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);

    // The card about d is swapped twice.
    let mut expected = vec![];
    for _ in 0..2 {
        let code = game.code_against(d).await;
        expected.push(game.text_of(&code).await);
        game.app
            .post("/game/swap", &game.anna, json!({ "code": code }))
            .await
            .ok();
    }
    expected.push(game.text_of(&game.code_against(d).await).await);

    // b killed c before a killed b, but that is reported the other way around.
    game.eliminate(b, Some(a)).await.ok();
    game.eliminate(c, Some(b)).await.ok();
    game.eliminate(d, Some(a)).await.ok();
    let recap = game.dashboard().await["recap"].clone();
    assert_eq!(
        recap["steps"],
        json!([
            { "victim": 2, "killer": 1 },
            { "victim": 1, "killer": 0 },
            { "victim": 3, "killer": 0 },
        ])
    );
    assert_eq!(names(&recap["circle"]), [a, b, c, d]);
    assert_eq!(recap["circle"][3]["missions"], json!(expected));
    assert_eq!(recap["circle"][0]["missions"].as_array().unwrap().len(), 1);

    // The card about the winner stays as it was: the replay shows it.
    let code = game.code_against(a).await;
    game.app
        .post("/game/swap", &game.anna, json!({ "code": code }))
        .await
        .fails(StatusCode::CONFLICT, "game_finished");
}

#[tokio::test]
async fn when_time_is_up_the_most_kills_win() {
    let game = Game::new().await;
    let conflict = StatusCode::CONFLICT;
    let end = async || game.app.post("/game/end", &game.bram, Value::Null).await;
    end().await.fails(conflict, "not_started");
    game.fill().await;
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);

    end().await.fails(conflict, "nobody_scored");
    game.eliminate(b, None).await.ok();
    end().await.fails(conflict, "nobody_scored");
    game.eliminate(d, Some(c)).await.ok();
    let running = game.dashboard().await;
    let view = game.app.view(&game.anna).await;
    assert_eq!(view["ended"], false);
    assert_eq!(view["winners"], json!([]));

    end().await.ok();
    let board = game.dashboard().await;
    assert_eq!(board["winners"], json!([c]));
    assert_eq!(board["living"].as_array().unwrap().len(), 2);
    assert_eq!(board["recap"]["steps"].as_array().unwrap().len(), 2);
    let view = game.app.view(&game.anna).await;
    assert_eq!(view["ended"], true);
    assert_eq!(view["winners"], json!([c]));

    // Nothing changes any more, until a moderator continues the game.
    let code = game.code_against(a).await;
    let swap = json!({ "code": code });
    for reply in [
        end().await,
        game.eliminate(c, Some(a)).await,
        game.undo(d).await,
        game.app.post("/game/swap", &game.anna, swap).await,
    ] {
        reply.fails(conflict, "game_ended");
    }
    assert_eq!(game.dashboard().await, board);
    game.app.delete("/game/end", &game.anna).await.ok();
    assert_eq!(game.dashboard().await, running);

    // With one player left there is a winner already.
    game.eliminate(c, Some(a)).await.ok();
    end().await.fails(conflict, "game_finished");
    assert_eq!(game.dashboard().await["winners"], json!([a]));
}

#[tokio::test]
async fn only_players_who_are_still_in_can_win_when_time_is_up() {
    let game = Game::new().await;
    game.fill().await;
    game.app
        .post("/players", &game.anna, json!({ "name": "Eva" }))
        .await
        .ok();
    game.app.add_mission(&game.anna, "ALGEMEEN-3", None).await;
    game.start().await;
    let order = circle(&game).await;
    let [a, b, c, d, e] =
        [&order[0], &order[1], &order[2], &order[3], &order[4]].map(String::as_str);
    let end = async || game.app.post("/game/end", &game.anna, Value::Null).await;
    let resume = async || game.app.delete("/game/end", &game.anna).await.ok();

    // The only one who scored has stopped.
    game.eliminate(c, Some(b)).await.ok();
    game.eliminate(b, None).await.ok();
    end().await.fails(StatusCode::CONFLICT, "nobody_scored");
    game.undo(b).await.ok();

    // An equal score gives several winners.
    game.eliminate(e, Some(d)).await.ok();
    end().await.ok();
    let mut expected = [b, d];
    expected.sort();
    assert_eq!(game.dashboard().await["winners"], json!(expected));
    resume().await;
    game.undo(e).await.ok();

    // The highest score doesn't win when that player is out.
    game.eliminate(d, Some(b)).await.ok();
    game.eliminate(b, Some(a)).await.ok();
    end().await.ok();
    let board = game.dashboard().await;
    assert_eq!(board["leaderboard"][0]["name"], json!(b));
    assert_eq!(board["winners"], json!([a]));

    let admin = game.app.admin().await;
    let status = async || {
        let list = game.app.get("/admin/games", &admin).await.ok().json();
        list[0]["status"].clone()
    };
    assert_eq!(status().await, "finished");

    // Undoing the draw starts afresh, and a new draw isn't over right away.
    let confirm = json!({ "confirmName": "Kerst 2026" });
    game.app
        .post("/game/reopen", &game.anna, confirm)
        .await
        .ok();
    assert_eq!(game.dashboard().await["recap"], Value::Null);
    game.start().await;
    assert_eq!(status().await, "started");
    assert_eq!(game.dashboard().await["recap"], Value::Null);
}

#[tokio::test]
async fn the_leaderboard_puts_most_kills_first() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    let order = circle(&game).await;
    // The last in the circle kills one, then falls to the one before them,
    // who gets a second kill.
    game.eliminate(&order[0], Some(&order[3])).await.ok();
    game.eliminate(&order[3], Some(&order[2])).await.ok();
    game.eliminate(&order[1], Some(&order[2])).await.ok();
    assert_eq!(
        game.dashboard().await["leaderboard"],
        json!([
            { "name": order[2], "kills": 2, "out": false },
            { "name": order[3], "kills": 1, "out": true },
        ])
    );
}

#[tokio::test]
async fn dashboard_and_moderator_links_are_not_interchangeable() {
    let game = Game::new().await;
    game.fill().await;
    let token = game.dashboard_token().await;
    assert_eq!(game.app.view(&game.bram).await["dashboardToken"], token);
    game.start().await;
    // The same link keeps working.
    assert_eq!(game.app.view(&game.bram).await["dashboardToken"], token);

    for wrong in [&game.anna, &game.bram, "", "fout"] {
        game.app
            .get("/dashboard", wrong)
            .await
            .fails(StatusCode::UNAUTHORIZED, "invalid_link");
    }
    let swap = json!({ "code": "AAAA" });
    let kill = json!({ "victimId": 1, "killerId": null });
    for reply in [
        game.app.get("/game", &token).await,
        game.app.get("/game/cards.pdf", &token).await,
        game.app.post("/game/swap", &token, swap).await,
        game.app.post("/game/eliminations", &token, kill).await,
        game.app.delete("/game/eliminations/1", &token).await,
        game.app.post("/game/end", &token, Value::Null).await,
        game.app.delete("/game/end", &token).await,
        game.app
            .post("/game/copy", &token, json!({ "name": "x" }))
            .await,
        game.app
            .patch("/game", &token, json!({ "name": "x" }))
            .await,
    ] {
        reply.fails(StatusCode::UNAUTHORIZED, "invalid_link");
    }
}

#[tokio::test]
async fn the_organiser_can_rename_the_game_at_any_time() {
    let game = Game::new().await;
    let rename = async |token: &str, name: &str| {
        game.app
            .patch("/game", token, json!({ "name": name }))
            .await
    };
    rename(&game.bram, "x")
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
    rename(&game.anna, " ")
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "game_name_empty");
    rename(&game.anna, "Oud en nieuw").await.ok();
    game.fill().await;
    game.start().await;
    rename(&game.anna, "Kerst  2027").await.ok();
    assert_eq!(game.app.view(&game.bram).await["name"], "Kerst 2027");
}

#[tokio::test]
async fn a_copy_has_the_same_players_and_missions_but_no_trace_of_the_draw() {
    let game = Game::new().await;
    game.fill().await;
    game.app.add_mission(&game.bram, "RESERVE", None).await;
    let copy = async |token: &str| {
        game.app
            .post("/game/copy", token, json!({ "name": "Revanche" }))
            .await
    };
    copy(&game.anna)
        .await
        .fails(StatusCode::CONFLICT, "not_started");
    let setup = game.app.view(&game.anna).await;
    game.start().await;
    let code = game.code_against("Cees").await;
    game.app
        .post("/game/swap", &game.anna, json!({ "code": code }))
        .await
        .ok();
    let order = circle(&game).await;
    game.eliminate(&order[1], Some(&order[0])).await.ok();
    let old_before = game.app.view(&game.anna).await;

    let reply = copy(&game.anna).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let created = reply.json();
    let anna = created["token"].as_str().unwrap();
    assert_ne!(anna, game.anna);

    // Same content as the old game during setup, with ids replaced by names.
    let describe = |view: &Value| {
        let name_of = |id: &Value| {
            view["players"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == *id)
                .map(|p| p["name"].clone())
        };
        let players: Vec<Value> = view["players"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| json!([p["name"], p["isModerator"], p["isOrganiser"]]))
            .collect();
        let missions: Vec<Value> = view["missions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| json!([m["text"], name_of(&m["targetId"]), name_of(&m["createdBy"])]))
            .collect();
        json!([
            players,
            missions,
            view["hiddenAboutMe"],
            view["readiness"]["ready"]
        ])
    };
    let new = game.app.view(anna).await;
    assert_eq!(new["status"], "setup");
    assert_eq!(new["name"], "Revanche");
    assert_eq!(describe(&new), describe(&setup));
    let traces: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM missions WHERE game_id = 2 AND (code IS NOT NULL OR state != 'spare')",
    )
    .fetch_one(&game.app.db)
    .await
    .unwrap();
    assert_eq!(traces, 0);

    // Fresh links, and the old game carries on untouched.
    let bram = player(&new, "Bram")["token"].as_str().unwrap();
    assert_ne!(bram, game.bram);
    assert!(player(&new, "Cees").get("token").is_none());
    assert_eq!(game.app.view(&game.anna).await, old_before);
    game.app.post("/game/start", bram, Value::Null).await.ok();
    assert_eq!(game.app.view(&game.anna).await, old_before);
    let tokens: HashSet<String> = sqlx::query_scalar("SELECT dashboard_token FROM games")
        .fetch_all(&game.app.db)
        .await
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(tokens.len(), 2);
}

#[tokio::test]
async fn a_moderator_who_copies_a_game_becomes_the_organiser_of_the_copy() {
    let game = Game::new().await;
    game.fill().await;
    let hidden = game.app.view(&game.bram).await["hiddenAboutMe"].clone();
    game.start().await;
    let old_before = game.app.view(&game.anna).await;

    let reply = game
        .app
        .post("/game/copy", &game.bram, json!({ "name": "Revanche" }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let created = reply.json();
    let bram = created["token"].as_str().unwrap();
    assert_ne!(bram, game.bram);

    let new = game.app.view(bram).await;
    assert_eq!(new["me"]["name"], "Bram");
    assert_eq!(new["me"]["isOrganiser"], true);
    // Being the organiser does not reveal the missions about yourself.
    assert_ne!(hidden, 0);
    assert_eq!(new["hiddenAboutMe"], hidden);
    for mission in new["missions"].as_array().unwrap() {
        assert_ne!(mission["targetId"], new["me"]["id"]);
    }
    let organisers = new["players"].as_array().unwrap().iter();
    assert_eq!(organisers.filter(|p| p["isOrganiser"] == true).count(), 1);

    // The old organiser is an ordinary moderator there, with a link to share.
    let anna = player(&new, "Anna");
    assert_eq!(anna["isModerator"], true);
    let anna = anna["token"].as_str().unwrap();
    let rename = json!({ "name": "x" });
    game.app
        .patch("/game", anna, rename.clone())
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
    game.app.patch("/game", bram, rename.clone()).await.ok();

    // Nothing changes in the old game, where Bram is still no organiser.
    assert_eq!(game.app.view(&game.anna).await, old_before);
    game.app
        .patch("/game", &game.bram, rename)
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
}

#[tokio::test]
async fn the_number_of_games_is_limited() {
    let game = Game::new().await;
    game.fill().await;
    game.start().await;
    sqlx::query(
        "WITH RECURSIVE n (i) AS (SELECT 2 UNION ALL SELECT i + 1 FROM n WHERE i < 100)
         INSERT INTO games (name, dashboard_token) SELECT 'Vol', i FROM n",
    )
    .execute(&game.app.db)
    .await
    .unwrap();

    let body = json!({ "name": "Kerst", "organiserName": "Anna", "password": "kerst" });
    for reply in [
        game.app.post("/games", "", body).await,
        game.app
            .post("/game/copy", &game.bram, json!({ "name": "Kopie" }))
            .await,
    ] {
        reply.fails(StatusCode::CONFLICT, "too_many_games");
    }
    assert_eq!(game.app.count("games").await, 100);
}

#[tokio::test]
async fn importing_players_skips_duplicates_and_is_all_or_nothing() {
    let game = Game::new().await;
    let import = async |token: &str, names: Value| {
        game.app
            .post("/players/import", token, json!({ "names": names }))
            .await
    };
    // Moderators can do this too.
    import(&game.bram, json!(["Hugo"])).await.ok();
    let hugo = format!("/players/{}", game.id("Hugo").await);
    game.app.delete(&hugo, &game.bram).await.ok();

    let list = json!([
        " Eva ", "", "  ", "cees", "ZOË", "zoë", "Zoë", "CEES", "Gijs"
    ]);
    let reply = import(&game.anna, list).await.ok().json();
    assert_eq!(reply, json!({ "added": 3, "skipped": ["cees", "zoë"] }));
    let view = game.app.view(&game.anna).await;
    let expected = ["Anna", "Bram", "Cees", "Daan", "Eva", "Gijs", "ZOË"];
    assert_eq!(names(&view["players"]), expected);
    assert_eq!(player(&view, "Eva")["isModerator"], false);

    import(&game.anna, json!(["Hanna", "x".repeat(41)]))
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "name_too_long");
    let many = |count: usize| json!((0..count).map(|i| format!("P{i}")).collect::<Vec<_>>());
    import(&game.anna, many(194))
        .await
        .fails(StatusCode::CONFLICT, "too_many_players");
    let view = game.app.view(&game.anna).await;
    assert_eq!(names(&view["players"]), expected);
    import(&game.anna, many(193)).await.ok();

    for (text, target) in [("over anna", "Anna"), ("over bram", "Bram")] {
        let token = if target == "Anna" {
            &game.bram
        } else {
            &game.anna
        };
        game.app
            .add_mission(token, text, Some(game.id(target).await))
            .await;
    }
    for i in 0..198 {
        game.app
            .add_mission(&game.anna, &format!("m{i}"), None)
            .await;
    }
    game.start().await;
    import(&game.anna, json!(["Laat"]))
        .await
        .fails(StatusCode::CONFLICT, "already_started");
}

impl TestApp {
    async fn admin(&self) -> String {
        let session = self
            .post("/admin/session", "", json!({ "password": "baas" }))
            .await
            .ok()
            .json();
        session["token"].as_str().unwrap().to_owned()
    }

    async fn count(&self, table: &str) -> i64 {
        let query = sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}"));
        sqlx::query_scalar(query).fetch_one(&self.db).await.unwrap()
    }
}

#[tokio::test]
async fn the_admin_panel_needs_its_own_password() {
    let game = Game::new().await;
    let app = &game.app;
    let key = format!("/admin/games/{}", game.dashboard_token().await);
    let unauthorized = StatusCode::UNAUTHORIZED;

    // Links into a game open nothing here.
    for token in ["", "fout", &game.anna, &game.dashboard_token().await] {
        app.get("/admin/games", token)
            .await
            .fails(unauthorized, "logged_out");
        app.get(&key, token).await.fails(unauthorized, "logged_out");
        app.get(&format!("{key}/organiser"), token)
            .await
            .fails(unauthorized, "logged_out");
        app.delete(&key, token)
            .await
            .fails(unauthorized, "logged_out");
    }

    let admin = app.admin().await;
    app.get("/admin/games", &admin).await.ok();
    app.get("/game", &admin)
        .await
        .fails(unauthorized, "invalid_link");
    app.delete("/admin/session", &admin).await.ok();
    app.get("/admin/games", &admin)
        .await
        .fails(unauthorized, "logged_out");

    // The password for new games is not good enough.
    for _ in 0..10 {
        app.post("/admin/session", "", json!({ "password": "kerst" }))
            .await
            .fails(StatusCode::FORBIDDEN, "wrong_password");
    }
    app.post("/admin/session", "", json!({ "password": "baas" }))
        .await
        .fails(StatusCode::TOO_MANY_REQUESTS, "too_many_attempts");
    // That doesn't stop anyone from creating a game.
    let body = json!({ "name": "Kerst", "organiserName": "Anna", "password": "kerst" });
    app.post("/games", "", body).await.ok();
}

#[tokio::test]
async fn wrong_passwords_only_lock_out_the_visitor_who_types_them() {
    let app = TestApp::new().await;
    let log_in = async |forwarded: &str, password: &str| {
        let request = Request::post("/api/admin/session")
            .header("x-forwarded-for", forwarded)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({ "password": password }).to_string()))
            .unwrap();
        app.send(request).await
    };
    let too_many = (StatusCode::TOO_MANY_REQUESTS, "too_many_attempts");

    // Made-up addresses in front of the real one don't help.
    for n in 0..10 {
        log_in(&format!("10.0.0.{n}, 203.0.113.5"), "fout")
            .await
            .fails(StatusCode::FORBIDDEN, "wrong_password");
    }
    log_in("203.0.113.5", "baas")
        .await
        .fails(too_many.0, too_many.1);
    log_in("203.0.113.5, 203.0.113.6", "baas").await.ok();

    // Neither does another address from the same IPv6 network.
    for n in 0..10 {
        log_in(&format!("2001:db8:1:2::{n}"), "fout")
            .await
            .fails(StatusCode::FORBIDDEN, "wrong_password");
    }
    log_in("2001:db8:1:2:ffff::1", "baas")
        .await
        .fails(too_many.0, too_many.1);
    log_in("2001:db8:1:3::1", "baas").await.ok();
}

#[tokio::test]
async fn without_an_admin_password_nobody_gets_in() {
    let db = open_memory_database().await.unwrap();
    let app = TestApp {
        router: routes::app(
            AppState::new(db.clone(), "kerst".into(), None),
            Path::new("does-not-exist"),
        ),
        db,
    };
    for password in ["", "kerst"] {
        app.post("/admin/session", "", json!({ "password": password }))
            .await
            .fails(StatusCode::FORBIDDEN, "admin_disabled");
    }
}

#[tokio::test]
async fn the_admin_sees_every_game_and_everything_in_it() {
    let game = Game::new().await;
    game.fill().await;
    let admin = game.app.admin().await;
    let key = game.dashboard_token().await;
    let path = format!("/admin/games/{key}");
    let summary = async || game.app.get("/admin/games", &admin).await.ok().json()[0].clone();
    let details = async || game.app.get(&path, &admin).await.ok().json();

    let before = summary().await;
    assert_eq!(before["key"], key);
    assert_eq!(before["name"], "Kerst 2026");
    assert_eq!(before["status"], "setup");
    assert_eq!([&before["players"], &before["missions"]], [4, 4]);
    let setup = details().await;
    assert_eq!(names(&setup["players"]), ["Anna", "Bram", "Cees", "Daan"]);
    assert_eq!(setup["players"][0]["card"], Value::Null);
    let about_anna = setup["missions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["text"] == "GEHEIM-ANNA")
        .unwrap();
    assert_eq!(
        about_anna,
        &json!({ "text": "GEHEIM-ANNA", "target": "Anna", "author": "Bram", "code": null, "state": "spare" })
    );

    game.app.add_mission(&game.anna, "ALGEMEEN-3", None).await;
    game.start().await;
    assert_eq!(summary().await["status"], "started");
    let order = circle(&game).await;
    let [a, b, c, d] = [&order[0], &order[1], &order[2], &order[3]].map(String::as_str);
    let old = game.code_against(d).await;
    // The only spare is a general one.
    let swapped = game
        .app
        .post("/game/swap", &game.anna, json!({ "code": old }))
        .await
        .ok()
        .json();
    game.eliminate(b, Some(a)).await.ok();

    let view = details().await;
    for (holder, target) in [(a, c), (c, d), (d, a)] {
        let code = game.code_against(target).await;
        let card = json!({ "target": target, "mission": game.text_of(&code).await, "code": code });
        assert_eq!(player(&view, holder)["card"], card);
    }
    let out = player(&view, b);
    assert_eq!(out["isOut"], true);
    assert_eq!(out["killer"], a);
    assert_eq!(out["card"], Value::Null);
    assert_eq!(player(&view, a)["kills"], 1);
    let state = |code: &str| {
        let missions = view["missions"].as_array().unwrap();
        let mission = missions.iter().find(|m| m["code"] == code).unwrap();
        (mission["state"].clone(), mission["target"].clone())
    };
    assert_eq!(state(&old).0, "swapped");
    assert_eq!(
        state(swapped["newCode"].as_str().unwrap()),
        (json!("inPlay"), json!(d))
    );
    assert_eq!(state(&game.code_against(b).await).0, "done");
    // The links into a game are not part of this.
    assert!(!view.to_string().contains(&game.anna));

    game.eliminate(c, Some(a)).await.ok();
    game.eliminate(d, None).await.ok();
    assert_eq!(summary().await["status"], "finished");
    let view = details().await;
    assert_eq!(player(&view, a)["card"], Value::Null);
    assert_eq!(player(&view, d)["killer"], Value::Null);
}

#[tokio::test]
async fn the_admin_can_open_a_game_as_its_organiser() {
    let game = Game::new().await;
    game.fill().await;
    game.app.add_mission(&game.anna, "ALGEMEEN-3", None).await;
    game.start().await;
    // In the copy somebody else is the organiser.
    let copy = game
        .app
        .post("/game/copy", &game.bram, json!({ "name": "Kopie" }))
        .await
        .ok()
        .json();

    let admin = game.app.admin().await;
    let list = game.app.get("/admin/games", &admin).await.ok().json();
    for (name, organiser, token) in [
        ("Kerst 2026", "Anna", json!(game.anna)),
        ("Kopie", "Bram", copy["token"].clone()),
    ] {
        let games = list.as_array().unwrap();
        let key = &games.iter().find(|g| g["name"] == name).unwrap()["key"];
        let path = format!("/admin/games/{}/organiser", key.as_str().unwrap());
        let link = game.app.get(&path, &admin).await.ok().json();
        assert_eq!(link, json!({ "token": token }));
        let me = &game.app.view(link["token"].as_str().unwrap()).await["me"];
        assert_eq!(me["name"], organiser);
        assert_eq!(me["isOrganiser"], true);
    }
    game.app
        .get("/admin/games/weg/organiser", &admin)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
}

#[tokio::test]
async fn the_admin_can_delete_a_game_with_everything_in_it() {
    let game = Game::new().await;
    game.fill().await;
    for text in ["RESERVE-1", "RESERVE-2"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    game.start().await;
    // A copy, to see that only the chosen game disappears.
    let copy = game
        .app
        .post("/game/copy", &game.anna, json!({ "name": "Kopie" }))
        .await
        .ok()
        .json();
    let copy = copy["token"].as_str().unwrap();
    let before = game.app.view(copy).await;
    let order = circle(&game).await;
    let code = game.code_against(&order[2]).await;
    game.app
        .post("/game/swap", &game.anna, json!({ "code": code }))
        .await
        .ok();
    game.eliminate(&order[1], Some(&order[0])).await.ok();
    for table in ["swaps", "eliminations"] {
        assert_eq!(game.app.count(table).await, 1);
    }

    let admin = game.app.admin().await;
    let dashboard = game.dashboard_token().await;
    let path = format!("/admin/games/{dashboard}");
    game.app.delete(&path, &admin).await.ok();
    for reply in [
        game.app.delete(&path, &admin).await,
        game.app.get(&path, &admin).await,
    ] {
        reply.fails(StatusCode::NOT_FOUND, "not_found");
    }
    for (path, token) in [("/game", &game.anna), ("/dashboard", &dashboard)] {
        game.app
            .get(path, token)
            .await
            .fails(StatusCode::UNAUTHORIZED, "invalid_link");
    }
    let list = game.app.get("/admin/games", &admin).await.ok().json();
    assert_eq!(names(&list), ["Kopie"]);
    assert_eq!(game.app.view(copy).await, before);
    for table in ["assignments", "swaps", "eliminations"] {
        assert_eq!(game.app.count(table).await, 0, "{table}");
    }
    assert_eq!(game.app.count("players").await, 4);
    assert_eq!(game.app.count("missions").await, 6);
}

/// Soulmates on top of [`Game`]: Bram helps, and everybody else plays it.
struct Soulmates {
    game: Game,
}

impl Soulmates {
    /// Six players, and codewords for their three pairs and `spares` more.
    async fn new(spares: usize) -> Self {
        let game = Game::new().await;
        for name in ["Eva", "Fien", "Gijs"] {
            game.app
                .post("/players", &game.anna, json!({ "name": name }))
                .await
                .ok();
        }
        let soulmates = Self { game };
        soulmates
            .change(&soulmates.game.anna, "Bram", json!({ "helps": true }))
            .await
            .ok();
        for n in 1..=3 + spares {
            soulmates.add_word(&format!("GEHEIMWOORD-{n}")).await.ok();
        }
        soulmates
    }

    async fn change(&self, token: &str, name: &str, body: Value) -> Reply {
        let path = format!("/players/{}/soulmates", self.game.id(name).await);
        self.game.app.patch(&path, token, body).await
    }

    async fn absent(&self, name: &str, absent: bool) {
        self.change(&self.game.bram, name, json!({ "absent": absent }))
            .await
            .ok();
    }

    async fn add_word(&self, word: &str) -> Reply {
        let body = json!({ "word": word });
        self.game
            .app
            .post("/codewords", &self.game.bram, body)
            .await
    }

    async fn post(&self, path: &str) -> Reply {
        self.game.app.post(path, &self.game.bram, Value::Null).await
    }

    /// Bram plays as the soulmate of this player.
    async fn stand_in(&self, name: &str) -> Reply {
        self.post(&format!("/players/{}/stand-in", self.game.id(name).await))
            .await
    }

    async fn stop_standing_in(&self, name: &str) -> Reply {
        let path = format!("/players/{}/stand-in", self.game.id(name).await);
        self.game.app.delete(&path, &self.game.bram).await
    }

    async fn undo(&self, confirm: &str) -> Reply {
        let body = json!({ "confirmName": confirm });
        let app = &self.game.app;
        app.post("/soulmates/undo", &self.game.bram, body).await
    }

    /// What helpers see.
    async fn view(&self) -> Value {
        self.game.app.view(&self.game.bram).await["soulmates"].clone()
    }

    /// The names in each pair, as shown to helpers.
    async fn pairs(&self) -> Vec<[String; 2]> {
        let view = self.game.app.view(&self.game.bram).await;
        let name = |id: &Value| {
            let players = view["players"].as_array().unwrap();
            let player = players.iter().find(|p| p["id"] == *id).unwrap();
            player["name"].as_str().unwrap().to_owned()
        };
        view["soulmates"]["pairs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| {
                assert_eq!(pair["players"].as_array().unwrap().len(), 2);
                [name(&pair["players"][0]), name(&pair["players"][1])]
            })
            .collect()
    }

    /// The word on the card that is valid for this player, as printed.
    async fn word_of(&self, name: &str) -> String {
        let code = self.codes_of(name).await.pop().unwrap();
        sqlx::query_scalar(
            "SELECT word FROM soulmate_cards c JOIN codewords w ON w.id = c.codeword_id
             WHERE code = ?",
        )
        .bind(code)
        .fetch_one(&self.game.app.db)
        .await
        .unwrap()
    }

    async fn alone(&self) -> Vec<String> {
        let view = self.view().await;
        names(&view["alone"]).into_iter().map(Into::into).collect()
    }

    async fn codes_of(&self, name: &str) -> Vec<String> {
        player_codes(&self.view().await, name)
    }
}

fn player_codes(soulmates: &Value, name: &str) -> Vec<String> {
    let holders = soulmates["holders"].as_array().unwrap();
    let holder = holders.iter().find(|h| h["name"] == name).unwrap();
    serde_json::from_value(holder["codes"].clone()).unwrap()
}

#[tokio::test]
async fn soulmates_are_drawn_once_everything_is_ready() {
    let soulmates = Soulmates::new(0).await;
    let view = soulmates.view().await;
    assert_eq!(view["status"], "setup");
    assert_eq!(view["playing"], 6);
    assert_eq!(view["ready"], true);

    // An odd number of players, although there are enough codewords.
    soulmates.absent("Cees", true).await;
    assert_eq!(soulmates.view().await["ready"], false);
    soulmates
        .post("/soulmates/draw")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_not_ready");
    soulmates.absent("Cees", false).await;

    // Too few codewords.
    let word = soulmates.view().await["codewords"][0].clone();
    assert_eq!(word["word"], "GEHEIMWOORD-3");
    let path = format!("/codewords/{}", word["id"]);
    let game = &soulmates.game;
    let seen = json!({ "word": word["word"] });
    game.app
        .delete_seen(&path, &game.bram, seen.clone())
        .await
        .ok();
    // The next codeword gets the same id, so an outdated screen shows another one.
    soulmates.add_word("Oliebol").await.ok();
    assert_eq!(soulmates.view().await["codewords"][0]["id"], word["id"]);
    game.app
        .delete_seen(&path, &game.bram, seen)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    game.app
        .delete_seen(&path, &game.bram, json!({ "word": "Oliebol" }))
        .await
        .ok();
    soulmates
        .post("/soulmates/draw")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_not_ready");
    soulmates.add_word("Pantoffel").await.ok();
    soulmates.add_word("Reserve").await.ok();

    soulmates.post("/soulmates/draw").await.ok();
    soulmates
        .post("/soulmates/draw")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_drawn");
    let view = soulmates.view().await;
    assert_eq!(view["status"], "drawn");
    assert_eq!(names(&view["holders"]).len(), 6);
    assert!(!names(&view["holders"]).contains(&"Bram"));
    assert_eq!(view["spares"].as_array().unwrap().len(), 1);
    assert_eq!(view["alone"], json!([]));

    let mut codes = HashSet::new();
    for [one, other] in soulmates.pairs().await {
        assert_eq!(
            soulmates.word_of(&one).await,
            soulmates.word_of(&other).await
        );
        codes.extend(soulmates.codes_of(&one).await);
        codes.extend(soulmates.codes_of(&other).await);
    }
    assert_eq!(codes.len(), 6);
}

#[tokio::test]
async fn codewords_are_unique_and_locked_after_the_draw() {
    let soulmates = Soulmates::new(0).await;
    soulmates.add_word("  Eén   crème ").await.ok();
    soulmates
        .add_word("EÉN CRÈME")
        .await
        .fails(StatusCode::CONFLICT, "codeword_taken");
    soulmates
        .add_word(" ")
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "codeword_empty");
    soulmates
        .add_word(&"x".repeat(29))
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "codeword_too_long");

    let word = soulmates.view().await["codewords"][0].clone();
    let path = format!("/codewords/{}", word["id"]);
    soulmates.post("/soulmates/draw").await.ok();
    let game = &soulmates.game;
    for reply in [
        soulmates.add_word("Nieuw").await,
        game.app
            .delete_seen(&path, &game.bram, json!({ "word": word["word"] }))
            .await,
    ] {
        reply.fails(StatusCode::CONFLICT, "soulmates_drawn");
    }
}

/// Anna organises, but plays Soulmates. So does Hugo, another moderator.
#[tokio::test]
async fn moderators_who_play_soulmates_learn_nothing_about_it() {
    let soulmates = Soulmates::new(2).await;
    let game = &soulmates.game;
    let hugo = json!({ "name": "Hugo", "isModerator": true });
    game.app.post("/players", &game.anna, hugo).await.ok();
    game.app
        .post("/players", &game.anna, json!({ "name": "Ilse" }))
        .await
        .ok();
    soulmates.add_word("GEHEIMWOORD-X").await.ok();
    let view = game.app.view(&game.anna).await;
    let hugo = player(&view, "Hugo")["token"].as_str().unwrap().to_owned();
    let word = soulmates.view().await["codewords"][0].clone();
    let seen = json!({ "word": word["word"] });
    let word = format!("/codewords/{}", word["id"]);
    let stand_in = format!("/players/{}/stand-in", game.id("Cees").await);
    let cees = format!("/players/{}/soulmates", game.id("Cees").await);

    let check = async |drawn: bool| {
        let mut codes = vec![];
        if drawn {
            for holder in soulmates.view().await["holders"].as_array().unwrap() {
                codes.push(holder["codes"][0].as_str().unwrap().to_owned());
            }
        }
        for token in [&game.anna, &hugo] {
            let reply = game.app.get("/game", token).await.ok();
            assert!(reply.json().get("soulmates").is_none());
            assert_eq!(reply.json()["soulmatesDrawn"], drawn);
            assert!(!reply.text().contains("GEHEIMWOORD"));
            assert!(codes.iter().all(|code| !reply.text().contains(code)));
            let name = json!({ "confirmName": "Kerst 2026" });
            for reply in [
                game.app
                    .post("/codewords", token, json!({ "word": "GEHEIMWOORD-1" }))
                    .await,
                game.app.delete_seen(&word, token, seen.clone()).await,
                game.app.post(&stand_in, token, Value::Null).await,
                game.app.delete(&stand_in, token).await,
                game.app.post("/soulmates/draw", token, Value::Null).await,
                game.app
                    .post("/soulmates/replace", token, Value::Null)
                    .await,
                game.app.post("/soulmates/undo", token, name).await,
                game.app.get("/soulmates/cards.pdf", token).await,
                game.app
                    .patch(&cees, token, json!({ "absent": true }))
                    .await,
                game.app
                    .put(
                        "/soulmates/stage",
                        token,
                        json!({ "from": "playing", "stage": "matching" }),
                    )
                    .await,
                game.app
                    .put(
                        "/soulmates/found",
                        token,
                        json!({ "code": "S-AAAA", "found": true }),
                    )
                    .await,
                game.app
                    .put(
                        "/soulmates/forms",
                        token,
                        json!({ "people": ["S-AAAA"], "guessed": [] }),
                    )
                    .await,
                game.app
                    .put(
                        "/soulmates/reveal",
                        token,
                        json!({ "from": 0, "revealed": 1 }),
                    )
                    .await,
            ] {
                reply.fails(StatusCode::FORBIDDEN, "helpers_only");
            }
        }
    };
    check(false).await;
    soulmates.post("/soulmates/draw").await.ok();
    check(true).await;
    // Neither do they after the end.
    soulmates.stage("matching").await.ok();
    check(true).await;
    // The scoreboard is for everybody.
    let token = game.dashboard_token().await;
    let dashboard = game.app.get("/dashboard", &token).await.ok();
    assert!(!dashboard.text().contains("GEHEIMWOORD"));
    // Nobody can become a helper now to have a look.
    for name in ["Anna", "Hugo"] {
        soulmates
            .change(&game.anna, name, json!({ "helps": true }))
            .await
            .fails(StatusCode::CONFLICT, "soulmates_drawn");
    }
}

#[tokio::test]
async fn the_organiser_chooses_helpers_among_the_moderators() {
    let soulmates = Soulmates::new(0).await;
    let game = &soulmates.game;
    soulmates
        .change(&game.bram, "Anna", json!({ "helps": true }))
        .await
        .fails(StatusCode::FORBIDDEN, "organiser_only");
    soulmates
        .change(&game.anna, "Cees", json!({ "helps": true }))
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    // A helper doesn't play, so can't be missed either.
    soulmates
        .change(&game.bram, "Bram", json!({ "absent": true }))
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");

    // The organiser can help too, also when marked absent before.
    soulmates.absent("Anna", true).await;
    soulmates
        .change(&game.anna, "Anna", json!({ "helps": true }))
        .await
        .ok();
    let for_anna = game.app.view(&game.anna).await;
    assert_eq!(for_anna["me"]["helpsSoulmates"], true);
    assert_eq!(for_anna["soulmates"]["absent"], json!([]));
    assert_eq!(for_anna["soulmates"]["playing"], 5);

    // Without the moderator role there is no helper role, also when it returns.
    let bram = format!("/players/{}", game.id("Bram").await);
    for is_moderator in [false, true] {
        let body = json!({ "isModerator": is_moderator });
        game.app.patch(&bram, &game.anna, body).await.ok();
        let view = game.app.view(&game.anna).await;
        assert_eq!(player(&view, "Bram")["helpsSoulmates"], false);
        assert_eq!(view["soulmates"]["playing"], 6);
    }
}

#[tokio::test]
async fn players_are_locked_as_long_as_either_game_is_drawn() {
    let soulmates = Soulmates::new(0).await;
    let game = &soulmates.game;
    game.fill().await;
    for text in ["ALGEMEEN-3", "ALGEMEEN-4", "ALGEMEEN-5"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    let cees = format!("/players/{}", game.id("Cees").await);
    let changes = async |code: &str| {
        let name = json!({ "name": "Zoë" });
        for reply in [
            game.app.post("/players", &game.anna, name.clone()).await,
            game.app
                .post("/players/import", &game.anna, json!({ "names": ["Zoë"] }))
                .await,
            game.app.patch(&cees, &game.anna, name).await,
            game.app.delete(&cees, &game.anna).await,
        ] {
            reply.fails(StatusCode::CONFLICT, code);
        }
    };

    soulmates.post("/soulmates/draw").await.ok();
    changes("soulmates_drawn").await;
    // Missions have nothing to do with it.
    game.app.add_mission(&game.anna, "ALGEMEEN-6", None).await;
    let drawn = soulmates.view().await;
    game.start().await;
    changes("already_started").await;
    let name = json!({ "confirmName": "Kerst 2026" });
    game.app.post("/game/reopen", &game.anna, name).await.ok();
    changes("soulmates_drawn").await;
    assert_eq!(soulmates.view().await, drawn);

    // The other way around: undoing Soulmates leaves the missions alone.
    game.start().await;
    let circle_before = circle(game).await;
    soulmates
        .undo("Pasen")
        .await
        .fails(StatusCode::UNPROCESSABLE_ENTITY, "wrong_confirmation");
    soulmates.undo("kerst 2026").await.ok();
    soulmates
        .undo("kerst 2026")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_not_drawn");
    assert_eq!(circle(game).await, circle_before);
    assert_eq!(
        soulmates.view().await["codewords"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    // Helpers can still change, and there can be a new draw.
    soulmates
        .change(&game.anna, "Anna", json!({ "helps": true }))
        .await
        .ok();
    soulmates.absent("Cees", true).await;
    soulmates.post("/soulmates/draw").await.ok();
    assert_eq!(soulmates.pairs().await.len(), 2);
    changes("already_started").await;
}

#[tokio::test]
async fn spare_pairs_replace_absent_soulmates() {
    let soulmates = Soulmates::new(1).await;
    let pairs = {
        soulmates.post("/soulmates/draw").await.ok();
        soulmates.pairs().await
    };
    let [[a, a2], [b, b2], [c, _]] = [&pairs[0], &pairs[1], &pairs[2]];
    soulmates
        .post("/soulmates/replace")
        .await
        .fails(StatusCode::CONFLICT, "nobody_to_pair");

    soulmates.absent(a, true).await;
    assert_eq!(soulmates.alone().await, [a2.as_str()]);
    let other_code = soulmates.view().await["alone"][0]["otherCode"].clone();
    assert_eq!(json!(soulmates.codes_of(a).await), json!([other_code]));
    soulmates
        .post("/soulmates/replace")
        .await
        .fails(StatusCode::CONFLICT, "nobody_to_pair");
    // Shows up after all, and then really doesn't come.
    soulmates.absent(a, false).await;
    assert_eq!(soulmates.view().await["alone"], json!([]));
    soulmates.absent(a, true).await;
    soulmates.absent(b, true).await;
    let view = soulmates.view().await;
    let mut both = vec![a2.clone(), b2.clone()];
    both.sort();
    assert_eq!(soulmates.alone().await, both);
    let spare = view["spares"][0].clone();
    let old_code = soulmates.codes_of(a2).await;

    soulmates.post("/soulmates/replace").await.ok();
    let view = soulmates.view().await;
    assert_eq!(view["alone"], json!([]));
    assert_eq!(view["spares"], json!([]));
    assert_eq!(pairs.len() - 1, soulmates.pairs().await.len());
    for name in [a2, b2] {
        assert_eq!(soulmates.word_of(name).await, spare["word"]);
    }
    let codes = soulmates.codes_of(a2).await;
    assert_eq!(codes.len(), 2);
    assert_eq!(codes[0], old_code[0]);
    assert!(
        spare["codes"]
            .as_array()
            .unwrap()
            .contains(&json!(codes[1]))
    );

    // Now a comes too late, and somebody else leaves: nothing left to hand out.
    soulmates.absent(a, false).await;
    assert_eq!(soulmates.alone().await, [a.as_str()]);
    let other_code = soulmates.view().await["alone"][0]["otherCode"].clone();
    assert_eq!(other_code, old_code[0]);
    // The helpers can still look up this codeword to check the forms.
    let word = soulmates.word_of(a).await;
    let a_id = soulmates.game.id(a).await;
    let view = soulmates.view().await;
    let pairs_now = view["pairs"].as_array().unwrap();
    assert!(pairs_now.contains(&json!({ "word": word, "players": [a_id] })));
    soulmates.absent(c, true).await;
    assert_eq!(soulmates.view().await["alone"].as_array().unwrap().len(), 2);
    soulmates
        .post("/soulmates/replace")
        .await
        .fails(StatusCode::CONFLICT, "no_spare_pair_left");
}

#[tokio::test]
async fn one_player_is_left_over_when_an_odd_number_is_alone() {
    let soulmates = Soulmates::new(2).await;
    soulmates.post("/soulmates/draw").await.ok();
    for [one, _] in soulmates.pairs().await {
        soulmates.absent(&one, true).await;
    }
    soulmates.post("/soulmates/replace").await.ok();
    let view = soulmates.view().await;
    assert_eq!(view["alone"].as_array().unwrap().len(), 1);
    assert_eq!(view["spares"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn helpers_can_download_the_soulmates_cards() {
    let soulmates = Soulmates::new(1).await;
    let game = &soulmates.game;
    game.app
        .get("/soulmates/cards.pdf", &game.bram)
        .await
        .fails(StatusCode::CONFLICT, "soulmates_not_drawn");
    soulmates.post("/soulmates/draw").await.ok();
    let reply = game.app.get("/soulmates/cards.pdf", &game.bram).await.ok();
    assert!(reply.bytes.starts_with(b"%PDF"));
}

#[tokio::test]
async fn soulmates_are_copied_without_the_draw_and_deleted_with_the_game() {
    let soulmates = Soulmates::new(1).await;
    let game = &soulmates.game;
    game.fill().await;
    for text in ["ALGEMEEN-3", "ALGEMEEN-4", "ALGEMEEN-5"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    let words = |view: &Value| -> Vec<Value> {
        let words = view["codewords"].as_array().unwrap();
        words.iter().map(|word| word["word"].clone()).collect()
    };
    let before = words(&soulmates.view().await);
    game.start().await;
    soulmates.post("/soulmates/draw").await.ok();
    let [name, other] = &soulmates.pairs().await[0];
    soulmates.absent(name, true).await;
    soulmates.stand_in(other).await.ok();

    let copy = game
        .app
        .post("/game/copy", &game.bram, json!({ "name": "Kopie" }))
        .await
        .ok()
        .json();
    let copied = game.app.view(copy["token"].as_str().unwrap()).await;
    assert_eq!(copied["soulmatesDrawn"], false);
    let for_bram = copied["soulmates"].clone();
    assert_eq!(for_bram["status"], "setup");
    assert_eq!(for_bram["absent"], json!([]));
    assert_eq!(words(&for_bram), before);

    let admin = game.app.admin().await;
    let path = format!("/admin/games/{}", game.dashboard_token().await);
    game.app.delete(&path, &admin).await.ok();
    assert_eq!(game.app.count("soulmate_cards").await, 0);
    assert_eq!(game.app.count("codewords").await, 4);
}

/// Anna plays, but becomes the organiser of the copy and can help there.
#[tokio::test]
async fn copying_a_game_does_not_reveal_its_codewords_to_players() {
    let soulmates = Soulmates::new(1).await;
    let game = &soulmates.game;
    game.fill().await;
    for text in ["ALGEMEEN-3", "ALGEMEEN-4", "ALGEMEEN-5"] {
        game.app.add_mission(&game.anna, text, None).await;
    }
    game.start().await;
    soulmates.post("/soulmates/draw").await.ok();
    let copy = game
        .app
        .post("/game/copy", &game.anna, json!({ "name": "Kopie" }))
        .await
        .ok()
        .json();
    let anna = copy["token"].as_str().unwrap();
    let view = game.app.view(anna).await;
    assert_eq!(player(&view, "Bram")["helpsSoulmates"], true);
    let path = format!("/players/{}/soulmates", view["me"]["id"]);
    game.app
        .patch(&path, anna, json!({ "helps": true }))
        .await
        .ok();
    let view = game.app.view(anna).await;
    assert_eq!(view["soulmates"]["codewords"], json!([]));
}

#[tokio::test]
async fn somebody_absent_during_the_draw_can_still_join() {
    let soulmates = Soulmates::new(1).await;
    soulmates.absent("Cees", true).await;
    soulmates.absent("Daan", true).await;
    soulmates.post("/soulmates/draw").await.ok();
    assert!(soulmates.codes_of("Cees").await.is_empty());
    assert!(soulmates.alone().await.is_empty());

    soulmates.absent("Cees", false).await;
    let view = soulmates.view().await;
    assert_eq!(
        view["alone"],
        json!([{ "id": soulmates.game.id("Cees").await, "name": "Cees", "otherCode": null }])
    );
    // Together with somebody whose soulmate leaves.
    let [one, other] = soulmates.pairs().await[0].clone();
    soulmates.absent(&one, true).await;
    soulmates.post("/soulmates/replace").await.ok();
    assert!(soulmates.alone().await.is_empty());
    assert_eq!(
        soulmates.word_of("Cees").await,
        soulmates.word_of(&other).await
    );
    assert_eq!(soulmates.codes_of("Cees").await.len(), 1);
    assert_eq!(soulmates.codes_of(&other).await.len(), 2);
}

#[tokio::test]
async fn soulmates_of_other_games_are_out_of_reach() {
    let soulmates = Soulmates::new(0).await;
    let game = &soulmates.game;
    let body = json!({ "name": "Ander", "organiserName": "Olga", "password": "kerst" });
    let olga = game.app.post("/games", "", body).await.ok().json();
    let olga = olga["token"].as_str().unwrap();
    let me = game.app.view(olga).await["me"]["id"].clone();
    let path = format!("/players/{me}/soulmates");
    let helps = json!({ "helps": true });
    game.app.patch(&path, olga, helps.clone()).await.ok();

    let word = soulmates.view().await["codewords"][0].clone();
    let seen = json!({ "word": word["word"] });
    let word = format!("/codewords/{}", word["id"]);
    let bram = format!("/players/{}/soulmates", game.id("Bram").await);
    let cees = format!("/players/{}/soulmates", game.id("Cees").await);
    for reply in [
        game.app.delete_seen(&word, olga, seen).await,
        game.app.patch(&bram, olga, helps).await,
        game.app.patch(&cees, olga, json!({ "absent": true })).await,
    ] {
        reply.fails(StatusCode::NOT_FOUND, "not_found");
    }
    soulmates.post("/soulmates/draw").await.ok();
    let for_olga = game.app.view(olga).await;
    // Nor can she stand in there, once she has a draw of her own.
    let names = json!({ "names": ["P", "Q", "R", "S"] });
    game.app.post("/players/import", olga, names).await.ok();
    for word in ["Een", "Twee"] {
        let body = json!({ "word": word });
        game.app.post("/codewords", olga, body).await.ok();
    }
    game.app
        .post("/soulmates/draw", olga, Value::Null)
        .await
        .ok();
    let [one, other] = soulmates.pairs().await[0].clone();
    soulmates.absent(&one, true).await;
    let path = format!("/players/{}/stand-in", game.id(&other).await);
    game.app
        .post(&path, olga, Value::Null)
        .await
        .fails(StatusCode::CONFLICT, "not_alone");
    soulmates.stand_in(&other).await.ok();
    game.app
        .delete(&path, olga)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    assert_eq!(for_olga["soulmatesDrawn"], false);
    assert_eq!(for_olga["soulmates"]["codewords"], json!([]));
}

#[tokio::test]
async fn a_helper_stands_in_for_an_absent_soulmate() {
    let soulmates = Soulmates::new(1).await;
    soulmates.post("/soulmates/draw").await.ok();
    let pairs = soulmates.pairs().await;
    let [[a, a2], [b, b2]] = [&pairs[0], &pairs[1]];
    soulmates
        .stand_in(a2)
        .await
        .fails(StatusCode::CONFLICT, "not_alone");
    soulmates.absent(a, true).await;
    soulmates.stand_in(a2).await.ok();
    soulmates
        .stand_in(a2)
        .await
        .fails(StatusCode::CONFLICT, "not_alone");

    let view = soulmates.view().await;
    let code = soulmates.codes_of(a2).await;
    let helper_code = soulmates.codes_of(a).await;
    let ids = [soulmates.game.id(a2).await, soulmates.game.id("Bram").await];
    assert_eq!(view["alone"], json!([]));
    assert_eq!(
        view["standIns"],
        json!([{
            "playerId": ids[0], "name": a2, "code": code[0],
            "helper": "Bram", "helperCode": helper_code[0],
        }])
    );
    let word = soulmates.word_of(a2).await;
    let pair = view["pairs"].as_array().unwrap().iter();
    let mut pair = pair.filter(|pair| pair["word"] == word);
    let players = pair.next().unwrap()["players"].as_array().unwrap().clone();
    assert_eq!(players.len(), 2);
    assert!(ids.iter().all(|id| players.contains(&json!(id))));

    // Somebody else is left alone, but this pair stays as it is.
    soulmates.absent(b, true).await;
    assert_eq!(soulmates.alone().await, [b2.as_str()]);
    soulmates
        .post("/soulmates/replace")
        .await
        .fails(StatusCode::CONFLICT, "nobody_to_pair");

    // The real soulmate shows up after all.
    soulmates.absent(a, false).await;
    assert_eq!(soulmates.view().await["standIns"], json!([]));
    assert_eq!(soulmates.alone().await, [b2.as_str()]);
    // Without a stand-in, both can get a spare pair.
    soulmates.absent(a, true).await;
    soulmates.stand_in(a2).await.ok();
    soulmates.stop_standing_in(a2).await.ok();
    soulmates
        .stop_standing_in(a2)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    assert_eq!(soulmates.alone().await.len(), 2);
    soulmates.post("/soulmates/replace").await.ok();
    assert!(soulmates.alone().await.is_empty());

    // With the old card of somebody who has a new one.
    soulmates.absent(a, false).await;
    soulmates.stand_in(a).await.ok();
    let view = soulmates.view().await;
    assert_eq!(view["standIns"][0]["helperCode"], json!(code[0]));
    soulmates.undo("Kerst 2026").await.ok();
}

#[tokio::test]
async fn a_helper_shares_a_spare_pair_with_a_late_arrival() {
    let soulmates = Soulmates::new(1).await;
    soulmates.absent("Cees", true).await;
    soulmates.absent("Daan", true).await;
    soulmates.post("/soulmates/draw").await.ok();
    // Two pairs play, so two codewords are left.
    let spares = soulmates.view().await["spares"].clone();
    assert_eq!(spares.as_array().unwrap().len(), 2);
    soulmates.absent("Cees", false).await;
    soulmates.stand_in("Cees").await.ok();

    let view = soulmates.view().await;
    assert_eq!(view["spares"].as_array().unwrap().len(), 1);
    let used = spares.as_array().unwrap().iter();
    let mut used = used.filter(|spare| **spare != view["spares"][0]);
    let mut codes = vec![
        view["standIns"][0]["code"].clone(),
        view["standIns"][0]["helperCode"].clone(),
    ];
    codes.sort_by_key(|code| code.to_string());
    assert_eq!(json!(codes), used.next().unwrap()["codes"]);
    assert_eq!(
        json!(soulmates.codes_of("Cees").await)
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Another late arrival doesn't get those cards.
    soulmates.absent("Daan", false).await;
    assert_eq!(soulmates.alone().await, ["Daan"]);
    // When the helper stops, both share the last spare pair.
    soulmates.stop_standing_in("Cees").await.ok();
    assert_eq!(soulmates.alone().await, ["Cees", "Daan"]);
    soulmates.post("/soulmates/replace").await.ok();
    assert!(soulmates.alone().await.is_empty());
    assert_eq!(
        soulmates.word_of("Cees").await,
        soulmates.word_of("Daan").await
    );
    assert_eq!(soulmates.view().await["spares"], json!([]));

    // Nothing left for somebody without a card.
    soulmates.undo("Kerst 2026").await.ok();
    let words = soulmates.view().await["codewords"].clone();
    for word in &words.as_array().unwrap()[..2] {
        let path = format!("/codewords/{}", word["id"]);
        let seen = json!({ "word": word["word"] });
        let game = &soulmates.game;
        game.app.delete_seen(&path, &game.bram, seen).await.ok();
    }
    soulmates.absent("Cees", true).await;
    soulmates.absent("Daan", true).await;
    soulmates.post("/soulmates/draw").await.ok();
    soulmates.absent("Cees", false).await;
    soulmates
        .stand_in("Cees")
        .await
        .fails(StatusCode::CONFLICT, "no_spare_pair_left");
}

impl Soulmates {
    async fn put(&self, path: &str, body: Value) -> Reply {
        self.game.app.put(path, &self.game.bram, body).await
    }

    /// Goes to another stage, on a screen that is up to date.
    async fn stage(&self, stage: &str) -> Reply {
        let from = self.board().await.json()["stage"].clone();
        self.stage_from(from.as_str().unwrap(), stage).await
    }

    async fn stage_from(&self, from: &str, stage: &str) -> Reply {
        self.put("/soulmates/stage", json!({ "from": from, "stage": stage }))
            .await
    }

    /// Marks whether the pair of this player found each other.
    async fn found(&self, name: &str, found: bool) -> Reply {
        let code = self.code_of(name).await;
        self.put("/soulmates/found", json!({ "code": code, "found": found }))
            .await
    }

    /// Saves the form of this player, and of their soulmate if they found them.
    async fn form(&self, name: &str, guessed: &[&str]) -> Reply {
        let mut codes = vec![];
        for name in guessed {
            codes.push(self.code_of(name).await);
        }
        let people = self.team_of(name).await;
        self.save_form(&people, &codes).await
    }

    async fn save_form(&self, people: &[String], guessed: &[String]) -> Reply {
        let body = json!({ "people": people, "guessed": guessed });
        self.put("/soulmates/forms", body).await
    }

    /// The cards of everybody who shares a form with this player.
    async fn team_of(&self, name: &str) -> Vec<String> {
        let view = self.view().await;
        let forms = view["scoring"]["forms"].as_array().unwrap();
        let mut teams = forms.iter().map(|form| form["people"].as_array().unwrap());
        let team = teams.find(|team| team.iter().any(|person| person["name"] == name));
        let codes = team.unwrap().iter().map(|person| person["code"].as_str());
        codes.map(|code| code.unwrap().to_owned()).collect()
    }

    async fn reveal(&self, revealed: usize) -> Reply {
        let from = self.board().await.json()["revealed"].as_u64().unwrap();
        self.reveal_from(from as usize, revealed).await
    }

    async fn reveal_from(&self, from: usize, revealed: usize) -> Reply {
        let body = json!({ "from": from, "revealed": revealed });
        self.put("/soulmates/reveal", body).await
    }

    /// The card with which somebody takes part, also a helper who stands in.
    async fn code_of(&self, name: &str) -> String {
        let view = self.view().await;
        let pairs = view["scoring"]["pairs"].as_array().unwrap();
        let mut people = pairs.iter().flat_map(|p| p["people"].as_array().unwrap());
        let person = people.find(|person| person["name"] == name);
        person.unwrap()["code"].as_str().unwrap().to_owned()
    }

    /// What everybody can see.
    async fn board(&self) -> Reply {
        let token = self.game.dashboard_token().await;
        self.game.app.get("/dashboard/soulmates", &token).await.ok()
    }

    /// The names in every team, and whether their form was checked.
    async fn forms(&self) -> Vec<(Vec<String>, bool)> {
        let view = self.view().await;
        let forms = view["scoring"]["forms"].as_array().unwrap();
        forms
            .iter()
            .map(|form| {
                let names = names(&form["people"]).into_iter().map(Into::into).collect();
                (names, !form["guessed"].is_null())
            })
            .collect()
    }
}

/// The ranks on the big screen, with the names and the score of every team.
fn board_places(board: &Value) -> Vec<(u64, i64, Vec<String>)> {
    let places = board["places"].as_array().unwrap();
    places
        .iter()
        .flat_map(|place| {
            place["teams"].as_array().unwrap().iter().map(|team| {
                (
                    place["rank"].as_u64().unwrap(),
                    place["score"].as_i64().unwrap(),
                    serde_json::from_value(team["names"].clone()).unwrap(),
                )
            })
        })
        .collect()
}

#[tokio::test]
async fn the_scores_are_revealed_from_last_to_first() {
    let soulmates = Soulmates::new(1).await;
    soulmates
        .stage("matching")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_not_drawn");
    soulmates.post("/soulmates/draw").await.ok();
    assert_eq!(soulmates.view().await["scoring"], Value::Null);
    let pairs = soulmates.pairs().await;
    let [[a, a2], [b, b2], [c, c2]] = [&pairs[0], &pairs[1], &pairs[2]];
    let playing = soulmates.board().await.json();
    assert_eq!(
        playing,
        json!({
            "name": "Kerst 2026", "stage": "playing", "teams": 0, "steps": 0,
            "revealed": 0, "places": [], "finalists": [], "guesses": null
        })
    );
    assert_eq!(
        soulmates.game.dashboard().await["soulmatesEnded"],
        json!(false)
    );

    // The first pair found each other. The others hand in a form each.
    soulmates.stage("matching").await.ok();
    assert_eq!(
        soulmates.game.dashboard().await["soulmatesEnded"],
        json!(true)
    );
    assert_eq!(soulmates.forms().await.len(), 6);
    soulmates.found(a2, true).await.ok();
    soulmates.stage("guessing").await.ok();
    let mut team = vec![a.clone(), a2.clone()];
    team.sort();
    assert!(soulmates.forms().await.contains(&(team.clone(), false)));
    assert_eq!(soulmates.forms().await.len(), 5);

    // 30, three codewords and a pair, and guessed twice: 31. Either of the two
    // can be used to find their form.
    soulmates.form(a2, &[b, b2, c]).await.ok();
    // 10, and two for a codeword that is right on another form.
    soulmates.form(b, &[a]).await.ok();
    soulmates.form(b2, &[a, c]).await.ok();
    soulmates.form(c, &[]).await.ok();
    soulmates
        .stage("revealing")
        .await
        .fails(StatusCode::CONFLICT, "forms_missing");
    soulmates.form(c2, &[b, b]).await.ok();
    let scores = [
        (&team, 31),             // 30 + 3 + 2 - 2 * 2
        (&vec![b.clone()], 7),   // 10 + 1 - 2 * 2
        (&vec![b2.clone()], 10), // 10 + 2 - 2
        (&vec![c.clone()], 6),   // 10 - 2 * 2
        (&vec![c2.clone()], 11), // 10 + 1
    ];
    let ranked = [(1, 0), (2, 4), (3, 2), (4, 1), (5, 3)]
        .map(|(rank, index)| (rank, scores[index].1, scores[index].0.clone()));

    soulmates.stage("revealing").await.ok();
    let reveal = soulmates.view().await["scoring"]["reveal"].clone();
    assert_eq!(board_places(&reveal), ranked);
    let steps = 6;
    assert_eq!(reveal["steps"], steps);
    let everybody = ["Anna", "Cees", "Daan", "Eva", "Fien", "Gijs"];
    for revealed in 0..=steps {
        soulmates.reveal(revealed).await.ok();
        let reply = soulmates.board().await;
        let board = reply.json();
        assert_eq!(board["revealed"], revealed);
        assert_eq!(board["steps"], steps);
        assert_eq!(board["teams"], 5);
        assert!(!reply.text().contains("GEHEIMWOORD") && !reply.text().contains("S-"));

        let shown = match revealed {
            0..=3 => &ranked[5 - revealed..],
            4 => &ranked[2..],
            _ => &ranked[..],
        };
        assert_eq!(board_places(&board), shown);
        let finalists = &board["finalists"];
        let mut visible: Vec<&String> = shown.iter().flat_map(|(_, _, names)| names).collect();
        if revealed == 4 {
            // Sorted by name, which says nothing about who won.
            let mut expected = vec![team.clone(), vec![c2.clone()]];
            expected.sort();
            assert_eq!(*finalists, json!(expected));
            visible.extend([a, a2, c2]);
        } else {
            assert_eq!(*finalists, json!([]));
        }
        assert_eq!(board["guesses"].is_null(), revealed < steps);
        for name in everybody {
            assert_eq!(
                reply.text().contains(&format!("\"{name}\"")),
                visible.iter().any(|visible| *visible == name),
                "{name} after {revealed} steps"
            );
        }
    }

    let board = soulmates.board().await.json();
    let first = &board["places"][0]["teams"][0]["parts"];
    let part = |kind: &str, points: i64| json!({ "kind": kind, "points": points });
    assert_eq!(
        *first,
        json!([
            part("start", 20),
            part("soulmate", 10),
            part("codewords", 3),
            part("pairs", 2),
            part("guessed", -2),
            part("guessed", -2)
        ])
    );
    // Soulmates stand next to each other in the circle.
    let guesses = &board["guesses"];
    let circle: Vec<String> = serde_json::from_value(guesses["circle"].clone()).unwrap();
    let who = |spots: &Value| -> Vec<&str> {
        let spots = spots.as_array().unwrap().iter();
        let mut names: Vec<&str> = spots
            .map(|spot| circle[spot.as_u64().unwrap() as usize].as_str())
            .collect();
        names.sort_unstable();
        names
    };
    assert_eq!(circle.len(), 6);
    for (index, pair) in guesses["pairs"].as_array().unwrap().iter().enumerate() {
        assert_eq!(pair["people"], json!([2 * index, 2 * index + 1]));
        assert_eq!(pair["found"], who(&pair["people"]) == team);
    }
    let forms = guesses["forms"].as_array().unwrap();
    assert_eq!(forms.len(), 5);
    let form = forms.iter().find(|form| who(&form["people"]) == team);
    let mut expected = [b, b2, c];
    expected.sort();
    assert_eq!(who(&form.unwrap()["guessed"]), expected);

    // There is nothing after the last step, and a step can be taken back.
    soulmates.reveal(99).await.ok();
    assert_eq!(soulmates.board().await.json(), board);
    soulmates.reveal(1).await.ok();
    assert_eq!(board_places(&soulmates.board().await.json()), ranked[4..]);
    // Going back to the forms clears the screen, but keeps what was entered.
    soulmates.stage("guessing").await.ok();
    let cleared = soulmates.board().await.json();
    assert_eq!(cleared["places"], json!([]));
    assert_eq!(cleared["steps"], 0);
    assert!(soulmates.forms().await.iter().all(|(_, checked)| *checked));
    soulmates.stage("revealing").await.ok();
    assert_eq!(soulmates.board().await.json()["revealed"], 0);
}

#[tokio::test]
async fn every_stage_of_the_scores_allows_only_its_own_changes() {
    let soulmates = Soulmates::new(1).await;
    soulmates.post("/soulmates/draw").await.ok();
    let pairs = soulmates.pairs().await;
    let [[a, a2], [b, _]] = [&pairs[0], &pairs[1]];
    let refused = |reply: Reply| reply.fails(StatusCode::CONFLICT, "soulmates_other_stage");
    let code = soulmates.codes_of(a).await.pop().unwrap();
    let found = json!({ "code": code, "found": true });

    refused(soulmates.put("/soulmates/found", found.clone()).await);
    refused(soulmates.save_form(std::slice::from_ref(&code), &[]).await);
    refused(soulmates.reveal(1).await);
    refused(soulmates.stage("guessing").await);
    soulmates.stage("matching").await.ok();
    // Another helper was just as fast.
    soulmates.stage("matching").await.ok();
    refused(soulmates.form(a, &[]).await);
    refused(soulmates.stage("revealing").await);
    soulmates.found(a, true).await.ok();
    soulmates.stage("guessing").await.ok();
    refused(soulmates.found(a, false).await);
    refused(soulmates.stage("playing").await);
    refused(soulmates.reveal(1).await);

    // Who takes part is fixed.
    let b_id = soulmates.game.id(b).await;
    for reply in [
        soulmates
            .change(&soulmates.game.bram, b, json!({ "absent": true }))
            .await,
        soulmates.post("/soulmates/replace").await,
        soulmates.stand_in(b).await,
        soulmates.stop_standing_in(b).await,
    ] {
        reply.fails(StatusCode::CONFLICT, "soulmates_ended");
    }

    // Their own codeword doesn't count, whether they found each other or not.
    let own = |reply: Reply| reply.fails(StatusCode::UNPROCESSABLE_ENTITY, "own_codeword");
    own(soulmates.form(a, &[a2]).await);
    own(soulmates.form(b, &[&pairs[1][1]]).await);
    own(soulmates.form(b, &[b]).await);
    let spare = soulmates.view().await["spares"][0]["codes"][0].clone();
    let team = soulmates.team_of(a).await;
    for unknown in [spare.as_str().unwrap(), "S-????"] {
        soulmates
            .save_form(&team, &[unknown.to_owned()])
            .await
            .fails(StatusCode::NOT_FOUND, "not_found");
    }
    refused(soulmates.save_form(&["S-0000".to_owned()], &[]).await);
    refused(soulmates.save_form(&[], &[]).await);
    assert!(soulmates.forms().await.iter().all(|(_, checked)| !checked));

    // A form can be corrected, and replaces the one before.
    soulmates.form(a, &[b]).await.ok();
    soulmates.form(a2, &[]).await.ok();
    soulmates.form(b, &[a]).await.ok();
    assert_eq!(soulmates.game.app.count("soulmate_guesses").await, 1);
    // Only the forms of a pair that changes are discarded.
    soulmates.stage("matching").await.ok();
    soulmates.found(a2, true).await.ok();
    assert_eq!(soulmates.game.app.count("soulmate_forms").await, 2);
    soulmates.found(a2, false).await.ok();
    assert_eq!(soulmates.game.app.count("soulmate_forms").await, 1);

    // Going on with the game discards everything.
    soulmates.stage("playing").await.ok();
    assert_eq!(soulmates.view().await["scoring"], Value::Null);
    assert_eq!(soulmates.game.app.count("soulmate_forms").await, 0);
    soulmates
        .stop_standing_in(b)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    soulmates.stage("matching").await.ok();
    soulmates.found(b, true).await.ok();
    soulmates.stage("guessing").await.ok();
    soulmates.form(b, &[a]).await.ok();

    // And so does undoing the draw.
    soulmates.undo("Kerst 2026").await.ok();
    for table in ["soulmate_cards", "soulmate_forms", "soulmate_guesses"] {
        assert_eq!(soulmates.game.app.count(table).await, 0, "{table}");
    }
    assert_eq!(soulmates.board().await.json()["stage"], "playing");
    assert_eq!(soulmates.game.id(b).await, b_id);
    soulmates.post("/soulmates/draw").await.ok();
    soulmates.stage("matching").await.ok();
    let view = soulmates.view().await;
    let pairs = view["scoring"]["pairs"].as_array().unwrap();
    assert!(pairs.iter().all(|pair| pair["found"] == false));
}

#[tokio::test]
async fn an_outdated_screen_does_not_take_back_what_another_helper_did() {
    let soulmates = Soulmates::new(0).await;
    soulmates.post("/soulmates/draw").await.ok();
    let refused = |reply: Reply| reply.fails(StatusCode::CONFLICT, "soulmates_other_stage");
    soulmates.stage("matching").await.ok();
    soulmates.stage("guessing").await.ok();
    // For somebody who still sees the stage before, this would be a step forward.
    refused(soulmates.stage_from("playing", "matching").await);
    for (names, _) in soulmates.forms().await {
        soulmates.form(&names[0], &[]).await.ok();
    }
    soulmates.stage("revealing").await.ok();
    refused(soulmates.stage_from("matching", "guessing").await);

    soulmates.reveal(1).await.ok();
    soulmates.reveal(3).await.ok();
    refused(soulmates.reveal_from(1, 2).await);
    refused(soulmates.reveal_from(1, 0).await);
    // Another helper did the same.
    soulmates.reveal_from(2, 3).await.ok();
    soulmates.stage_from("guessing", "revealing").await.ok();
    let board = soulmates.board().await.json();
    assert_eq!(
        (&board["stage"], &board["revealed"]),
        (&json!("revealing"), &json!(3))
    );
}

#[tokio::test]
async fn an_outdated_form_is_not_saved_for_another_team() {
    let soulmates = Soulmates::new(0).await;
    soulmates.post("/soulmates/draw").await.ok();
    let pairs = soulmates.pairs().await;
    let [a, a2] = &pairs[0];
    let refused = |reply: Reply| reply.fails(StatusCode::CONFLICT, "soulmates_other_stage");
    soulmates.stage("matching").await.ok();
    soulmates.stage("guessing").await.ok();
    let alone = [soulmates.team_of(a).await, soulmates.team_of(a2).await];

    // Another helper corrects that they found each other.
    soulmates.stage("matching").await.ok();
    soulmates.found(a, true).await.ok();
    soulmates.stage("guessing").await.ok();
    let together = soulmates.team_of(a).await;
    assert_eq!(together.len(), 2);
    for outdated in &alone {
        refused(soulmates.save_form(outdated, &[]).await);
    }
    assert_eq!(soulmates.game.app.count("soulmate_forms").await, 0);
    soulmates.save_form(&together, &[]).await.ok();

    // And the other way around.
    soulmates.stage("matching").await.ok();
    soulmates.found(a, false).await.ok();
    soulmates.stage("guessing").await.ok();
    refused(soulmates.save_form(&together, &[]).await);
    assert_eq!(soulmates.game.app.count("soulmate_forms").await, 0);
    for team in &alone {
        soulmates.save_form(team, &[]).await.ok();
    }
}

#[tokio::test]
async fn stand_ins_count_in_the_scores_and_absent_players_do_not() {
    let soulmates = Soulmates::new(0).await;
    soulmates.post("/soulmates/draw").await.ok();
    let pairs = soulmates.pairs().await;
    let [[a, a2], [b, b2], [c, c2]] = [&pairs[0], &pairs[1], &pairs[2]];
    for name in [a, b, c, c2] {
        soulmates.absent(name, true).await;
    }
    soulmates.stand_in(a2).await.ok();
    soulmates.stage("matching").await.ok();
    // Bram plays with a2, b2 is alone, and nobody is left of the third pair.
    let mut together = vec!["Bram".to_owned(), a2.clone()];
    together.sort();
    soulmates
        .found(b2, true)
        .await
        .fails(StatusCode::NOT_FOUND, "not_found");
    soulmates.found("Bram", true).await.ok();
    let mut teams = vec![(together, false), (vec![b2.clone()], false)];
    teams.sort();
    assert_eq!(soulmates.forms().await, teams);
    soulmates.stage("guessing").await.ok();
    soulmates.form(a2, &[b2]).await.ok();
    soulmates.form(b2, &["Bram"]).await.ok();
    soulmates.stage("revealing").await.ok();
    // Only half a pair takes part, so there is no bonus for a whole one.
    let reveal = soulmates.view().await["scoring"]["reveal"].clone();
    let scores: Vec<i64> = board_places(&reveal).iter().map(|place| place.1).collect();
    assert_eq!(scores, [29, 9]);

    // The game can still be deleted, with everything in it.
    let admin = soulmates.game.app.admin().await;
    let path = format!("/admin/games/{}", soulmates.game.dashboard_token().await);
    soulmates.game.app.delete(&path, &admin).await.ok();
    for table in ["soulmate_cards", "soulmate_forms", "soulmate_guesses"] {
        assert_eq!(soulmates.game.app.count(table).await, 0, "{table}");
    }
}

#[tokio::test]
async fn soulmates_cannot_end_without_players() {
    let soulmates = Soulmates::new(0).await;
    soulmates.post("/soulmates/draw").await.ok();
    for name in ["Anna", "Cees", "Daan", "Eva", "Fien", "Gijs"] {
        soulmates.absent(name, true).await;
    }
    soulmates
        .stage("matching")
        .await
        .fails(StatusCode::CONFLICT, "soulmates_nobody");
}

#[tokio::test]
async fn equal_scores_are_revealed_at_the_same_time() {
    let soulmates = Soulmates::new(0).await;
    soulmates.post("/soulmates/draw").await.ok();
    let [winner, _] = &soulmates.pairs().await[0];
    soulmates.stage("matching").await.ok();
    soulmates.found(winner, true).await.ok();
    soulmates.stage("guessing").await.ok();
    for (names, _) in soulmates.forms().await {
        soulmates.form(&names[0], &[]).await.ok();
    }
    soulmates.stage("revealing").await.ok();
    // Four share the second place, so everybody is in the finale.
    let steps = soulmates.board().await.json()["steps"].clone();
    assert_eq!(steps, 3);
    soulmates.reveal(1).await.ok();
    let board = soulmates.board().await.json();
    assert_eq!(board["finalists"].as_array().unwrap().len(), 5);
    assert_eq!(board["places"], json!([]));
    soulmates.reveal(2).await.ok();
    let ranks: Vec<u64> = board_places(&soulmates.board().await.json())
        .iter()
        .map(|place| place.0)
        .collect();
    assert_eq!(ranks, [1, 2, 2, 2, 2]);
}

/// The dashboard link opens nothing for helpers, and the other way around.
#[tokio::test]
async fn the_scores_need_the_link_of_the_dashboard() {
    let soulmates = Soulmates::new(0).await;
    let game = &soulmates.game;
    let dashboard = game.dashboard_token().await;
    let stage = json!({ "from": "playing", "stage": "matching" });
    for reply in [
        game.app.get("/dashboard/soulmates", &game.bram).await,
        game.app.put("/soulmates/stage", &dashboard, stage).await,
    ] {
        reply.fails(StatusCode::UNAUTHORIZED, "invalid_link");
    }
}

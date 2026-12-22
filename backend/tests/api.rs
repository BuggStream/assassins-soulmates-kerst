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
        let state = AppState::new(db.clone(), "kerst".into());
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

    async fn delete(&self, path: &str, token: &str) -> Reply {
        self.call(Method::DELETE, path, token, Value::Null).await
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
        let body = json!({ "text": "x", "targetId": null });
        game.app
            .patch(&path, &game.anna, body)
            .await
            .fails(StatusCode::NOT_FOUND, "not_found");
        game.app
            .delete(&path, &game.anna)
            .await
            .fails(StatusCode::NOT_FOUND, "not_found");
    }
    // Other moderators can correct and remove it.
    let path = format!("/missions/{hidden}");
    let body = json!({ "text": "beter", "targetId": game.id("Anna").await });
    game.app.patch(&path, &game.bram, body).await.ok();
    game.app.delete(&path, &game.bram).await.ok();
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
    game.app
        .patch(&path, &game.bram, json!({ "text": "x", "targetId": anna }))
        .await
        .fails(StatusCode::CONFLICT, "moderator_saw_mission");
    let cees = game.id("Cees").await;
    game.app
        .patch(&path, &game.bram, json!({ "text": "x", "targetId": cees }))
        .await
        .ok();
}

#[tokio::test]
async fn only_the_organiser_manages_players_and_sees_links() {
    let game = Game::new().await;
    let view = game.app.view(&game.bram).await;
    assert!(
        view["players"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p.get("token").is_none())
    );

    let cees = format!("/players/{}", game.id("Cees").await);
    for reply in [
        game.app
            .post("/players", &game.bram, json!({ "name": "Eva" }))
            .await,
        game.app
            .patch(&cees, &game.bram, json!({ "name": "Eva" }))
            .await,
        game.app.delete(&cees, &game.bram).await,
    ] {
        reply.fails(StatusCode::FORBIDDEN, "organiser_only");
    }

    game.app
        .post("/players", &game.anna, json!({ "name": "cees" }))
        .await
        .fails(StatusCode::CONFLICT, "name_taken");
    let anna = format!("/players/{}", game.id("Anna").await);
    game.app
        .delete(&anna, &game.anna)
        .await
        .fails(StatusCode::CONFLICT, "organiser_is_fixed");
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
        game.app.delete(&format!("/missions/{mission}"), eva).await,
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
        let codes = view["codes"].as_array().unwrap();
        let names: Vec<_> = codes
            .iter()
            .map(|c| c["player"].as_str().unwrap())
            .collect();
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
        view["codes"]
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
    reopen(&game.anna, "kerst 2026 ").await.ok();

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

use actix_web::{web, HttpRequest, HttpResponse, HttpMessage, Responder};
use serde::{Deserialize, Serialize};

use paperclip::actix::*;
use crate::db::{DbPool, models::Player};
use crate::middleware::auth::AuthenticatedUser;
use diesel::prelude::*;
use serde_json::json;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/players")
            .route("/me", web::get().to(get_current_player))
            .route("/me", web::put().to(update_current_player))
            .route("/me/password", web::put().to(change_password))
            .route("", web::get().to(get_all_players))
            .route("/search", web::get().to(search_players))
            .route("/{player_id}/calendar", web::get().to(get_calendar))
            .route("/{player_id}/role", web::patch().to(update_player_role)),
    );
}

#[derive(Serialize)]
pub struct PlayerProfile {
    pub player_id: i32,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub skill_level: Option<String>,
    pub role: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub leagues: Vec<PlayerLeagueInfo>,
    pub stats: PlayerStats,
}

#[derive(Serialize)]
pub struct PlayerLeagueInfo {
    pub league_id: String,
    pub role: Option<String>,
    pub singles_rating: Option<f64>,
    pub doubles_rating: Option<f64>,
    pub games_played: Option<i32>,
    pub wins: Option<i32>,
    pub losses: Option<i32>,
}

#[derive(Serialize)]
pub struct PlayerStats {
    pub total_matches: i64,
    pub total_wins: i64,
    pub total_leagues: i64,
}

pub async fn get_current_player(
    req: HttpRequest,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    // Try to get user from auth middleware
    let player_name = if let Some(auth_user) = req.extensions().get::<AuthenticatedUser>() {
        auth_user.0.name.clone()
    } else {
        return HttpResponse::Unauthorized().json(json!({
            "success": false,
            "message": "Not authenticated"
        }));
    };

    use crate::db::schema::players::dsl::*;
    use crate::db::schema::player_leagues;
    use crate::db::schema::matches;

    let player_result = players
        .filter(name.eq(&player_name))
        .first::<Player>(conn);

    match player_result {
        Ok(player) => {
            // Get leagues
            let leagues_data: Vec<(String, Option<String>, Option<f64>, Option<f64>, Option<i32>, Option<i32>, Option<i32>)> = player_leagues::table
                .filter(player_leagues::player_id.eq(&player_name))
                .select((
                    player_leagues::league_id,
                    player_leagues::role,
                    player_leagues::singles_rating,
                    player_leagues::doubles_rating,
                    player_leagues::games_played,
                    player_leagues::wins,
                    player_leagues::losses,
                ))
                .load(conn)
                .unwrap_or_default();

            let league_infos: Vec<PlayerLeagueInfo> = leagues_data.into_iter().map(|(lid, r, sr, dr, gp, w, l)| {
                PlayerLeagueInfo { league_id: lid, role: r, singles_rating: sr, doubles_rating: dr, games_played: gp, wins: w, losses: l }
            }).collect();

            // Get stats
            let total_matches: i64 = matches::table
                .filter(
                    matches::player1_id.eq(&player_name)
                    .or(matches::player2_id.eq(&player_name))
                )
                .count()
                .get_result(conn)
                .unwrap_or(0);

            let total_wins: i64 = matches::table
                .filter(matches::winner_id.eq(&player_name))
                .count()
                .get_result(conn)
                .unwrap_or(0);

            let total_leagues: i64 = player_leagues::table
                .filter(player_leagues::player_id.eq(&player_name))
                .count()
                .get_result(conn)
                .unwrap_or(0);

            let profile = PlayerProfile {
                player_id: player.player_id,
                name: player.name,
                email: player.email,
                phone: player.phone,
                skill_level: player.skill_level,
                role: player.role,
                created_at: player.created_at,
                leagues: league_infos,
                stats: PlayerStats { total_matches, total_wins, total_leagues },
            };

            HttpResponse::Ok().json(json!({
                "success": true,
                "data": profile
            }))
        },
        Err(_) => HttpResponse::NotFound().json(json!({
            "success": false,
            "message": "Player not found"
        }))
    }
}

#[derive(Deserialize)]
pub struct UpdatePlayerInput {
    pub name: Option<String>,
    pub phone: Option<String>,
    pub skill_level: Option<String>,
}

pub async fn update_current_player(
    req: HttpRequest,
    item: web::Json<UpdatePlayerInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    let player_name = if let Some(auth_user) = req.extensions().get::<AuthenticatedUser>() {
        auth_user.0.name.clone()
    } else {
        return HttpResponse::Unauthorized().json(json!({
            "success": false,
            "message": "Not authenticated"
        }));
    };

    use crate::db::schema::players::dsl::*;

    if let Some(ref new_phone) = item.phone {
        let _ = diesel::update(players.filter(name.eq(&player_name)))
            .set(phone.eq(new_phone))
            .execute(conn);
    }

    if let Some(ref new_skill) = item.skill_level {
        let _ = diesel::update(players.filter(name.eq(&player_name)))
            .set(skill_level.eq(new_skill))
            .execute(conn);
    }

    HttpResponse::Ok().json(json!({
        "success": true,
        "message": "Profile updated successfully"
    }))
}

#[derive(Deserialize)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

pub async fn change_password(
    req: HttpRequest,
    item: web::Json<ChangePasswordInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    let player_name = if let Some(auth_user) = req.extensions().get::<AuthenticatedUser>() {
        auth_user.0.name.clone()
    } else {
        return HttpResponse::Unauthorized().json(json!({
            "success": false,
            "message": "Not authenticated"
        }));
    };

    use crate::db::schema::players::dsl::*;
    use bcrypt::*;

    let player_result = players
        .filter(name.eq(&player_name))
        .first::<Player>(conn);

    match player_result {
        Ok(player) => {
            match verify(&item.current_password, &player.password) {
                Ok(true) => {
                    match hash(&item.new_password, DEFAULT_COST) {
                        Ok(hashed) => {
                            let _ = diesel::update(players.filter(name.eq(&player_name)))
                                .set(password.eq(&hashed))
                                .execute(conn);
                            HttpResponse::Ok().json(json!({
                                "success": true,
                                "message": "Password changed successfully"
                            }))
                        },
                        Err(_) => HttpResponse::InternalServerError().json(json!({
                            "success": false,
                            "message": "Failed to hash password"
                        }))
                    }
                },
                _ => HttpResponse::BadRequest().json(json!({
                    "success": false,
                    "message": "Current password is incorrect"
                }))
            }
        },
        Err(_) => HttpResponse::NotFound().json(json!({
            "success": false,
            "message": "Player not found"
        }))
    }
}

#[api_v2_operation]
pub async fn get_all_players(pool: web::Data<DbPool>) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;

    match players.load::<Player>(conn) {
        Ok(all_players) => HttpResponse::Ok().json(all_players),
        Err(_) => HttpResponse::InternalServerError().json("Failed to fetch players")
    }
}

#[api_v2_operation]
pub async fn search_players(
    query: web::Query<SearchQuery>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;

    let search_pattern = format!("%{}%", query.name.to_lowercase());

    match players
        .filter(name.ilike(&search_pattern))
        .load::<Player>(conn)
    {
        Ok(found_players) => HttpResponse::Ok().json(found_players),
        Err(_) => HttpResponse::InternalServerError().json("Failed to search players")
    }
}

#[derive(Deserialize, Apiv2Schema)]
pub struct SearchQuery {
    name: String,
}

pub async fn get_calendar(path: web::Path<i32>) -> impl Responder {
    HttpResponse::Ok().json("Player calendar data")
}

#[derive(Deserialize, Apiv2Schema)]
pub struct UpdateRoleInput {
    pub role: String,
}

#[api_v2_operation]
pub async fn update_player_role(
    path: web::Path<String>,
    item: web::Json<UpdateRoleInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let playername = path.into_inner();
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;

    match diesel::update(players)
        .filter(name.eq(&playername))
        .set(role.eq(&item.role))
        .execute(conn)
    {
        Ok(_) => HttpResponse::Ok().json("Role updated successfully"),
        Err(error) => {
            println!("Failed to update role: {:?}", error);
            HttpResponse::InternalServerError().json("Failed to update role")
        }
    }
}

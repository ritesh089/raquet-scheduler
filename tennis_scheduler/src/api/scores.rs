use actix_web::{web, HttpResponse, Responder};
use paperclip::actix::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use crate::db::DbPool;
use diesel::prelude::*;

#[derive(Deserialize, Apiv2Schema)]
pub struct ScoreInput {
    pub set1_player1_games: i32,
    pub set1_player2_games: i32,
    pub set2_player1_games: Option<i32>,
    pub set2_player2_games: Option<i32>,
    pub set3_player1_games: Option<i32>,
    pub set3_player2_games: Option<i32>,
}

#[derive(Serialize)]
pub struct RankingEntry {
    pub player_id: String,
    pub name: String,
    pub rating: f64,
    pub games_played: i32,
    pub wins: i32,
    pub losses: i32,
    pub win_rate: f64,
}

// Submit match score and update rankings
#[api_v2_operation]
pub async fn submit_score(
    match_id: web::Path<i32>,
    score_data: web::Json<ScoreInput>,
    pool: web::Data<DbPool>,
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");
    
    use crate::db::schema::matches::dsl::*;
    
    // Get the match
    let match_result: Result<crate::db::models::Match, _> = matches
        .find(*match_id)
        .first(conn);
    
    let match_data = match match_result {
        Ok(m) => m,
        Err(_) => return HttpResponse::NotFound().json(json!({
            "success": false,
            "message": "Match not found"
        }))
    };
    
    // Determine winner
    let mut player1_sets = 0;
    let mut player2_sets = 0;
    
    if score_data.set1_player1_games > score_data.set1_player2_games {
        player1_sets += 1;
    } else {
        player2_sets += 1;
    }
    
    if let (Some(s2p1), Some(s2p2)) = (score_data.set2_player1_games, score_data.set2_player2_games) {
        if s2p1 > s2p2 {
            player1_sets += 1;
        } else {
            player2_sets += 1;
        }
    }
    
    if let (Some(s3p1), Some(s3p2)) = (score_data.set3_player1_games, score_data.set3_player2_games) {
        if s3p1 > s3p2 {
            player1_sets += 1;
        } else {
            player2_sets += 1;
        }
    }
    
    let winner = if player1_sets > player2_sets {
        match_data.player1_id.clone()
    } else {
        match_data.player2_id.clone()
    };
    
    // Build score string
    let mut score_str = format!("{}-{}", score_data.set1_player1_games, score_data.set1_player2_games);
    if let (Some(s2p1), Some(s2p2)) = (score_data.set2_player1_games, score_data.set2_player2_games) {
        score_str = format!("{}, {}-{}", score_str, s2p1, s2p2);
    }
    if let (Some(s3p1), Some(s3p2)) = (score_data.set3_player1_games, score_data.set3_player2_games) {
        score_str = format!("{}, {}-{}", score_str, s3p1, s3p2);
    }
    
    // Update match with score
    let update_result = diesel::update(matches.find(*match_id))
        .set((
            set1_player1_games.eq(score_data.set1_player1_games),
            set1_player2_games.eq(score_data.set1_player2_games),
            set2_player1_games.eq(score_data.set2_player1_games),
            set2_player2_games.eq(score_data.set2_player2_games),
            set3_player1_games.eq(score_data.set3_player1_games),
            set3_player2_games.eq(score_data.set3_player2_games),
            winner_id.eq(&winner),
            score.eq(Some(score_str.clone())),
            status.eq("Completed"),
            completed_at.eq(Some(chrono::Local::now().naive_local())),
        ))
        .execute(conn);
    
    match update_result {
        Ok(_) => {
            // Update rankings (call separate function)
            if let (Some(p1), Some(p2)) = (match_data.player1_id.as_ref(), match_data.player2_id.as_ref()) {
                let _ = update_player_ratings(
                    conn,
                    p1,
                    p2,
                    &match_data.league_id,
                    player1_sets > player2_sets,
                    match_data.match_type == "Singles"
                );
            }
            
            HttpResponse::Ok().json(json!({
                "success": true,
                "message": "Score submitted and rankings updated",
                "winner": winner,
                "score": score_str
            }))
        },
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "success": false,
            "message": "Failed to update match score",
            "error": format!("{:?}", e)
        }))
    }
}

// Get league leaderboard
#[api_v2_operation]
pub async fn get_leaderboard(
    league_id_param: web::Path<String>,
    match_type: web::Query<std::collections::HashMap<String, String>>,
    pool: web::Data<DbPool>,
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");
    
    use crate::db::schema::player_leagues::dsl::*;
    use crate::db::schema::players;
    
    let is_singles = match_type.get("type").map(|s| s.as_str()) != Some("doubles");
    
    let results: Result<Vec<(String, String, Option<f64>, Option<f64>, Option<i32>, Option<i32>, Option<i32>)>, _> = player_leagues
        .inner_join(players::table.on(players::name.eq(player_id)))
        .filter(league_id.eq(league_id_param.as_str()))
        .select((
            player_id,
            players::name,
            singles_rating,
            doubles_rating,
            games_played,
            wins,
            losses,
        ))
        .load(conn);
    
    match results {
        Ok(data) => {
            let mut leaderboard: Vec<RankingEntry> = data.into_iter().map(|(pid, name, singles_r, doubles_r, played, w, l)| {
                let rating = if is_singles { singles_r.unwrap_or(1500.0) } else { doubles_r.unwrap_or(1500.0) };
                RankingEntry {
                    player_id: pid,
                    name,
                    rating,
                    games_played: played.unwrap_or(0),
                    wins: w.unwrap_or(0),
                    losses: l.unwrap_or(0),
                    win_rate: if played.unwrap_or(0) > 0 { (w.unwrap_or(0) as f64 / played.unwrap_or(1) as f64) * 100.0 } else { 0.0 },
                }
            }).collect();
            
            // Sort by rating descending
            leaderboard.sort_by(|a, b| b.rating.partial_cmp(&a.rating).unwrap_or(std::cmp::Ordering::Equal));
            
            HttpResponse::Ok().json(json!({
                "success": true,
                "leaderboard": leaderboard,
                "match_type": if is_singles { "singles" } else { "doubles" }
            }))
        },
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "success": false,
            "message": "Failed to fetch leaderboard",
            "error": format!("{:?}", e)
        }))
    }
}

// Elo rating calculation
fn calculate_elo_change(rating1: f64, rating2: f64, did_win: bool, k_factor: f64) -> f64 {
    let expected_score = 1.0 / (1.0 + 10_f64.powf((rating2 - rating1) / 400.0));
    let actual_score = if did_win { 1.0 } else { 0.0 };
    k_factor * (actual_score - expected_score)
}

fn update_player_ratings(
    conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>,
    player1_id: &str,
    player2_id: &str,
    league: &str,
    player1_won: bool,
    is_singles: bool,
) -> Result<(), diesel::result::Error> {
    use crate::db::schema::player_leagues::dsl::*;
    
    // Get current ratings
    let p1_data: (Option<f64>, Option<f64>, Option<i32>, Option<i32>, Option<i32>) = player_leagues
        .filter(player_id.eq(player1_id))
        .filter(league_id.eq(league))
        .select((singles_rating, doubles_rating, games_played, wins, losses))
        .first(conn)?;
    
    let p2_data: (Option<f64>, Option<f64>, Option<i32>, Option<i32>, Option<i32>) = player_leagues
        .filter(player_id.eq(player2_id))
        .filter(league_id.eq(league))
        .select((singles_rating, doubles_rating, games_played, wins, losses))
        .first(conn)?;
    
    let (p1_singles, p1_doubles, p1_games, p1_wins, p1_losses) = (
        p1_data.0.unwrap_or(1500.0),
        p1_data.1.unwrap_or(1500.0),
        p1_data.2.unwrap_or(0),
        p1_data.3.unwrap_or(0),
        p1_data.4.unwrap_or(0),
    );
    
    let (p2_singles, p2_doubles, p2_games, p2_wins, p2_losses) = (
        p2_data.0.unwrap_or(1500.0),
        p2_data.1.unwrap_or(1500.0),
        p2_data.2.unwrap_or(0),
        p2_data.3.unwrap_or(0),
        p2_data.4.unwrap_or(0),
    );
    
    let (p1_rating, p2_rating) = if is_singles {
        (p1_singles, p2_singles)
    } else {
        (p1_doubles, p2_doubles)
    };
    
    // K-factor based on games played
    let k1 = if p1_games < 10 { 40.0 } else if p1_games < 30 { 30.0 } else { 20.0 };
    let k2 = if p2_games < 10 { 40.0 } else if p2_games < 30 { 30.0 } else { 20.0 };
    
    let p1_change = calculate_elo_change(p1_rating, p2_rating, player1_won, k1);
    let p2_change = calculate_elo_change(p2_rating, p1_rating, !player1_won, k2);
    
    let new_p1_rating = p1_rating + p1_change;
    let new_p2_rating = p2_rating + p2_change;
    
    // Update player 1
    if is_singles {
        diesel::update(player_leagues
            .filter(player_id.eq(player1_id))
            .filter(league_id.eq(league)))
            .set((
                singles_rating.eq(new_p1_rating),
                games_played.eq(p1_games + 1),
                wins.eq(if player1_won { p1_wins + 1 } else { p1_wins }),
                losses.eq(if player1_won { p1_losses } else { p1_losses + 1 }),
            ))
            .execute(conn)?;
    } else {
        diesel::update(player_leagues
            .filter(player_id.eq(player1_id))
            .filter(league_id.eq(league)))
            .set((
                doubles_rating.eq(new_p1_rating),
                games_played.eq(p1_games + 1),
                wins.eq(if player1_won { p1_wins + 1 } else { p1_wins }),
                losses.eq(if player1_won { p1_losses } else { p1_losses + 1 }),
            ))
            .execute(conn)?;
    }
    
    // Update player 2
    if is_singles {
        diesel::update(player_leagues
            .filter(player_id.eq(player2_id))
            .filter(league_id.eq(league)))
            .set((
                singles_rating.eq(new_p2_rating),
                games_played.eq(p2_games + 1),
                wins.eq(if !player1_won { p2_wins + 1 } else { p2_wins }),
                losses.eq(if !player1_won { p2_losses } else { p2_losses + 1 }),
            ))
            .execute(conn)?;
    } else {
        diesel::update(player_leagues
            .filter(player_id.eq(player2_id))
            .filter(league_id.eq(league)))
            .set((
                doubles_rating.eq(new_p2_rating),
                games_played.eq(p2_games + 1),
                wins.eq(if !player1_won { p2_wins + 1 } else { p2_wins }),
                losses.eq(if !player1_won { p2_losses } else { p2_losses + 1 }),
            ))
            .execute(conn)?;
    }
    
    Ok(())
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/scores")
            .route("/{match_id}", web::post().to(submit_score))
    )
    .service(
        web::scope("/leaderboard")
            .route("/{league_id}", web::get().to(get_leaderboard))
    );
}


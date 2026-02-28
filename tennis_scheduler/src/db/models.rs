use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use diesel::prelude::*;


#[derive(Queryable, Serialize, Deserialize)]
pub struct Player {
    pub player_id: i32,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub password: String,
    pub skill_level: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub email_verified: Option<bool>,
    pub verification_token: Option<String>,
    pub verification_token_expires_at: Option<NaiveDateTime>,
}

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name = crate::db::schema::leagues)]
pub struct League {
    pub league_id: i32,
    pub league_name: String,
    pub description: Option<String>,
    pub skill_level: Option<String>,
    pub created_by: String,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub is_public: Option<bool>,
}

#[derive(Queryable, Serialize, Deserialize)]
pub struct LeaguePlayer {
    pub league_id: i32,
    pub player_id: i32,
    pub singles_ranking: Option<i32>,
    pub doubles_ranking: Option<i32>,
    pub role: String,  // app role: "admin", "user", etc.
    pub league_role: String,  // league role: "manager" or "player"
    pub joined_at: chrono::NaiveDateTime,
}

#[derive(Queryable, Serialize, Deserialize)]
pub struct Appointment {
    pub appointment_id: i32,
    pub requester_id: i32,
    pub opponent_id: i32,
    pub league_id: Option<i32>,
    pub start_time: NaiveDateTime,
    pub end_time: NaiveDateTime,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::leagues)]
pub struct NewLeague {
    pub league_name: String,
    pub description: Option<String>,
    pub skill_level: Option<String>,
    pub created_by: String,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub is_public: Option<bool>,
}


#[derive(Queryable, Insertable, Serialize, Deserialize, Clone, Selectable)]
#[diesel(table_name = crate::db::schema::matches)]
pub struct Match {
    pub id: i32,
    pub match_type: String,
    pub player1_id: Option<String>,
    pub player2_id: Option<String>,
    pub league_id: String,
    pub team1_player1_id: Option<String>,
    pub team1_player2_id: Option<String>,
    pub team2_player1_id: Option<String>,
    pub team2_player2_id: Option<String>,
    pub datetime: String,
    pub location: String,
    pub score: Option<String>,
    pub winner_id: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: Option<chrono::NaiveDateTime>,
    pub set1_player1_games: Option<i32>,
    pub set1_player2_games: Option<i32>,
    pub set2_player1_games: Option<i32>,
    pub set2_player2_games: Option<i32>,
    pub set3_player1_games: Option<i32>,
    pub set3_player2_games: Option<i32>,
    pub completed_at: Option<chrono::NaiveDateTime>,
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = crate::db::schema::matches)]
pub struct NewMatch {
    pub match_type: String,
    pub player1_id: Option<String>,
    pub player2_id: Option<String>,
    pub league_id: String,
    pub team1_player1_id: Option<String>,
    pub team1_player2_id: Option<String>,
    pub team2_player1_id: Option<String>,
    pub team2_player2_id: Option<String>,
    pub datetime: String,
    pub location: String,
    pub score: Option<String>,
    pub winner_id: Option<String>,
    pub status: String,
    pub notes: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateMatchInput {
    pub date: Option<String>,
    pub time: Option<String>,
    pub location: Option<String>,
    pub score: Option<String>,
    pub winner_id: Option<i32>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

#[derive(Queryable, Serialize, Deserialize)]
pub struct LeagueJoinRequest {
    pub request_id: i32,
    pub league_id: String,
    pub player_id: String,
    pub description: Option<String>,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub notes: Option<String>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::league_join_requests)]
pub struct NewLeagueJoinRequest {
    pub league_id: String,
    pub player_id: String,
    pub description: Option<String>,
    pub notes: Option<String>,
}

#[derive(Queryable, Serialize, Deserialize)]
pub struct PasswordResetToken {
    pub id: i32,
    pub player_id: i32,
    pub token: String,
    pub expires_at: NaiveDateTime,
    pub used: Option<bool>,
    pub created_at: Option<NaiveDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::password_reset_tokens)]
pub struct NewPasswordResetToken {
    pub player_id: i32,
    pub token: String,
    pub expires_at: NaiveDateTime,
}






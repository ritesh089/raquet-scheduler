// @generated automatically by Diesel CLI.

diesel::table! {
    appointment (appointment_id) {
        appointment_id -> Int4,
        #[max_length = 50]
        requester_id -> Varchar,
        #[max_length = 50]
        opponent_id -> Varchar,
        #[max_length = 50]
        league_id -> Nullable<Varchar>,
        start_time -> Timestamp,
        end_time -> Timestamp,
        #[max_length = 20]
        status -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    league_join_requests (request_id) {
        request_id -> Int4,
        #[max_length = 50]
        league_id -> Varchar,
        #[max_length = 50]
        player_id -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 20]
        status -> Varchar,
        created_at -> Timestamp,
        notes -> Nullable<Text>,
    }
}

diesel::table! {
    leagues (league_name) {
        league_id -> Int4,
        #[max_length = 50]
        league_name -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 50]
        skill_level -> Nullable<Varchar>,
        #[max_length = 50]
        created_by -> Varchar,
        created_at -> Nullable<Timestamp>,
        is_public -> Nullable<Bool>,
    }
}

diesel::table! {
    match_history (history_id) {
        history_id -> Int4,
        match_id -> Nullable<Int4>,
        #[max_length = 50]
        player_id -> Nullable<Varchar>,
        rating_before -> Nullable<Float8>,
        rating_after -> Nullable<Float8>,
        rating_change -> Nullable<Float8>,
        #[max_length = 10]
        match_result -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    matches (id) {
        id -> Int4,
        #[max_length = 50]
        match_type -> Varchar,
        player1_id -> Nullable<Text>,
        player2_id -> Nullable<Text>,
        league_id -> Text,
        team1_player1_id -> Nullable<Text>,
        team1_player2_id -> Nullable<Text>,
        team2_player1_id -> Nullable<Text>,
        team2_player2_id -> Nullable<Text>,
        datetime -> Text,
        location -> Text,
        score -> Nullable<Text>,
        winner_id -> Nullable<Text>,
        status -> Text,
        notes -> Nullable<Text>,
        created_at -> Nullable<Timestamp>,
        set1_player1_games -> Nullable<Int4>,
        set1_player2_games -> Nullable<Int4>,
        set2_player1_games -> Nullable<Int4>,
        set2_player2_games -> Nullable<Int4>,
        set3_player1_games -> Nullable<Int4>,
        set3_player2_games -> Nullable<Int4>,
        completed_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    notifications (notification_id) {
        notification_id -> Int4,
        #[max_length = 50]
        player_id -> Varchar,
        #[sql_name = "type"]
        #[max_length = 50]
        type_ -> Varchar,
        #[max_length = 255]
        title -> Varchar,
        message -> Nullable<Text>,
        #[max_length = 50]
        related_entity_type -> Nullable<Varchar>,
        #[max_length = 50]
        related_entity_id -> Nullable<Varchar>,
        is_read -> Nullable<Bool>,
        created_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    password_reset_tokens (id) {
        id -> Int4,
        player_id -> Int4,
        token -> Text,
        expires_at -> Timestamp,
        used -> Nullable<Bool>,
        created_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    player_leagues (player_id, league_id) {
        #[max_length = 50]
        player_id -> Varchar,
        #[max_length = 50]
        league_id -> Varchar,
        #[max_length = 20]
        role -> Nullable<Varchar>,
        joined_at -> Nullable<Timestamp>,
        singles_ranking -> Nullable<Int4>,
        doubles_ranking -> Nullable<Int4>,
        singles_rating -> Nullable<Float8>,
        doubles_rating -> Nullable<Float8>,
        games_played -> Nullable<Int4>,
        wins -> Nullable<Int4>,
        losses -> Nullable<Int4>,
    }
}

diesel::table! {
    players (player_id) {
        player_id -> Int4,
        #[max_length = 100]
        name -> Varchar,
        #[max_length = 100]
        email -> Varchar,
        #[max_length = 100]
        phone -> Nullable<Varchar>,
        #[max_length = 50]
        role -> Nullable<Varchar>,
        #[max_length = 255]
        password -> Varchar,
        #[max_length = 50]
        skill_level -> Nullable<Varchar>,
        created_at -> Nullable<Timestamp>,
        email_verified -> Nullable<Bool>,
        verification_token -> Nullable<Text>,
        verification_token_expires_at -> Nullable<Timestamp>,
    }
}

diesel::joinable!(appointment -> leagues (league_id));
diesel::joinable!(match_history -> matches (match_id));
diesel::joinable!(password_reset_tokens -> players (player_id));
diesel::joinable!(player_leagues -> leagues (league_id));

diesel::allow_tables_to_appear_in_same_query!(
    appointment,
    league_join_requests,
    leagues,
    match_history,
    matches,
    notifications,
    password_reset_tokens,
    player_leagues,
    players,
);

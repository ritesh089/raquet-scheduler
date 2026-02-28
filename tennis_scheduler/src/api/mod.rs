use actix_web::web;
use crate::middleware::auth::Authentication;

mod auth;
mod appointments;
mod leagues;
mod players;
mod matches;
mod scores;
pub mod notifications;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .wrap(Authentication)
            // Public routes (no auth required)
            .service(web::resource("/register").route(web::post().to(auth::register)))
            .service(web::resource("/login").route(web::post().to(auth::login)))
            .service(web::resource("/auth/set-password").route(web::post().to(auth::set_password)))
            .service(web::resource("/auth/forgot-password").route(web::post().to(auth::forgot_password)))
            .service(web::resource("/auth/reset-password").route(web::post().to(auth::reset_password)))
            // Public read-only league endpoints
            .service(
                web::scope("/leagues")
                    .route("", web::get().to(leagues::search_leagues))
                    .route("/{league_id}", web::get().to(leagues::get_league_by_name))
                    .route("/{league_id}/players", web::get().to(leagues::get_league_players))
                    .route("/{league_id}/players/{player_name}/role", web::get().to(leagues::get_player_league_role))
                    // Protected league endpoints
                    .route("", web::post().to(leagues::create_league))
                    .route("/{league_id}/join", web::post().to(leagues::join_league))
                    .route("/{league_id}/leave", web::post().to(leagues::leave_league))
                    .route("/{league_id}/join-requests", web::post().to(leagues::create_join_request))
                    .route("/{league_id}/join-requests", web::get().to(leagues::get_league_join_requests))
                    .route("/{league_id}/join-requests/{request_id}", web::patch().to(leagues::update_join_request_status))
                    .service(
                        web::resource("/{league_id}/members/{player_id}")
                            .route(web::put().to(leagues::update_member_role))
                    )
                    .route("/{league_id}", web::put().to(leagues::update_league))
                    .route("/{league_id}", web::delete().to(leagues::delete_league))
            )
            .configure(players::init_routes)
            .configure(appointments::init_routes)
            .configure(matches::init_routes)
            .configure(scores::init_routes)
            .configure(notifications::init_routes)
            // Stats endpoint (public)
            .route("/stats", web::get().to(leagues::get_stats))
    );
}

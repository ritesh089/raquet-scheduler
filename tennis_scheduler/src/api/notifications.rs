use actix_web::{web, HttpRequest, HttpResponse, HttpMessage, Responder};
use serde::Deserialize;
use serde_json::json;
use crate::db::DbPool;
use crate::middleware::auth::AuthenticatedUser;
use diesel::prelude::*;

#[derive(Deserialize)]
pub struct MarkReadInput {
    pub notification_ids: Option<Vec<i32>>,
    pub mark_all: Option<bool>,
}

pub async fn get_notifications(
    req: HttpRequest,
    pool: web::Data<DbPool>,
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

    use crate::db::schema::notifications::dsl::*;

    let results: Result<Vec<(i32, String, String, String, Option<String>, Option<String>, Option<String>, Option<bool>, Option<chrono::NaiveDateTime>)>, _> = notifications
        .filter(player_id.eq(&player_name))
        .order(created_at.desc())
        .select((
            notification_id,
            player_id,
            type_,
            title,
            message,
            related_entity_type,
            related_entity_id,
            is_read,
            created_at,
        ))
        .limit(50)
        .load(conn);

    match results {
        Ok(data) => {
            let notifs: Vec<serde_json::Value> = data.into_iter().map(|(nid, pid, typ, ttl, msg, ret, rei, read, cat)| {
                json!({
                    "notification_id": nid,
                    "player_id": pid,
                    "type": typ,
                    "title": ttl,
                    "message": msg,
                    "related_entity_type": ret,
                    "related_entity_id": rei,
                    "is_read": read.unwrap_or(false),
                    "created_at": cat,
                })
            }).collect();

            let unread_count = notifs.iter().filter(|n| !n["is_read"].as_bool().unwrap_or(true)).count();

            HttpResponse::Ok().json(json!({
                "success": true,
                "notifications": notifs,
                "unread_count": unread_count,
            }))
        },
        Err(e) => {
            eprintln!("Failed to fetch notifications: {:?}", e);
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Failed to fetch notifications"
            }))
        }
    }
}

pub async fn mark_notifications_read(
    req: HttpRequest,
    item: web::Json<MarkReadInput>,
    pool: web::Data<DbPool>,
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

    use crate::db::schema::notifications::dsl::*;

    if item.mark_all.unwrap_or(false) {
        let _ = diesel::update(notifications.filter(player_id.eq(&player_name)))
            .set(is_read.eq(true))
            .execute(conn);
    } else if let Some(ref ids) = item.notification_ids {
        let _ = diesel::update(
            notifications
                .filter(player_id.eq(&player_name))
                .filter(notification_id.eq_any(ids))
        )
            .set(is_read.eq(true))
            .execute(conn);
    }

    HttpResponse::Ok().json(json!({
        "success": true,
        "message": "Notifications marked as read"
    }))
}

// Helper function to create a notification (called from other handlers)
pub fn create_notification(
    conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>,
    target_player: &str,
    notif_type: &str,
    notif_title: &str,
    notif_message: Option<&str>,
    entity_type: Option<&str>,
    entity_id: Option<&str>,
) {
    use crate::db::schema::notifications::dsl::*;

    let _ = diesel::insert_into(notifications)
        .values((
            player_id.eq(target_player),
            type_.eq(notif_type),
            title.eq(notif_title),
            message.eq(notif_message),
            related_entity_type.eq(entity_type),
            related_entity_id.eq(entity_id),
            is_read.eq(false),
        ))
        .execute(conn);
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/notifications")
            .route("", web::get().to(get_notifications))
            .route("/read", web::patch().to(mark_notifications_read))
    );
}

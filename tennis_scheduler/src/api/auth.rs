use actix_web::{web, HttpResponse, Responder};
use paperclip::actix::*;
use serde::Deserialize;
use serde_json::json;
use crate::db::{DbPool, models::{Player, NewPasswordResetToken}};
use crate::utils::jwt::generate_token;
use crate::utils::email::EmailService;
use chrono::{Duration, Utc};
use rand::Rng;


#[derive(Deserialize, Apiv2Schema)]
pub struct RegisterInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub skill_level: Option<String>,
    pub role: Option<String>,
    pub phone: Option<String>,
}

#[api_v2_operation]
pub async fn register(
    item: web::Json<RegisterInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;
    use diesel::prelude::*;
    use chrono::Local;

    // Check if email already exists
    let existing_user = players
        .filter(email.eq(&item.email))
        .first::<Player>(conn)
        .optional();

    match existing_user {
        Ok(Some(_)) => {
            return HttpResponse::BadRequest().json(json!({
                "success": false,
                "message": "Email already registered"
            }));
        },
        Ok(None) => {},
        Err(_) => {
            return HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Database error"
            }));
        }
    }

    // Generate verification token
    let token: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(64)
        .map(char::from)
        .collect();

    let token_expires = (Utc::now() + Duration::hours(24)).naive_utc();
    
    // Create temporary password (user will set their own via email link)
    let temp_password = format!("TEMP_{}", uuid::Uuid::new_v4());

    match diesel::insert_into(players)
        .values((
            name.eq(&item.name),
            email.eq(&item.email), 
            password.eq(&temp_password),
            skill_level.eq(&item.skill_level),
            role.eq(item.role.clone().or(Some("player".to_string()))),
            phone.eq(&item.phone),
            created_at.eq(Local::now().naive_local()),
            email_verified.eq(false),
            verification_token.eq(&token),
            verification_token_expires_at.eq(token_expires)
        ))
        .execute(conn)
    {
        Ok(_) => {
            // Send verification email
            let email_service = EmailService::new();
            match email_service.send_verification_email(&item.email, &item.name, &token) {
                Ok(_) => {
                    HttpResponse::Created().json(json!({
                        "success": true,
                        "message": "Registration successful! Please check your email to set your password."
                    }))
                },
                Err(e) => {
                    eprintln!("Failed to send verification email: {}", e);
                    HttpResponse::Created().json(json!({
                        "success": true,
                        "message": "Registration successful! Please check your email to set your password.",
                        "warning": "Email delivery may be delayed"
                    }))
                }
            }
        },
        Err(error) => {
            eprintln!("Failed to register user: {:?}", error);
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Failed to register user"
            }))
        }
    }
}

#[derive(Deserialize, Apiv2Schema)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[api_v2_operation]
pub async fn login(
    item: web::Json<LoginInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;
    use diesel::prelude::*;
    use bcrypt::*;

    // Find user by email
    let user_result = players
        .filter(email.eq(&item.email))
        .first::<Player>(conn);

    match user_result {
        Ok(user) => {
            // Verify password
            match verify(&item.password, &user.password) {
                Ok(valid) => {
                    if valid {
                        // Generate JWT token
                        let role_str = user.role.as_deref().unwrap_or("player");
                        match generate_token(user.player_id, &user.name, &user.email, role_str) {
                            Ok(token) => {
                                let response = json!({
                                    "success": true,
                                    "message": "Login successful",
                                    "data": {
                                        "token": token,
                                        "user_id": user.name,
                                        "player_id": user.player_id,
                                        "email": user.email,
                                        "role": role_str,
                                    }
                                });
                                HttpResponse::Ok().json(response)
                            },
                            Err(_) => HttpResponse::InternalServerError().json(json!({
                                "success": false,
                                "message": "Error generating token"
                            }))
                        }
                    } else {
                        HttpResponse::Unauthorized().json(json!({
                            "success": false,
                            "message": "Invalid credentials"
                        }))
                    }
                },
                Err(_) => HttpResponse::InternalServerError().json(json!({
                    "success": false,
                    "message": "Error verifying password"
                }))
            }
        },
        Err(_) => HttpResponse::Unauthorized().json(json!({
            "success": false,
            "message": "Invalid credentials"
        }))
    }
}

#[derive(Deserialize, Apiv2Schema)]
pub struct SetPasswordInput {
    pub token: String,
    pub password: String,
}

#[api_v2_operation]
pub async fn set_password(
    item: web::Json<SetPasswordInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;
    use diesel::prelude::*;
    use bcrypt::*;

    // Find user by verification token
    let user_result = players
        .filter(verification_token.eq(&item.token))
        .first::<Player>(conn)
        .optional();

    match user_result {
        Ok(Some(user)) => {
            // Check if token is expired
            if let Some(expires_at) = user.verification_token_expires_at {
                if expires_at < Utc::now().naive_utc() {
                    return HttpResponse::BadRequest().json(json!({
                        "success": false,
                        "message": "Verification token has expired"
                    }));
                }
            } else {
                return HttpResponse::BadRequest().json(json!({
                    "success": false,
                    "message": "Invalid verification token"
                }));
            }

            // Hash the new password
            let hashed_password = match hash(&item.password, DEFAULT_COST) {
                Ok(h) => h,
                Err(_) => {
                    return HttpResponse::InternalServerError().json(json!({
                        "success": false,
                        "message": "Failed to hash password"
                    }));
                }
            };

            // Update user password and mark email as verified
            match diesel::update(players.filter(player_id.eq(user.player_id)))
                .set((
                    password.eq(&hashed_password),
                    email_verified.eq(true),
                    verification_token.eq::<Option<String>>(None),
                    verification_token_expires_at.eq::<Option<chrono::NaiveDateTime>>(None)
                ))
                .execute(conn)
            {
                Ok(_) => HttpResponse::Ok().json(json!({
                    "success": true,
                    "message": "Password set successfully! You can now login."
                })),
                Err(e) => {
                    eprintln!("Failed to update password: {:?}", e);
                    HttpResponse::InternalServerError().json(json!({
                        "success": false,
                        "message": "Failed to update password"
                    }))
                }
            }
        },
        Ok(None) => HttpResponse::BadRequest().json(json!({
            "success": false,
            "message": "Invalid verification token"
        })),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Database error"
            }))
        }
    }
}

#[derive(Deserialize, Apiv2Schema)]
pub struct ForgotPasswordInput {
    pub email: String,
}

#[api_v2_operation]
pub async fn forgot_password(
    item: web::Json<ForgotPasswordInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::players::dsl::*;
    use crate::db::schema::password_reset_tokens;
    use diesel::prelude::*;

    // Find user by email
    let user_result = players
        .filter(email.eq(&item.email))
        .first::<Player>(conn)
        .optional();

    match user_result {
        Ok(Some(user)) => {
            // Generate reset token
            let token: String = rand::thread_rng()
                .sample_iter(&rand::distributions::Alphanumeric)
                .take(64)
                .map(char::from)
                .collect();

            let token_expires = (Utc::now() + Duration::hours(1)).naive_utc();

            // Store reset token
            let new_token = NewPasswordResetToken {
                player_id: user.player_id,
                token: token.clone(),
                expires_at: token_expires,
            };

            match diesel::insert_into(password_reset_tokens::table)
                .values(&new_token)
                .execute(conn)
            {
                Ok(_) => {
                    // Send reset email
                    let email_service = EmailService::new();
                    match email_service.send_password_reset_email(&user.email, &user.name, &token) {
                        Ok(_) => {
                            HttpResponse::Ok().json(json!({
                                "success": true,
                                "message": "Password reset instructions sent to your email"
                            }))
                        },
                        Err(e) => {
                            eprintln!("Failed to send reset email: {}", e);
                            HttpResponse::Ok().json(json!({
                                "success": true,
                                "message": "Password reset instructions sent to your email",
                                "warning": "Email delivery may be delayed"
                            }))
                        }
                    }
                },
                Err(e) => {
                    eprintln!("Failed to create reset token: {:?}", e);
                    HttpResponse::InternalServerError().json(json!({
                        "success": false,
                        "message": "Failed to process password reset request"
                    }))
                }
            }
        },
        Ok(None) => {
            // Don't reveal that email doesn't exist (security best practice)
            HttpResponse::Ok().json(json!({
                "success": true,
                "message": "If that email exists, password reset instructions have been sent"
            }))
        },
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Database error"
            }))
        }
    }
}

#[derive(Deserialize, Apiv2Schema)]
pub struct ResetPasswordInput {
    pub token: String,
    pub password: String,
}

#[api_v2_operation]
pub async fn reset_password(
    item: web::Json<ResetPasswordInput>,
    pool: web::Data<DbPool>
) -> impl Responder {
    let conn = &mut pool.get().expect("Failed to get DB connection");

    use crate::db::schema::password_reset_tokens::dsl::*;
    use crate::db::schema::players;
    use crate::db::models::PasswordResetToken;
    use diesel::prelude::*;
    use bcrypt::*;

    // Find reset token
    let token_result = password_reset_tokens
        .filter(token.eq(&item.token))
        .filter(used.eq(false))
        .first::<PasswordResetToken>(conn)
        .optional();

    match token_result {
        Ok(Some(reset_token)) => {
            // Check if token is expired
            if reset_token.expires_at < Utc::now().naive_utc() {
                return HttpResponse::BadRequest().json(json!({
                    "success": false,
                    "message": "Reset token has expired"
                }));
            }

            // Hash the new password
            let hashed_password = match hash(&item.password, DEFAULT_COST) {
                Ok(h) => h,
                Err(_) => {
                    return HttpResponse::InternalServerError().json(json!({
                        "success": false,
                        "message": "Failed to hash password"
                    }));
                }
            };

            // Update user password
            match diesel::update(players::table.filter(players::player_id.eq(reset_token.player_id)))
                .set(players::password.eq(&hashed_password))
                .execute(conn)
            {
                Ok(_) => {
                    // Mark token as used
                    let _ = diesel::update(password_reset_tokens.filter(id.eq(reset_token.id)))
                        .set(used.eq(true))
                        .execute(conn);

                    HttpResponse::Ok().json(json!({
                        "success": true,
                        "message": "Password reset successfully! You can now login with your new password."
                    }))
                },
                Err(e) => {
                    eprintln!("Failed to update password: {:?}", e);
                    HttpResponse::InternalServerError().json(json!({
                        "success": false,
                        "message": "Failed to reset password"
                    }))
                }
            }
        },
        Ok(None) => HttpResponse::BadRequest().json(json!({
            "success": false,
            "message": "Invalid or expired reset token"
        })),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "message": "Database error"
            }))
        }
    }
}

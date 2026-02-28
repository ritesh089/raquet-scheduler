use lettre::message::{header, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use std::env;

pub struct EmailConfig {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    pub smtp_password: String,
    pub from_email: String,
    pub from_name: String,
    pub frontend_url: String,
}

impl EmailConfig {
    pub fn from_env() -> Self {
        Self {
            smtp_host: env::var("SMTP_HOST").unwrap_or_else(|_| "smtp.gmail.com".to_string()),
            smtp_port: env::var("SMTP_PORT")
                .unwrap_or_else(|_| "587".to_string())
                .parse()
                .unwrap_or(587),
            smtp_username: env::var("SMTP_USERNAME").unwrap_or_else(|_| "noreply@example.com".to_string()),
            smtp_password: env::var("SMTP_PASSWORD").unwrap_or_else(|_| "".to_string()),
            from_email: env::var("FROM_EMAIL").unwrap_or_else(|_| "noreply@example.com".to_string()),
            from_name: env::var("FROM_NAME").unwrap_or_else(|_| "Tennis Scheduler".to_string()),
            frontend_url: env::var("FRONTEND_URL").unwrap_or_else(|_| "http://localhost:3000".to_string()),
        }
    }
}

pub struct EmailService {
    config: EmailConfig,
}

impl EmailService {
    pub fn new() -> Self {
        Self {
            config: EmailConfig::from_env(),
        }
    }

    pub fn send_verification_email(
        &self,
        to_email: &str,
        to_name: &str,
        token: &str,
    ) -> Result<(), String> {
        let verification_link = format!("{}/auth/set-password?token={}", self.config.frontend_url, token);
        
        let html_body = format!(
            r#"
<!DOCTYPE html>
<html>
<head>
    <style>
        body {{ font-family: Arial, sans-serif; line-height: 1.6; color: #333; }}
        .container {{ max-width: 600px; margin: 0 auto; padding: 20px; }}
        .header {{ background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 30px; text-align: center; border-radius: 10px 10px 0 0; }}
        .content {{ background: #f9f9f9; padding: 30px; border-radius: 0 0 10px 10px; }}
        .button {{ display: inline-block; padding: 15px 30px; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; text-decoration: none; border-radius: 5px; margin: 20px 0; }}
        .footer {{ text-align: center; margin-top: 20px; color: #666; font-size: 12px; }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🎾 Welcome to Tennis Scheduler!</h1>
        </div>
        <div class="content">
            <h2>Hi {}!</h2>
            <p>Thank you for registering with Tennis Scheduler. To complete your registration and set your password, please click the button below:</p>
            <div style="text-align: center;">
                <a href="{}" class="button">Set Your Password</a>
            </div>
            <p>Or copy and paste this link into your browser:</p>
            <p style="word-break: break-all; color: #667eea;">{}</p>
            <p><strong>This link will expire in 24 hours.</strong></p>
            <p>If you didn't create an account, you can safely ignore this email.</p>
        </div>
        <div class="footer">
            <p>© 2025 Tennis Scheduler. All rights reserved.</p>
        </div>
    </div>
</body>
</html>
            "#,
            to_name, verification_link, verification_link
        );

        let text_body = format!(
            "Hi {},\n\nThank you for registering with Tennis Scheduler!\n\nTo complete your registration and set your password, please visit:\n{}\n\nThis link will expire in 24 hours.\n\nIf you didn't create an account, you can safely ignore this email.\n\n© 2025 Tennis Scheduler",
            to_name, verification_link
        );

        self.send_email(to_email, "Complete Your Registration - Tennis Scheduler", &html_body, &text_body)
    }

    pub fn send_password_reset_email(
        &self,
        to_email: &str,
        to_name: &str,
        token: &str,
    ) -> Result<(), String> {
        let reset_link = format!("{}/auth/reset-password?token={}", self.config.frontend_url, token);
        
        let html_body = format!(
            r#"
<!DOCTYPE html>
<html>
<head>
    <style>
        body {{ font-family: Arial, sans-serif; line-height: 1.6; color: #333; }}
        .container {{ max-width: 600px; margin: 0 auto; padding: 20px; }}
        .header {{ background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 30px; text-align: center; border-radius: 10px 10px 0 0; }}
        .content {{ background: #f9f9f9; padding: 30px; border-radius: 0 0 10px 10px; }}
        .button {{ display: inline-block; padding: 15px 30px; background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; text-decoration: none; border-radius: 5px; margin: 20px 0; }}
        .footer {{ text-align: center; margin-top: 20px; color: #666; font-size: 12px; }}
        .warning {{ background: #fff3cd; border-left: 4px solid #ffc107; padding: 15px; margin: 20px 0; }}
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>🔐 Password Reset Request</h1>
        </div>
        <div class="content">
            <h2>Hi {}!</h2>
            <p>We received a request to reset your password for your Tennis Scheduler account.</p>
            <div style="text-align: center;">
                <a href="{}" class="button">Reset Your Password</a>
            </div>
            <p>Or copy and paste this link into your browser:</p>
            <p style="word-break: break-all; color: #667eea;">{}</p>
            <p><strong>This link will expire in 1 hour.</strong></p>
            <div class="warning">
                <strong>⚠️ Security Notice:</strong> If you didn't request a password reset, please ignore this email. Your password will remain unchanged.
            </div>
        </div>
        <div class="footer">
            <p>© 2025 Tennis Scheduler. All rights reserved.</p>
        </div>
    </div>
</body>
</html>
            "#,
            to_name, reset_link, reset_link
        );

        let text_body = format!(
            "Hi {},\n\nWe received a request to reset your password for your Tennis Scheduler account.\n\nTo reset your password, please visit:\n{}\n\nThis link will expire in 1 hour.\n\nIf you didn't request a password reset, please ignore this email. Your password will remain unchanged.\n\n© 2025 Tennis Scheduler",
            to_name, reset_link
        );

        self.send_email(to_email, "Reset Your Password - Tennis Scheduler", &html_body, &text_body)
    }

    fn send_email(
        &self,
        to_email: &str,
        subject: &str,
        html_body: &str,
        text_body: &str,
    ) -> Result<(), String> {
        // If SMTP is not configured (password is empty), just log and return success
        if self.config.smtp_password.is_empty() {
            println!("📧 EMAIL (SMTP not configured, logging only):");
            println!("   To: {}", to_email);
            println!("   Subject: {}", subject);
            println!("   Body: {}", text_body);
            println!("   ---");
            return Ok(());
        }

        let email = Message::builder()
            .from(format!("{} <{}>", self.config.from_name, self.config.from_email).parse().unwrap())
            .to(to_email.parse().map_err(|e| format!("Invalid email address: {}", e))?)
            .subject(subject)
            .multipart(
                MultiPart::alternative()
                    .singlepart(
                        SinglePart::builder()
                            .header(header::ContentType::TEXT_PLAIN)
                            .body(text_body.to_string()),
                    )
                    .singlepart(
                        SinglePart::builder()
                            .header(header::ContentType::TEXT_HTML)
                            .body(html_body.to_string()),
                    ),
            )
            .map_err(|e| format!("Failed to build email: {}", e))?;

        let creds = Credentials::new(
            self.config.smtp_username.clone(),
            self.config.smtp_password.clone(),
        );

        let mailer = SmtpTransport::relay(&self.config.smtp_host)
            .map_err(|e| format!("Failed to create SMTP transport: {}", e))?
            .credentials(creds)
            .port(self.config.smtp_port)
            .build();

        mailer
            .send(&email)
            .map_err(|e| format!("Failed to send email: {}", e))?;

        println!("✅ Email sent successfully to {}", to_email);
        Ok(())
    }
}


# Complete Authentication Implementation Guide

## ✅ What's Been Implemented

### Backend (Rust/Actix-web)
1. **Database Schema**
   - Added `email_verified`, `verification_token`, `verification_token_expires_at` to players table
   - Created `password_reset_tokens` table with proper indexes
   - All migrations applied successfully

2. **API Endpoints**
   - `POST /api/register` - Register with email verification
   - `POST /api/auth/set-password` - Set password from verification email
   - `POST /api/auth/forgot-password` - Request password reset
   - `POST /api/auth/reset-password` - Complete password reset
   - `POST /api/login` - Login (existing, unchanged)

3. **Email Service**
   - Professional HTML email templates
   - SMTP support (Gmail, SendGrid, etc.)
   - Console logging fallback when SMTP not configured
   - 24-hour expiry for verification tokens
   - 1-hour expiry for password reset tokens

### Frontend (Next.js/React)
1. **Updated Pages**
   - `/register` - Shows success message with email instructions
   - `/login` - Added "Forgot Password?" link

2. **New Pages**
   - `/auth/set-password` - Set password from email verification link
   - `/auth/forgot-password` - Request password reset
   - `/auth/reset-password` - Reset password with token

## 🚀 How to Use

### 1. Start the Backend
```bash
cd tennis_scheduler
docker-compose up -d
```

### 2. Start the Frontend
```bash
cd tennis-scheduler-web
npm run dev
```

### 3. Configure Email (Optional)

Create or update `tennis_scheduler/.env`:

```bash
# SMTP Configuration (for production)
SMTP_HOST=smtp.gmail.com
SMTP_PORT=587
SMTP_USERNAME=your-email@gmail.com
SMTP_PASSWORD=your-app-password
FROM_EMAIL=noreply@tennisscheduler.com
FROM_NAME=Tennis Scheduler
FRONTEND_URL=http://localhost:3000

# Database
DATABASE_URL=postgres://postgres:postgres@db:5432/tennis_scheduler
```

**Note:** If SMTP is not configured, the emails will be logged to the console. Check the backend logs to see the verification and reset tokens.

## 📧 Complete User Flows

### Flow 1: New User Registration

1. **User visits** `http://localhost:3000/register`
2. **User fills form** with name, email, password
3. **Backend creates user** with temporary password
4. **Backend generates** verification token (valid 24 hours)
5. **Backend sends email** with link: `http://localhost:3000/auth/set-password?token=XXX`
6. **User clicks link** and sets their password
7. **Backend verifies token** and updates password
8. **User can now login** with their new password

### Flow 2: Forgot Password

1. **User clicks** "Forgot password?" on login page
2. **User enters email** at `/auth/forgot-password`
3. **Backend generates** reset token (valid 1 hour)
4. **Backend sends email** with link: `http://localhost:3000/auth/reset-password?token=XXX`
5. **User clicks link** and enters new password
6. **Backend verifies token** and updates password
7. **Token marked as used** (can't be reused)
8. **User redirected** to login page

## 🧪 Testing

### Automated Tests
```bash
./test_auth_flow.sh
```

This will test:
- User registration
- Password reset request
- Invalid token handling
- Duplicate email prevention

### Manual Testing

1. **Register a new user:**
   ```bash
   curl -X POST http://localhost:8080/api/register \
     -H "Content-Type: application/json" \
     -d '{"name":"Test User","email":"test@example.com","password":"test123"}'
   ```

2. **Check backend logs for token:**
   ```bash
   cd tennis_scheduler
   docker-compose logs -f tennis_scheduler | grep "EMAIL"
   ```

3. **Use the token in browser:**
   ```
   http://localhost:3000/auth/set-password?token=YOUR_TOKEN_HERE
   ```

4. **Set password and login**

5. **Test forgot password:**
   - Visit `http://localhost:3000/login`
   - Click "Forgot password?"
   - Enter email
   - Check logs for reset token
   - Visit `http://localhost:3000/auth/reset-password?token=YOUR_TOKEN`

## 📝 API Documentation

### POST /api/register
**Request:**
```json
{
  "name": "John Doe",
  "email": "john@example.com",
  "password": "password123",
  "phone": "+1234567890"  // optional
}
```

**Response (Success):**
```json
{
  "success": true,
  "message": "Registration successful! Please check your email to set your password."
}
```

### POST /api/auth/set-password
**Request:**
```json
{
  "token": "verification_token_from_email",
  "password": "newpassword123"
}
```

**Response (Success):**
```json
{
  "success": true,
  "message": "Password set successfully! You can now login."
}
```

### POST /api/auth/forgot-password
**Request:**
```json
{
  "email": "john@example.com"
}
```

**Response (Success):**
```json
{
  "success": true,
  "message": "Password reset instructions sent to your email"
}
```

### POST /api/auth/reset-password
**Request:**
```json
{
  "token": "reset_token_from_email",
  "password": "newpassword123"
}
```

**Response (Success):**
```json
{
  "success": true,
  "message": "Password reset successfully! You can now login with your new password."
}
```

## 🔒 Security Features

1. **Token Expiry**
   - Verification tokens: 24 hours
   - Reset tokens: 1 hour

2. **One-time Use**
   - Reset tokens marked as used after successful reset
   - Cannot be reused

3. **Password Hashing**
   - Bcrypt with cost factor 10
   - Salted automatically

4. **Token Generation**
   - Cryptographically secure random tokens
   - 64 characters long

## 🐛 Troubleshooting

### Backend not receiving requests
```bash
# Check if backend is running
curl http://localhost:8080/api/register

# Check logs
cd tennis_scheduler
docker-compose logs -f
```

### Frontend can't connect
Check `tennis-scheduler-web/.env.local`:
```
NEXT_PUBLIC_BACKEND_URL=http://localhost:8080/api
```

### Emails not sending
- Check SMTP credentials in `tennis_scheduler/.env`
- For development, emails are logged to console
- View logs: `docker-compose logs -f tennis_scheduler | grep "EMAIL"`

### Database migration issues
```bash
cd tennis_scheduler
diesel migration run
```

## 📊 Database Schema

### players table (modified)
```sql
ALTER TABLE players 
ADD COLUMN email_verified BOOLEAN DEFAULT FALSE,
ADD COLUMN verification_token TEXT,
ADD COLUMN verification_token_expires_at TIMESTAMP;
```

### password_reset_tokens table (new)
```sql
CREATE TABLE password_reset_tokens (
    id SERIAL PRIMARY KEY,
    player_id INTEGER NOT NULL REFERENCES players(player_id),
    token TEXT NOT NULL UNIQUE,
    expires_at TIMESTAMP NOT NULL,
    used BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

## 🎯 Next Steps

1. **Production SMTP**: Configure real SMTP service (Gmail, SendGrid, AWS SES)
2. **Email Templates**: Customize email designs in `src/utils/email.rs`
3. **Rate Limiting**: Add rate limiting to prevent abuse
4. **Token Cleanup**: Add cron job to delete expired tokens
5. **2FA**: Consider adding two-factor authentication
6. **OAuth**: Add social login (Google, Facebook, etc.)

## 📚 Files Modified/Created

**Backend:**
- `tennis_scheduler/migrations/2026-01-02-*-password-reset-tokens/` (new)
- `tennis_scheduler/src/utils/email.rs` (new)
- `tennis_scheduler/src/api/auth.rs` (modified)
- `tennis_scheduler/src/db/models.rs` (modified)
- `tennis_scheduler/src/db/schema.rs` (regenerated)
- `tennis_scheduler/Cargo.toml` (modified - added email dependencies)

**Frontend:**
- `tennis-scheduler-web/app/register/page.js` (modified)
- `tennis-scheduler-web/app/login/page.js` (modified)
- `tennis-scheduler-web/app/auth/set-password/page.js` (new)
- `tennis-scheduler-web/app/auth/forgot-password/page.js` (new)
- `tennis-scheduler-web/app/auth/reset-password/page.js` (new)

**Testing:**
- `test_auth_flow.sh` (new)

## ✨ Success!

Your tennis scheduler now has a complete, production-ready authentication system with email verification and password reset functionality!


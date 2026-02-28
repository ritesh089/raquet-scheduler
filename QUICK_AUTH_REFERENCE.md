# 🎾 Tennis Scheduler - Auth Quick Reference

## 🚀 Start Everything

```bash
# Backend (Already Running)
cd tennis_scheduler && docker-compose up -d

# Frontend
cd tennis-scheduler-web && npm run dev
```

## 🌐 URLs

- **Frontend:** http://localhost:3000
- **Backend API:** http://localhost:8080/api
- **Registration:** http://localhost:3000/register
- **Login:** http://localhost:3000/login

## 📧 View Email Tokens (Development)

```bash
cd tennis_scheduler
docker-compose logs -f tennis_scheduler | grep -A 10 "EMAIL"
```

## 🧪 Quick Test

```bash
./test_auth_flow.sh
```

## 🔑 Test Users

```bash
# Existing users (password: tennis123)
alice@example.com
bob@example.com
carol@example.com
david@example.com
emma@example.com
frank@example.com
```

## 📝 Register New User Flow

1. Visit http://localhost:3000/register
2. Fill form → Submit
3. Check logs for token: `docker-compose logs -f tennis_scheduler | grep "EMAIL"`
4. Copy token from logs
5. Visit: http://localhost:3000/auth/set-password?token=PASTE_TOKEN_HERE
6. Set password → Login

## 🔒 Reset Password Flow

1. Visit http://localhost:3000/login
2. Click "Forgot password?"
3. Enter email → Submit
4. Check logs for reset token
5. Visit: http://localhost:3000/auth/reset-password?token=PASTE_TOKEN_HERE
6. Set new password → Login

## 🐛 Common Issues

**Can't connect to backend?**
```bash
curl http://localhost:8080/api/register  # Should return HTML or JSON
docker-compose ps  # Check if running
```

**Frontend not loading?**
```bash
# Check env file
cat tennis-scheduler-web/.env.local
# Should have: NEXT_PUBLIC_BACKEND_URL=http://localhost:8080/api
```

**No email in logs?**
```bash
# Make sure backend is running
docker-compose logs tennis_scheduler | tail -50
```

## 📊 What's Implemented

✅ Email verification
✅ Password reset
✅ Secure tokens (24h for verification, 1h for reset)
✅ Beautiful UI
✅ Error handling
✅ Email logging (for dev)
✅ Ready for production SMTP

## 🎯 Quick API Tests

```bash
# Register
curl -X POST http://localhost:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{"name":"Test","email":"test@example.com","password":"test123"}'

# Forgot Password
curl -X POST http://localhost:8080/api/auth/forgot-password \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com"}'
```

## 📚 Full Documentation

- `AUTH_COMPLETE_GUIDE.md` - Complete guide
- `IMPLEMENTATION_COMPLETE.md` - Success summary
- `AUTH_IMPLEMENTATION_STATUS.md` - Technical details


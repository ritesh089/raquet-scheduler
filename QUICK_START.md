# 🎾 Tennis Scheduler - Quick Reference Card

## 🚀 Start the App

```bash
# One command to rule them all:
./start.sh

# Then in a new terminal:
cd tennis-scheduler-web && npm run dev
```

**Access:** http://localhost:3000

---

## 🔑 Login Credentials

**Use one of your existing accounts:**

| Email | Username | 
|-------|----------|
| rai.ritesh@gmail.com | ritesh |
| ricardotest@gmail.com | ricardo |
| ali@gmail.com | ali |

**Note:** Use the password you set when you registered these accounts.

If you want to use the test accounts (alice, bob, carol, etc.) with password `tennis123`, you need to:
1. Clear the database first
2. Run `./start.sh --seed`

---

## 📋 Common Tasks

### View Your Schedule
1. Login
2. Go to Dashboard
3. See weekly calendar

### Schedule a Match
1. Go to Leagues
2. Click a league
3. Click "Schedule Match" on a player
4. Pick date/time/location
5. Submit

### Accept a Match
1. Dashboard
2. Click day with yellow highlight (pending)
3. Click "Accept"

### Enter Score
1. Find completed match
2. Click "Enter Score"
3. Input set scores (e.g., 6-4, 6-3)
4. Submit (rankings auto-update!)

### View Rankings
1. Go to any league
2. Click "Leaderboard" tab
3. See ratings, wins, losses

---

## 🛠️ Useful Commands

```bash
# View backend logs
docker-compose -f tennis_scheduler/docker-compose.yml logs -f

# Restart backend
cd tennis_scheduler && docker-compose restart

# Test API
./test_api.sh

# Fresh start with test data
docker-compose -f tennis_scheduler/docker-compose.yml down -v
./start.sh --seed
```

---

## 📡 API Quick Reference

### Login
```bash
curl -X POST http://localhost:8080/api/login \
  -H "Content-Type: application/json" \
  -d '{"email":"YOUR_EMAIL","password":"YOUR_PASSWORD"}'
```

### Register New User
```bash
curl -X POST http://localhost:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{"name":"username","email":"email@example.com","password":"password123","skill_level":"intermediate"}'
```

### Get Matches
```bash
curl http://localhost:8080/api/matches/player/YOUR_USERNAME
```

### Submit Score
```bash
curl -X POST http://localhost:8080/api/scores/1 \
  -H "Content-Type: application/json" \
  -d '{"set1_player1_games":6,"set1_player2_games":4,"set2_player1_games":6,"set2_player2_games":3"}'
```

### Get Leaderboard
```bash
curl "http://localhost:8080/api/leaderboard/LEAGUE_NAME?type=singles"
```

---

## 🐛 Quick Troubleshooting

### Backend not starting?
```bash
cd tennis_scheduler
docker-compose logs tennis_scheduler
docker-compose restart tennis_scheduler
```

### Frontend can't connect?
Check: `tennis-scheduler-web/.env.local`
Should have: `NEXT_PUBLIC_BACKEND_URL=http://localhost:8080/api`

### Database issues?
```bash
cd tennis_scheduler
docker-compose restart db
```

### Need fresh start with test data?
```bash
cd tennis_scheduler
docker-compose down -v
cd ..
./start.sh --seed
```

Then you can use test accounts:
- alice@example.com / tennis123
- bob@example.com / tennis123
- carol@example.com / tennis123
- david@example.com / tennis123
- emma@example.com / tennis123
- frank@example.com / tennis123

**Current Database Status:**
- 3 Leagues: Downtown Tennis League, Weekend Warriors, Advanced Players Club
- 6 Players distributed across leagues with roles and ratings
- 5 Sample matches in various states (Scheduled/Pending)

---

## 📚 Documentation

- **Quick Start:** README.md
- **Detailed Guide:** SETUP_GUIDE.md
- **Feature Roadmap:** CLAUDE_PROMPT.md
- **What Was Built:** COMPLETION_SUMMARY.md
- **API Docs:** tennis_scheduler/docs/openapi.yaml
- **UX Redesign:** UX_REDESIGN.md

---

## ✨ New UI Features

✅ Modern gradient navigation
✅ Tab-based dashboard (Overview/Calendar/Matches)
✅ Beautiful stats cards
✅ Quick action shortcuts
✅ Animated landing page
✅ Status badges and colors
✅ Responsive design

---

## 🎯 Quick Demo Flow

1. Open: http://localhost:3000
2. Login with your account
3. Explore the new dashboard with tabs
4. Click Overview to see stats
5. Click Calendar to view schedule
6. Click Matches to see all your games
7. Go to Leagues to join or create

---

**That's it! You're ready to schedule tennis! 🎾**

*For detailed help, see SETUP_GUIDE.md*

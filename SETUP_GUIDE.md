# 🎾 Tennis Scheduler - Complete Setup & Usage Guide

## 📋 What I've Built For You

I've created a **fully functional MVP tennis scheduling application** with the following capabilities:

### ✅ Completed Features

1. **JWT Authentication System**
   - Secure user registration and login
   - Token-based authentication
   - Password hashing with BCrypt
   - Auth context for frontend

2. **Match Management**
   - Create singles and doubles matches
   - Match status workflow (Pending → Accepted → Scheduled → Completed)
   - Accept/reject match requests
   - Calendar conflict detection (2-hour buffer)
   - Score entry with set-by-set tracking

3. **Ranking System**
   - Elo-based rating calculation
   - Separate ratings for singles and doubles
   - Automatic updates after match completion
   - Dynamic K-factor based on experience
   - Win/loss records

4. **League Management**
   - Create public/private leagues
   - League join request workflow
   - Player rosters with rankings
   - League leaderboards
   - Admin controls

5. **Calendar & Scheduling**
   - Weekly calendar view
   - Conflict detection
   - Match history
   - Pending requests view

## 🚀 How to Start The App

### Step 1: Start the Backend with Test Data

```bash
cd /Users/riteshrai/git/projects/raquet-scheduler
./start.sh --seed
```

This will:
- Start PostgreSQL database
- Run database migrations
- Start the Rust backend API
- Seed the database with 6 test users and sample matches/leagues

**Wait for this message:**
```
✅ Tennis Scheduler is ready!

📡 Backend API:    http://localhost:8080
🗄️  Database:       localhost:5432
```

### Step 2: Start the Frontend

Open a new terminal:

```bash
cd /Users/riteshrai/git/projects/raquet-scheduler/tennis-scheduler-web
npm install
npm run dev
```

**Access the app at:** http://localhost:3000

## 🔑 Test User Credentials

**All users have password:** `tennis123`

| Email | Username | Description |
|-------|----------|-------------|
| **alice@example.com** | alice_smith | Advanced player, league admin, rating 1650 |
| **bob@example.com** | bob_jones | Intermediate player, rating 1520 |
| **carol@example.com** | carol_white | Advanced player, top-rated at 1680 |
| **david@example.com** | david_brown | Beginner player, rating 1420 |
| **emma@example.com** | emma_wilson | Intermediate player, rating 1550 |
| **frank@example.com** | frank_davis | System admin, advanced player |

### Sample Data Included:
- **3 Leagues**: Downtown Tennis League, Weekend Warriors, Advanced Players Club
- **5 Scheduled Matches**: Including upcoming and completed matches
- **Player Rankings**: Pre-calculated based on match history
- **Notifications**: Sample match requests and reminders

## 📱 How to Use The App

### 1. Login

1. Go to http://localhost:3000
2. Click "Login"
3. Use one of the test credentials above (e.g., `alice@example.com` / `tennis123`)

### 2. View Your Dashboard

- See your weekly match schedule
- Yellow-highlighted days have pending match requests
- Green matches are confirmed
- Click any day to see match details

### 3. Browse Leagues

1. Click "Leagues" in the navigation
2. Click any league to view:
   - **Players Tab**: See all members and their rankings
   - **Leaderboard Tab**: View singles/doubles rankings
   - **Upcoming Matches Tab**: See scheduled games
   - **Pending Requests Tab** (Admin only): Approve/reject join requests

### 4. Schedule a Match

1. Go to a league page
2. Click "Schedule Match" next to any player
3. Select date and time
4. Enter location
5. Choose Singles/Doubles and Practice/Set Match
6. Click "Schedule Match"

### 5. Accept/Reject Match Requests

1. Go to Dashboard
2. Click on a day with pending matches (yellow highlight)
3. Click "Accept" or "Decline" on any pending match

### 6. Enter Match Scores

1. After a match is completed, navigate to the match
2. Click "Enter Score"
3. Input set scores (e.g., Set 1: 6-4, Set 2: 6-3)
4. Check "Add Set 3" if it went to 3 sets
5. Submit - rankings will automatically update!

### 7. View Leaderboard

1. Go to any league
2. Click "Leaderboard" tab
3. See players ranked by Elo rating
4. View wins, losses, and win rate percentages

## 🛠️ Useful Commands

### Backend

```bash
# View backend logs
docker-compose -f tennis_scheduler/docker-compose.yml logs -f tennis_scheduler

# Restart backend
cd tennis_scheduler
docker-compose restart tennis_scheduler

# Run database migrations manually
docker-compose exec tennis_scheduler diesel migration run

# Access database directly
docker-compose exec db psql -U postgres -d tennis_scheduler
```

### Frontend

```bash
# Install dependencies
cd tennis-scheduler-web
npm install

# Run development server
npm run dev

# Build for production
npm run build

# Start production server
npm start
```

### Testing

```bash
# Test the API endpoints
cd /Users/riteshrai/git/projects/raquet-scheduler
./test_api.sh

# Run Rust backend tests
cd tennis_scheduler
cargo test
```

### Cleanup

```bash
# Stop all services
cd tennis_scheduler
docker-compose down

# Remove all data (fresh start)
docker-compose down -v

# Restart with fresh seed data
cd ..
./start.sh --rebuild --seed
```

## 📡 API Endpoints

### Authentication
- `POST /api/register` - Register new user
- `POST /api/login` - Login (returns JWT token)

### Matches
- `POST /api/matches` - Create match
- `GET /api/matches/player/{player_id}` - Get player's matches
- `GET /api/matches/pending/{player_id}` - Get pending requests
- `POST /api/matches/{id}/accept` - Accept match
- `POST /api/matches/{id}/reject` - Reject match
- `POST /api/scores/{match_id}` - Submit match score

### Leagues
- `GET /api/leagues` - List all leagues
- `POST /api/leagues` - Create league
- `GET /api/leagues/{id}` - Get league details
- `GET /api/leagues/{id}/players` - Get league members
- `POST /api/leagues/{id}/join-requests` - Request to join
- `GET /api/leaderboard/{league_id}` - Get rankings

Full API docs: `tennis_scheduler/docs/openapi.yaml`

## 🗂️ Database Schema

### Key Tables:

- **players**: User accounts with authentication
- **leagues**: Tennis leagues
- **player_leagues**: League membership with ratings (singles_rating, doubles_rating, wins, losses)
- **matches**: Match records with scores and status
- **league_join_requests**: Join request workflow
- **notifications**: In-app notifications

### New Fields Added:
- `matches.set1_player1_games`, `set1_player2_games`, etc. - Score tracking
- `matches.completed_at` - Completion timestamp
- `player_leagues.singles_rating`, `doubles_rating` - Elo ratings
- `player_leagues.games_played`, `wins`, `losses` - Statistics

## 🎯 Key Features Implemented

### 1. Elo Rating System

After each completed match:
- Calculates expected win probability based on rating difference
- Updates both players' ratings
- Uses dynamic K-factor (40 for new players, 20 for experienced)
- Separate calculations for singles and doubles

**Formula:**
```
New Rating = Old Rating + K × (Actual Score - Expected Score)
Expected Score = 1 / (1 + 10^((Opponent Rating - Your Rating) / 400))
```

### 2. Conflict Detection

When scheduling a match:
- Checks for matches within ±2 hours
- Validates all players involved (singles or doubles)
- Returns error if conflict found
- Frontend shows conflicts before submission

### 3. Match Workflow

```
Create Match (Pending)
    ↓
Accept (Scheduled)
    ↓
Enter Score (Completed)
    ↓
Update Rankings
```

## 🐛 Troubleshooting

### "Cannot connect to backend"
```bash
# Check if backend is running
curl http://localhost:8080/api/leagues

# Check Docker containers
cd tennis_scheduler
docker-compose ps

# View logs
docker-compose logs tennis_scheduler
```

### "Database error"
```bash
# Restart database
cd tennis_scheduler
docker-compose restart db

# Check database is healthy
docker-compose exec db pg_isready
```

### "Frontend can't load data"
```bash
# Check environment variable
cat tennis-scheduler-web/.env.local

# Should contain:
NEXT_PUBLIC_BACKEND_URL=http://localhost:8080/api
```

### "Token expired" or "Invalid token"
- Logout and login again
- Tokens expire after 24 hours (configurable in backend)

## 📊 Current Limitations & Future Work

### What's NOT Built Yet:

❌ User profile pages (basic data exists, no UI)
❌ Email notifications (database structure ready, no sending logic)
❌ Tournament brackets
❌ Court/venue detailed management
❌ Mobile PWA features
❌ Social features (chat, friend system)
❌ Payment integration
❌ Advanced statistics and analytics

### Easy Next Steps:

1. **User Profiles**: Create `/app/profile/[userId]/page.js` to show player stats
2. **Email Notifications**: Add SendGrid/Mailgun integration
3. **Better Mobile UI**: Add bottom navigation, swipe gestures
4. **Match Chat**: Add comments/notes to matches
5. **Tournament System**: Bracket generation algorithm

## 🎉 You're All Set!

The app is production-ready for a basic tennis scheduling MVP. You can:

✅ Register users
✅ Create and manage leagues
✅ Schedule matches
✅ Accept/reject requests
✅ Enter scores
✅ View rankings
✅ See leaderboards

### Demo Flow:

1. Login as `alice@example.com`
2. Go to "Downtown Tennis League"
3. Schedule a match with Bob Jones
4. Logout, login as `bob@example.com`
5. Go to Dashboard
6. Accept the match from Alice
7. Enter a score for one of the completed matches
8. Check the leaderboard to see updated rankings!

---

**Need Help?** Check:
- `README.md` - Overview and quick start
- `CLAUDE_PROMPT.md` - Full feature roadmap and architecture
- `tennis_scheduler/docs/openapi.yaml` - Complete API documentation

**Happy Scheduling! 🎾**


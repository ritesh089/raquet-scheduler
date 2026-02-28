# 🎾 Tennis Scheduler - Quick Start Guide

A comprehensive tennis match scheduling and league management platform built with Rust and Next.js.

## 📋 Table of Contents

- [Prerequisites](#prerequisites)
- [Quick Start](#quick-start)
- [Test User Credentials](#test-user-credentials)
- [Features](#features)
- [Architecture](#architecture)
- [API Documentation](#api-documentation)
- [Development](#development)
- [Troubleshooting](#troubleshooting)

## 🚀 Prerequisites

Before running the Tennis Scheduler, make sure you have:

- **Docker** (v20.10 or higher)
- **Docker Compose** (v2.0 or higher)
- **Node.js** (v18 or higher) - for frontend development
- **Git** - for cloning the repository

## ⚡ Quick Start

### Option 1: Start Everything with Seed Data (Recommended for First Run)

```bash
# Clone the repository
cd /path/to/raquet-scheduler

# Start backend with test data
./start.sh --seed

# In a new terminal, start the frontend
cd tennis-scheduler-web
npm install
npm run dev
```

###Option 2: Start Without Seed Data

```bash
# Start backend only
./start.sh

# Start frontend separately
cd tennis-scheduler-web
npm install
npm run dev
```

### Option 3: Rebuild from Scratch

```bash
# Rebuild Docker containers and seed data
./start.sh --rebuild --seed
```

### Access the Application

- **Frontend:** http://localhost:3000
- **Backend API:** http://localhost:8080
- **Database:** localhost:5432

## 🔑 Test User Credentials

After running with `--seed` flag, you can log in with these test accounts:

**Password for ALL accounts: `tennis123`**

| Email | Username | Skill Level | Role | Description |
|-------|----------|-------------|------|-------------|
| alice@example.com | alice_smith | Advanced | Admin | League admin, high rating |
| bob@example.com | bob_jones | Intermediate | Player | Regular player |
| carol@example.com | carol_white | Advanced | Admin | Top-rated player |
| david@example.com | david_brown | Beginner | Player | New to tennis |
| emma@example.com | emma_wilson | Intermediate | Player | Active player |
| frank@example.com | frank_davis | Advanced | System Admin | System administrator |

### Sample Leagues

- **Downtown Tennis League** - Competitive intermediate league
- **Weekend Warriors** - Casual weekend matches
- **Advanced Players Club** - High-level competitive play (private)

## ✨ Features

### Current Features (MVP)

✅ **User Authentication**
- JWT-based authentication
- Secure password hashing (bcrypt)
- User registration and login

✅ **Match Management**
- Create singles and doubles matches
- Match status tracking (Pending, Scheduled, Accepted, Completed)
- Accept/reject match requests
- Calendar conflict detection

✅ **League System**
- Create public/private leagues
- League join requests with approval workflow
- Player rankings (singles and doubles)
- League leaderboards

✅ **Scheduling**
- Weekly calendar view
- Match scheduling with date/time selection
- Location management
- Conflict detection (2-hour buffer)

✅ **Scoring & Rankings**
- Match score entry (best-of-3 sets)
- Elo-based rating system
- Automatic ranking updates after matches
- Win/loss records

✅ **Notifications**
- In-app notification system
- Match request notifications
- Match reminders

### Coming Soon

- [ ] Mobile PWA support
- [ ] Email notifications
- [ ] Tournament system
- [ ] Court/venue management
- [ ] Player profiles and statistics
- [ ] Match history and head-to-head records
- [ ] Social features (friends, chat)

## 🏗️ Architecture

### Backend (Rust/Actix-Web)

```
tennis_scheduler/
├── src/
│   ├── api/           # API endpoints
│   │   ├── auth.rs    # Authentication
│   │   ├── matches.rs # Match management
│   │   ├── leagues.rs # League operations
│   │   ├── players.rs # Player management
│   │   └── scores.rs  # Scoring and rankings
│   ├── db/            # Database models and schema
│   ├── middleware/    # Auth middleware
│   ├── utils/         # JWT utilities
│   └── main.rs        # Application entry point
├── migrations/        # Database migrations
└── tests/            # Integration tests
```

**Tech Stack:**
- **Framework:** Actix-Web 4
- **ORM:** Diesel 2.1
- **Database:** PostgreSQL 14
- **Auth:** JWT (jsonwebtoken)
- **Password Hashing:** BCrypt

### Frontend (Next.js/React)

```
tennis-scheduler-web/
├── app/
│   ├── components/    # Reusable UI components
│   │   ├── Header.js
│   │   ├── Footer.js
│   │   └── ScoreEntryModal.js
│   ├── contexts/      # React contexts
│   │   └── AuthContext.js
│   ├── dashboard/     # Dashboard page
│   ├── leagues/       # League management
│   ├── login/         # Authentication pages
│   └── register/
└── lib/
    └── api.js         # API client functions
```

**Tech Stack:**
- **Framework:** Next.js 15 with App Router
- **UI Library:** React 19
- **Styling:** Tailwind CSS
- **State:** React Context + Hooks
- **Date Handling:** date-fns

## 📡 API Documentation

### Authentication

**POST** `/api/register`
```json
{
  "name": "john_doe",
  "email": "john@example.com",
  "password": "securepassword",
  "skill_level": "intermediate"
}
```

**POST** `/api/login`
```json
{
  "email": "john@example.com",
  "password": "securepassword"
}
```

Response:
```json
{
  "success": true,
  "data": {
    "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
    "user_id": "john_doe",
    "email": "john@example.com"
  }
}
```

### Matches

**POST** `/api/matches`
```json
{
  "match_type": "Singles",
  "player1_id": "alice_smith",
  "player2_id": "bob_jones",
  "league_id": "Downtown Tennis League",
  "datetime": "2025-12-28T14:00:00",
  "location": "Downtown Court 1",
  "status": "Pending",
  "notes": "Regular league match"
}
```

**GET** `/api/matches/player/{player_id}` - Get all matches for a player

**POST** `/api/matches/{match_id}/accept` - Accept a match request

**POST** `/api/scores/{match_id}` - Submit match score
```json
{
  "set1_player1_games": 6,
  "set1_player2_games": 4,
  "set2_player1_games": 6,
  "set2_player2_games": 3
}
```

### Leagues

**GET** `/api/leagues?search={term}` - Search leagues

**POST** `/api/leagues` - Create new league

**GET** `/api/leaderboard/{league_id}?type=singles` - Get league leaderboard

For complete API documentation, see `/tennis_scheduler/docs/openapi.yaml`

## 🛠️ Development

### Running Tests

```bash
cd tennis_scheduler
cargo test
```

### Database Migrations

```bash
# Run migrations
docker-compose exec tennis_scheduler diesel migration run

# Rollback
docker-compose exec tennis_scheduler diesel migration revert
```

### Viewing Logs

```bash
# Backend logs
docker-compose logs -f tennis_scheduler

# Database logs
docker-compose logs -f db
```

### Resetting the Database

```bash
# Stop containers
docker-compose down -v

# Restart with fresh data
./start.sh --seed
```

## 🐛 Troubleshooting

### Backend won't start

```bash
# Check Docker logs
docker-compose logs tennis_scheduler

# Restart services
docker-compose down
docker-compose up -d
```

### Database connection errors

```bash
# Verify database is running
docker-compose ps

# Check database logs
docker-compose logs db

# Restart database
docker-compose restart db
```

### Frontend can't connect to backend

1. Verify backend is running: http://localhost:8080
2. Check `.env.local` in frontend:
```bash
NEXT_PUBLIC_BACKEND_URL=http://localhost:8080/api
```

### Port already in use

```bash
# Find process using port 8080
lsof -i :8080

# Kill the process
kill -9 <PID>
```

## 📚 Additional Resources

- [Rust Actix-Web Docs](https://actix.rs/)
- [Diesel ORM Guide](https://diesel.rs/)
- [Next.js Documentation](https://nextjs.org/docs)
- [Tailwind CSS](https://tailwindcss.com/)

## 🤝 Contributing

1. Create a feature branch
2. Make your changes
3. Write/update tests
4. Submit a pull request

## 📄 License

MIT License - feel free to use this project for your tennis club or league!

## 🎾 Happy Playing!

For issues or questions, please open a GitHub issue or contact the maintainer.

---

**Built with ❤️ by the Tennis Scheduler Team**


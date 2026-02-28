# Tennis Scheduler App - Comprehensive Development Prompt

## Project Overview
You are working on a **Tennis/Racquet Scheduler Application** that enables players to organize matches, join leagues, manage schedules, and track rankings. The application consists of:
- **Backend**: Rust-based API using Actix-Web, Diesel ORM, and PostgreSQL
- **Frontend**: Next.js 15 with React 19, Tailwind CSS, and server-side rendering
- **Infrastructure**: Docker and Docker Compose for containerization

## Current State Analysis

### What's Already Built

#### Backend (Rust/Actix-Web)
**Database Schema:**
- `players` - User accounts with authentication (bcrypt password hashing)
- `leagues` - Tennis leagues with skill levels and descriptions
- `player_leagues` - Many-to-many relationship tracking league membership, rankings (singles/doubles), and roles
- `matches` - Singles/Doubles matches with status tracking (Pending, Scheduled, Accepted, Completed, Rejected, Cancelled)
- `appointments` - Match appointment requests (legacy, partially replaced by matches)
- `league_join_requests` - Join request workflow for private leagues

**API Endpoints Implemented:**
- Authentication: `/api/register`, `/api/login` (basic auth, JWT infrastructure exists but not fully integrated)
- Leagues: Create, search, get details, join requests, player management
- Matches: Create, accept, reject, get by player/league, filter by status
- Players: Basic CRUD operations

**Key Technologies:**
- Actix-Web 4 for HTTP server
- Diesel 2.1.0 with PostgreSQL for ORM
- BCrypt for password hashing
- JWT utilities (implemented but not fully integrated)
- Docker containerization with docker-compose
- Paperclip for OpenAPI documentation

#### Frontend (Next.js/React)
**Pages Built:**
- `/login` - User authentication
- `/register` - User registration
- `/dashboard` - Weekly calendar view of player's matches with accept/reject functionality
- `/leagues` - Browse and create leagues
- `/leagues/league-ui/[leagueId]` - Detailed league view with tabs for:
  - Players list with "Schedule Match" buttons
  - Leaderboard (structure exists, needs backend support)
  - Upcoming Matches
  - Pending Join Requests (admin only)

**Key Features:**
- Calendar interface with weekly navigation
- Match request workflow (pending → accepted/rejected)
- League join request system
- Match scheduling modal with conflict detection UI
- Dark theme UI with Tailwind CSS

**Known Issues:**
- Match acceptance/rejection works but needs better error handling
- Calendar conflicts detection is frontend-only (mock data)
- JWT not being used for authenticated requests
- Some API responses have inconsistent field names (player1_id vs player1_name)

### What's Missing/Incomplete

#### Critical Functionality Gaps:

1. **Authentication & Security**
   - JWT tokens generated but not validated on protected routes
   - No middleware protecting sensitive endpoints
   - Frontend stores `userId` in localStorage but doesn't send tokens
   - No session management or token refresh

2. **Match Scoring & Results**
   - No way to enter match scores
   - No winner determination logic
   - Status transitions incomplete (Scheduled → In Progress → Completed)
   - No match history or past results view

3. **Rankings & Leaderboard**
   - Database fields exist for `singles_ranking` and `doubles_ranking`
   - No calculation algorithm implemented
   - Leaderboard frontend exists but shows no data
   - No Elo or point-based ranking system

4. **Calendar & Scheduling**
   - No real conflict detection (backend doesn't check overlapping matches)
   - No integration with external calendars (Google Calendar, iCal)
   - No notifications for upcoming matches
   - Time zone handling not implemented

5. **Doubles Match Support**
   - Schema supports doubles (team1_player1_id, team1_player2_id, etc.)
   - UI has doubles toggle but backend logic incomplete
   - No team formation or partner matching features

6. **League Management**
   - Public vs private leagues exists but no discovery mechanism
   - No league admin dashboard
   - Can't remove players from leagues
   - No league settings (match duration, scoring rules, season dates)

7. **User Profiles & Social Features**
   - No user profiles
   - No player statistics (win/loss record, head-to-head)
   - No friend system or player search
   - No messaging or comments

8. **Advanced Features Not Started**
   - Court/venue management
   - Equipment tracking (racquets, balls)
   - Tournament brackets
   - Availability scheduling (block out times)
   - Mobile app or PWA
   - Email notifications
   - Payment integration (for league fees, court bookings)

---

## Your Mission: Transform This Into a Production-Ready Tennis Scheduler

### Core Objectives

#### Phase 1: Foundation & Security (Priority: CRITICAL)
1. **Implement Full JWT Authentication**
   - Add JWT middleware to all protected routes
   - Update frontend to store and send JWT tokens in Authorization headers
   - Implement token refresh mechanism
   - Add proper logout functionality
   - Create auth context provider in Next.js

2. **Fix Data Consistency**
   - Standardize API response formats (use consistent field names)
   - Add proper error handling and validation on all endpoints
   - Implement database transactions for multi-step operations
   - Add data integrity constraints and foreign key relationships

3. **Calendar Conflict Detection**
   - Implement backend validation to prevent double-booking
   - Check for overlapping match times when creating/accepting matches
   - Add configurable buffer time between matches (default: 15 minutes)
   - Show conflicts in UI before match creation

#### Phase 2: Core User Experience (Priority: HIGH)
1. **Match Management Workflow**
   - Complete the match lifecycle: Create → Pending → Accepted → Scheduled → In Progress → Completed
   - Add ability to reschedule matches
   - Implement match reminders (24h, 1h before)
   - Add check-in functionality when match starts

2. **Score Entry & Match Results**
   - Create score entry UI (support multiple formats: single game, 3-set match, tiebreakers)
   - Add validation for tennis scoring rules
   - Implement winner determination
   - Show match history and results in player dashboard
   - Add match statistics (aces, winners, unforced errors - optional advanced feature)

3. **Rankings System**
   - Design ranking algorithm (recommendation: Elo-based system for fairness)
   - Calculate rankings after each completed match
   - Separate singles and doubles rankings
   - Add ranking history and trends
   - Display rankings in league leaderboard with win/loss records

4. **User Profiles**
   - Create player profile page with:
     - Basic info (name, email, skill level, location)
     - Photo upload
     - Playing style and preferences
     - Match history and statistics
     - Ranking badges/achievements
   - Make profiles viewable by other league members
   - Add profile editing functionality

#### Phase 3: League & Social Features (Priority: MEDIUM)
1. **Enhanced League Management**
   - League admin dashboard with:
     - Member management (approve, remove, change roles)
     - League settings (match format, ranking rules, season schedule)
     - League statistics and activity feed
   - Season management (start/end dates, playoffs)
   - Division/flight system for large leagues
   - League chat or bulletin board

2. **Player Discovery & Matching**
   - Advanced player search (by skill level, location, availability)
   - Suggested opponents based on ranking and availability
   - Friend/connection system
   - Player availability calendar (block out unavailable times)
   - Quick match feature (find available players now)

3. **Notification System**
   - Email notifications for:
     - Match requests received
     - Match acceptance/rejection
     - Match reminders
     - League invitations
     - Ranking changes
   - In-app notification center
   - Configurable notification preferences

4. **Mobile Responsiveness & PWA**
   - Ensure all pages are fully responsive
   - Add PWA manifest and service workers
   - Enable "Add to Home Screen" functionality
   - Offline mode for viewing schedule
   - Push notifications for mobile

#### Phase 4: Advanced Features (Priority: LOW - Nice to Have)
1. **Venue & Court Management**
   - Add venues table (name, address, number of courts, amenities)
   - Associate matches with specific courts
   - Court availability calendar
   - Integration with court booking systems

2. **Tournament System**
   - Create tournaments with bracket generation
   - Support single elimination, double elimination, round-robin
   - Tournament registration and seeding
   - Live tournament brackets view
   - Tournament chat and standings

3. **Analytics & Insights**
   - Player performance analytics (win rate trends, opponent analysis)
   - League health metrics (activity level, match completion rate)
   - Heat maps for court usage
   - Personalized improvement suggestions

4. **Payment Integration**
   - Stripe integration for league fees
   - Court rental payments
   - Split payments for court bookings
   - Automated refunds

5. **External Integrations**
   - Google Calendar sync (export matches to calendar)
   - Weather API integration (show weather for match date)
   - Map integration for court locations
   - Social media sharing (match results, achievements)

---

## Technical Requirements & Best Practices

### Backend (Rust/Actix-Web)

**Architecture Principles:**
- Follow RESTful API design patterns
- Keep controllers thin, move business logic to service layer
- Use Diesel migrations for all schema changes
- Write integration tests for all critical flows
- Implement proper error handling with custom error types

**Code Quality:**
```rust
// Example: Proper error handling
use actix_web::{error::ResponseError, HttpResponse};
use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
pub enum ApiError {
    #[display(fmt = "Internal server error")]
    InternalError,
    #[display(fmt = "Bad request: {}", message)]
    BadRequest { message: String },
    #[display(fmt = "Unauthorized")]
    Unauthorized,
    #[display(fmt = "Not found")]
    NotFound,
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::InternalError => HttpResponse::InternalServerError().json(/* ... */),
            ApiError::BadRequest { message } => HttpResponse::BadRequest().json(/* ... */),
            ApiError::Unauthorized => HttpResponse::Unauthorized().json(/* ... */),
            ApiError::NotFound => HttpResponse::NotFound().json(/* ... */),
        }
    }
}
```

**Database Best Practices:**
- Use database constraints for data integrity
- Add indexes for frequently queried fields (player_id, league_id, match datetime)
- Use transactions for operations that modify multiple tables
- Implement soft deletes for important records (matches, leagues)
- Consider database-level constraints for preventing conflicts

**Performance Considerations:**
- Implement connection pooling (already using r2d2)
- Add caching layer for frequently accessed data (Redis recommended)
- Paginate large result sets
- Use database joins efficiently to avoid N+1 queries
- Add query logging and monitoring

### Frontend (Next.js/React)

**Architecture Principles:**
- Use React Server Components where appropriate
- Implement proper loading and error states
- Create reusable component library
- Separate business logic from presentation (custom hooks)
- Follow Next.js App Router best practices

**Component Structure:**
```
app/
  components/
    ui/                    # Reusable UI components (Button, Card, Modal)
    features/              # Feature-specific components
      matches/
        MatchCard.jsx
        MatchScheduler.jsx
        ScoreEntry.jsx
      leagues/
        LeagueCard.jsx
        LeaderboardTable.jsx
    layout/                # Layout components (Header, Footer, Sidebar)
  hooks/                   # Custom React hooks
    useAuth.js
    useMatches.js
    useNotifications.js
  lib/
    api.js                 # API client functions
    utils.js               # Utility functions
  contexts/
    AuthContext.js         # Authentication state
    NotificationContext.js # Notification management
```

**State Management:**
- Use React Context for global state (auth, notifications)
- Consider adding Zustand or Jotai for complex state management
- Use SWR or React Query for server state caching
- Implement optimistic updates for better UX

**UI/UX Guidelines:**
- Maintain consistent dark theme (current design is good)
- Add loading skeletons for better perceived performance
- Implement toast notifications for user feedback
- Ensure WCAG 2.1 Level AA accessibility
- Add keyboard navigation support
- Use proper semantic HTML

**Error Handling:**
```javascript
// Example: Consistent error handling
async function scheduleMatch(matchData) {
  try {
    const response = await fetch('/api/matches', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Authorization': `Bearer ${getToken()}`,
      },
      body: JSON.stringify(matchData),
    });

    if (!response.ok) {
      const error = await response.json();
      throw new Error(error.message || 'Failed to schedule match');
    }

    const data = await response.json();
    toast.success('Match scheduled successfully');
    return data;
  } catch (error) {
    toast.error(error.message);
    console.error('Schedule match error:', error);
    throw error;
  }
}
```

### Testing Strategy

**Backend Testing:**
- Unit tests for business logic functions
- Integration tests for API endpoints (already started in tests/)
- Test database operations with test database
- Test authentication and authorization flows
- Load testing for performance bottlenecks

**Frontend Testing:**
- Component tests with Jest and React Testing Library (structure exists)
- E2E tests with Playwright or Cypress
- Accessibility testing with axe-core
- Visual regression testing (optional)

### DevOps & Deployment

**Development Environment:**
- Docker Compose for local development (already configured)
- Hot reloading for both backend and frontend
- Environment variable management (.env files)
- Database seeding script for development data

**Production Considerations:**
- Deploy backend as Docker container (already Dockerized)
- Use Vercel/Netlify for Next.js frontend
- Set up CI/CD pipeline (GitHub Actions)
- Implement logging and monitoring (Sentry, DataDog)
- Set up database backups
- Use environment-specific configuration

---

## Suggested Implementation Order

### Sprint 1 (Week 1-2): Security & Stability
1. Implement JWT authentication end-to-end
2. Add authentication middleware to backend
3. Update frontend to use JWT tokens
4. Fix data consistency issues
5. Add comprehensive error handling
6. Write tests for authentication flow

### Sprint 2 (Week 3-4): Core Match Experience
1. Implement calendar conflict detection (backend)
2. Build score entry UI and backend
3. Complete match status transitions
4. Add match history view
5. Create user profile pages
6. Implement basic ranking algorithm

### Sprint 3 (Week 5-6): League Enhancement
1. Build league admin dashboard
2. Enhance player discovery and search
3. Add notification system foundation
4. Implement email notifications
5. Add in-app notifications
6. Improve mobile responsiveness

### Sprint 4 (Week 7-8): Social & Polish
1. Add friend/connection system
2. Implement availability calendar
3. Build tournament basics (if time permits)
4. Performance optimization
5. Comprehensive testing
6. Documentation and deployment prep

---

## API Design Standards

### Request/Response Format
All API responses should follow this structure:

```json
// Success Response
{
  "success": true,
  "data": { /* response data */ },
  "message": "Operation successful",
  "timestamp": "2025-01-15T10:30:00Z"
}

// Error Response
{
  "success": false,
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid input",
    "details": { /* field-specific errors */ }
  },
  "timestamp": "2025-01-15T10:30:00Z"
}
```

### Authentication Header
```
Authorization: Bearer <jwt_token>
```

### Pagination
```
GET /api/matches?page=1&limit=20&sort=-datetime

Response:
{
  "success": true,
  "data": {
    "items": [...],
    "pagination": {
      "page": 1,
      "limit": 20,
      "total": 156,
      "totalPages": 8
    }
  }
}
```

---

## Database Schema Enhancements Needed

### New Tables to Create:

```sql
-- User Profiles
CREATE TABLE player_profiles (
    player_id VARCHAR(50) PRIMARY KEY REFERENCES players(name),
    bio TEXT,
    avatar_url VARCHAR(255),
    location VARCHAR(100),
    playing_style VARCHAR(50),
    preferred_hand VARCHAR(10), -- 'right', 'left'
    years_playing INT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Notifications
CREATE TABLE notifications (
    notification_id SERIAL PRIMARY KEY,
    player_id VARCHAR(50) REFERENCES players(name),
    type VARCHAR(50) NOT NULL, -- 'match_request', 'match_reminder', 'league_invite', etc.
    title VARCHAR(255) NOT NULL,
    message TEXT,
    related_entity_type VARCHAR(50), -- 'match', 'league', 'player'
    related_entity_id VARCHAR(50),
    is_read BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Venues/Courts
CREATE TABLE venues (
    venue_id SERIAL PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    address VARCHAR(255),
    city VARCHAR(100),
    state VARCHAR(50),
    zip_code VARCHAR(20),
    court_count INT DEFAULT 1,
    surface_type VARCHAR(50), -- 'hard', 'clay', 'grass', 'carpet'
    indoor BOOLEAN DEFAULT FALSE,
    amenities TEXT[], -- array of amenities
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Match History (for storing detailed match info)
CREATE TABLE match_details (
    match_detail_id SERIAL PRIMARY KEY,
    match_id INT REFERENCES matches(id),
    set_number INT NOT NULL,
    player1_games INT DEFAULT 0,
    player2_games INT DEFAULT 0,
    tiebreak_score VARCHAR(20), -- e.g., "7-5"
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Player Availability
CREATE TABLE player_availability (
    availability_id SERIAL PRIMARY KEY,
    player_id VARCHAR(50) REFERENCES players(name),
    day_of_week INT, -- 0=Sunday, 6=Saturday
    start_time TIME,
    end_time TIME,
    is_recurring BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Friendships
CREATE TABLE friendships (
    friendship_id SERIAL PRIMARY KEY,
    player1_id VARCHAR(50) REFERENCES players(name),
    player2_id VARCHAR(50) REFERENCES players(name),
    status VARCHAR(20) DEFAULT 'pending', -- 'pending', 'accepted', 'blocked'
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(player1_id, player2_id)
);
```

### Schema Modifications:

```sql
-- Add to existing matches table
ALTER TABLE matches ADD COLUMN venue_id INT REFERENCES venues(venue_id);
ALTER TABLE matches ADD COLUMN court_number INT;
ALTER TABLE matches ADD COLUMN is_practice BOOLEAN DEFAULT FALSE;

-- Add to existing leagues table
ALTER TABLE leagues ADD COLUMN season_start DATE;
ALTER TABLE leagues ADD COLUMN season_end DATE;
ALTER TABLE leagues ADD COLUMN max_members INT;
ALTER TABLE leagues ADD COLUMN league_type VARCHAR(50) DEFAULT 'recreational'; -- 'competitive', 'recreational', 'social'

-- Add soft delete support
ALTER TABLE matches ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE leagues ADD COLUMN deleted_at TIMESTAMP;
```

---

## Ranking Algorithm Recommendation

Implement an **Elo-based ranking system** modified for tennis:

```rust
// Pseudocode for Elo calculation
fn calculate_new_ratings(winner_rating: f64, loser_rating: f64, k_factor: f64) -> (f64, f64) {
    let expected_winner = 1.0 / (1.0 + 10.0_f64.powf((loser_rating - winner_rating) / 400.0));
    let expected_loser = 1.0 / (1.0 + 10.0_f64.powf((winner_rating - loser_rating) / 400.0));
    
    let new_winner_rating = winner_rating + k_factor * (1.0 - expected_winner);
    let new_loser_rating = loser_rating + k_factor * (0.0 - expected_loser);
    
    (new_winner_rating, new_loser_rating)
}

// K-factor adjustments:
// - New players: K=40 (high volatility)
// - Established players: K=20 (moderate)
// - Top players: K=10 (stable)
```

**Features:**
- Start all players at 1500 rating
- Adjust K-factor based on games played
- Separate ratings for singles and doubles
- Consider match importance (league matches weighted higher than casual)
- Display as letter grades (A+, A, B+, etc.) for user-friendliness

---

## UI/UX Enhancements

### Dashboard Improvements
- Add quick stats at top (upcoming matches, win rate, current ranking)
- Show pending action items (matches to accept, scores to enter)
- Recent activity feed
- Quick access to most played opponents

### Match Scheduling Flow
1. Click "Schedule Match" → Modal opens with player's calendar
2. Select date/time → System checks conflicts in real-time
3. Add location → Suggest nearby venues or previous locations
4. Add notes → Optional message to opponent
5. Submit → Opponent receives notification
6. Opponent views in dashboard → Accept/Decline/Propose Alternative

### Mobile Experience
- Bottom navigation bar (Dashboard, Leagues, Matches, Profile)
- Swipe gestures for match accept/reject
- Touch-friendly date pickers
- Simplified forms for mobile
- Progressive Web App with offline support

---

## Performance Targets

### Backend
- API response time: < 200ms (p95)
- Database query time: < 50ms (p95)
- Support 1000 concurrent users
- 99.9% uptime

### Frontend
- First Contentful Paint: < 1.5s
- Time to Interactive: < 3s
- Lighthouse Performance Score: > 90
- Bundle size: < 300KB (gzipped)

---

## Security Checklist

- [ ] JWT tokens with secure expiration (24h access, 7d refresh)
- [ ] Password requirements (min 8 chars, complexity rules)
- [ ] Rate limiting on authentication endpoints
- [ ] SQL injection prevention (using Diesel parameterization)
- [ ] XSS protection (React auto-escaping + CSP headers)
- [ ] CSRF protection for state-changing operations
- [ ] HTTPS enforcement in production
- [ ] Secure HTTP headers (HSTS, X-Frame-Options, etc.)
- [ ] Input validation on all endpoints
- [ ] Sensitive data encryption at rest
- [ ] Audit logging for admin actions
- [ ] Regular dependency updates (Dependabot)

---

## Documentation Requirements

1. **API Documentation**
   - Complete OpenAPI/Swagger spec (started in docs/openapi.yaml)
   - Example requests/responses for all endpoints
   - Authentication guide
   - Error code reference

2. **User Documentation**
   - Getting started guide
   - How to schedule a match
   - How to create/join a league
   - FAQ section

3. **Developer Documentation**
   - Setup instructions (local development)
   - Database schema diagram
   - Architecture overview
   - Contributing guidelines
   - Deployment guide

---

## Success Metrics

### User Engagement
- Daily Active Users (DAU)
- Matches scheduled per week
- Match completion rate
- Average session duration

### Product Health
- User retention (D1, D7, D30)
- Match acceptance rate
- Time from registration to first match
- League join rate

### Technical Health
- API error rate
- Average response time
- Uptime percentage
- Bug resolution time

---

## Final Notes

### Current TODO Items from Codebase
- ✅ Fix accept and reject for pending requests - DONE
- ✅ Ensure pending requests are shown accurately - DONE
- ✅ Add match requests in a league - DONE
- ✅ Add match acceptance feature - DONE
- ⏳ Handle calendar updates - IN PROGRESS (UI done, needs backend)
- ⏳ Handle calendar conflicts - IN PROGRESS (needs backend validation)

### Known Technical Debt
- JWT infrastructure exists but isn't used
- `appointments` table is partially deprecated (migrate fully to `matches`)
- Inconsistent field naming (player_id sometimes string, sometimes int)
- Mock data in frontend for player schedules (see `getMockPlayerSchedule()`)
- Tests exist but incomplete coverage

### Development Philosophy
- **User experience first**: Features should be intuitive and delightful
- **Mobile-friendly**: Design for mobile, enhance for desktop
- **Performance matters**: Fast apps feel professional
- **Security is non-negotiable**: Protect user data at all costs
- **Test everything**: Bugs in production are expensive
- **Keep it simple**: Don't over-engineer, iterate based on feedback

---

## Getting Started

1. **Review the existing codebase** thoroughly
2. **Set up your development environment**:
   ```bash
   cd tennis_scheduler
   make run  # Starts Docker containers
   cd ../tennis-scheduler-web
   npm install
   npm run dev
   ```
3. **Start with Phase 1 (Security & Stability)**
4. **Make incremental improvements** - commit often
5. **Write tests as you go** - don't defer testing
6. **Keep the frontend and backend in sync** - update both together
7. **Document as you build** - update API docs when adding endpoints

---

## Questions to Consider

As you build, think about:
- How do we handle different time zones for players in different locations?
- Should we support team/club accounts (multiple players under one organization)?
- How do we prevent abuse (spam match requests, fake accounts)?
- What happens to match history when a player deletes their account?
- How do we handle league seasons and resetting rankings?
- Should we support different scoring systems (no-ad, pro set, USTA)?
- How do we make the app appealing to different skill levels (beginners vs advanced)?

---

## Resources

- **Rust/Actix-Web**: https://actix.rs/docs/
- **Diesel ORM**: https://diesel.rs/guides/getting-started
- **Next.js 15**: https://nextjs.org/docs
- **Tailwind CSS**: https://tailwindcss.com/docs
- **Tennis Scoring**: https://www.usta.com/en/home/improve/tips-and-instruction/tennis-scoring-rules.html
- **Elo Rating System**: https://en.wikipedia.org/wiki/Elo_rating_system

---

Good luck building an amazing tennis scheduler! 🎾

Remember: **Start small, iterate fast, and focus on user value.** The best apps are built incrementally based on real user feedback, not by trying to build everything at once.


#!/bin/bash

# Tennis Scheduler - Database Seeding Script
# This script creates test users and sample data for testing

set -e

echo "🎾 Tennis Scheduler - Database Seeding Script"
echo "=============================================="
echo ""

# Database connection details
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-tennis_scheduler}"
DB_USER="${DB_USER:-postgres}"
DB_PASS="${DB_PASS:-mysecretpassword}"

echo "📊 Connecting to database: $DB_NAME@$DB_HOST:$DB_PORT"
echo ""

# Wait for database to be ready
echo "⏳ Waiting for database to be ready..."
until PGPASSWORD=$DB_PASS psql -h "$DB_HOST" -U "$DB_USER" -d "$DB_NAME" -c '\q' 2>/dev/null; do
  sleep 1
done
echo "✅ Database is ready!"
echo ""

# Run migrations
echo "🔧 Running database migrations..."
cd "$(dirname "$0")"
if [ -f "./migrations/2025-12-25-schema-enhancements/up.sql" ]; then
    PGPASSWORD=$DB_PASS psql -h "$DB_HOST" -U "$DB_USER" -d "$DB_NAME" -f ./migrations/2025-12-25-schema-enhancements/up.sql
    echo "✅ Migrations complete!"
else
    echo "⚠️  Migration file not found, skipping..."
fi
echo ""

# Seed test data
echo "🌱 Seeding test data..."
PGPASSWORD=$DB_PASS psql -h "$DB_HOST" -U "$DB_USER" -d "$DB_NAME" <<EOF

-- Clear existing test data (optional - comment out if you want to keep existing data)
-- DELETE FROM match_history;
-- DELETE FROM notifications;
-- DELETE FROM matches;
-- DELETE FROM player_leagues;
-- DELETE FROM league_join_requests;
-- DELETE FROM leagues;
-- DELETE FROM players;

-- Insert test players with hashed passwords (password for all: "tennis123")
-- Using bcrypt hash with cost 10 for "tennis123"
INSERT INTO players (name, email, password, skill_level, role, phone, created_at)
VALUES
    ('alice_smith', 'alice@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'advanced', 'player', '555-0101', NOW()),
    ('bob_jones', 'bob@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'intermediate', 'player', '555-0102', NOW()),
    ('carol_white', 'carol@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'advanced', 'player', '555-0103', NOW()),
    ('david_brown', 'david@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'beginner', 'player', '555-0104', NOW()),
    ('emma_wilson', 'emma@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'intermediate', 'player', '555-0105', NOW()),
    ('frank_davis', 'frank@example.com', '\$2b\$10\$rKzDwKjNYGQVGWlZYZ3yj.YXHdJ5qWV4ZvYk4gN9J6FGJZYr8gHGi', 'advanced', 'admin', '555-0106', NOW())
ON CONFLICT (email) DO NOTHING;

-- Insert test leagues
INSERT INTO leagues (league_name, description, skill_level, created_by, is_public, created_at)
VALUES
    ('Downtown Tennis League', 'Competitive league for downtown players', 'intermediate', 'frank_davis', true, NOW()),
    ('Weekend Warriors', 'Casual matches on weekends', 'beginner', 'alice_smith', true, NOW()),
    ('Advanced Players Club', 'High-level competitive play', 'advanced', 'carol_white', false, NOW())
ON CONFLICT (league_name) DO NOTHING;

-- Add players to leagues
INSERT INTO player_leagues (player_id, league_id, role, singles_rating, doubles_rating, games_played, wins, losses, joined_at)
VALUES
    ('alice_smith', 'Downtown Tennis League', 'admin', 1650.0, 1600.0, 15, 10, 5, NOW()),
    ('bob_jones', 'Downtown Tennis League', 'player', 1520.0, 1480.0, 12, 6, 6, NOW()),
    ('carol_white', 'Downtown Tennis League', 'player', 1680.0, 1650.0, 20, 14, 6, NOW()),
    ('emma_wilson', 'Downtown Tennis League', 'player', 1550.0, 1520.0, 10, 5, 5, NOW()),
    ('alice_smith', 'Weekend Warriors', 'admin', 1580.0, 1550.0, 8, 5, 3, NOW()),
    ('david_brown', 'Weekend Warriors', 'player', 1420.0, 1400.0, 6, 2, 4, NOW()),
    ('emma_wilson', 'Weekend Warriors', 'player', 1500.0, 1480.0, 7, 4, 3, NOW()),
    ('carol_white', 'Advanced Players Club', 'admin', 1720.0, 1700.0, 25, 18, 7, NOW()),
    ('frank_davis', 'Advanced Players Club', 'player', 1700.0, 1680.0, 22, 15, 7, NOW())
ON CONFLICT (player_id, league_id) DO NOTHING;

-- Insert sample matches (upcoming and past)
INSERT INTO matches (match_type, player1_id, player2_id, league_id, datetime, location, status, notes, created_at)
VALUES
    -- Upcoming matches
    ('Singles', 'alice_smith', 'bob_jones', 'Downtown Tennis League', '2025-12-28T14:00:00', 'Downtown Court 1', 'Scheduled', 'Regular league match', NOW()),
    ('Singles', 'carol_white', 'emma_wilson', 'Downtown Tennis League', '2025-12-29T10:00:00', 'Downtown Court 2', 'Pending', 'Match request', NOW()),
    ('Doubles', 'alice_smith', NULL, 'Weekend Warriors', '2025-12-30T15:00:00', 'Central Park Courts', 'Scheduled', 'Doubles match', NOW()),
    
    -- Past completed matches
    ('Singles', 'alice_smith', 'carol_white', 'Downtown Tennis League', '2025-12-20T14:00:00', 'Downtown Court 1', 'Completed', 'Great match!', NOW()),
    ('Singles', 'bob_jones', 'emma_wilson', 'Downtown Tennis League', '2025-12-21T16:00:00', 'Downtown Court 2', 'Completed', 'Close game', NOW())
ON CONFLICT DO NOTHING;

-- Update completed matches with scores
UPDATE matches
SET 
    set1_player1_games = 6,
    set1_player2_games = 4,
    set2_player1_games = 6,
    set2_player2_games = 3,
    winner_id = 'alice_smith',
    score = '6-4, 6-3',
    completed_at = '2025-12-20T15:30:00'
WHERE player1_id = 'alice_smith' AND player2_id = 'carol_white' AND status = 'Completed';

UPDATE matches
SET 
    set1_player1_games = 7,
    set1_player2_games = 6,
    set2_player1_games = 4,
    set2_player2_games = 6,
    set3_player1_games = 6,
    set3_player2_games = 4,
    winner_id = 'bob_jones',
    score = '7-6, 4-6, 6-4',
    completed_at = '2025-12-21T17:45:00'
WHERE player1_id = 'bob_jones' AND player2_id = 'emma_wilson' AND status = 'Completed';

-- Insert sample notifications
INSERT INTO notifications (player_id, type, title, message, related_entity_type, related_entity_id, is_read, created_at)
VALUES
    ('bob_jones', 'match_request', 'New Match Request', 'alice_smith has challenged you to a match', 'match', '1', false, NOW()),
    ('emma_wilson', 'match_reminder', 'Match Tomorrow', 'You have a match scheduled with carol_white tomorrow at 10:00 AM', 'match', '2', false, NOW()),
    ('alice_smith', 'match_completed', 'Match Result Recorded', 'You won against carol_white (6-4, 6-3)', 'match', '4', true, NOW())
ON CONFLICT DO NOTHING;

EOF

echo "✅ Test data seeded successfully!"
echo ""
echo "📋 Test User Credentials"
echo "========================"
echo ""
echo "All users have password: tennis123"
echo ""
echo "1. Alice Smith (Advanced Player, Admin)"
echo "   Email: alice@example.com"
echo "   Username: alice_smith"
echo ""
echo "2. Bob Jones (Intermediate Player)"
echo "   Email: bob@example.com"
echo "   Username: bob_jones"
echo ""
echo "3. Carol White (Advanced Player, Admin)"
echo "   Email: carol@example.com"
echo "   Username: carol_white"
echo ""
echo "4. David Brown (Beginner Player)"
echo "   Email: david@example.com"
echo "   Username: david_brown"
echo ""
echo "5. Emma Wilson (Intermediate Player)"
echo "   Email: emma@example.com"
echo "   Username: emma_wilson"
echo ""
echo "6. Frank Davis (Advanced Player, System Admin)"
echo "   Email: frank@example.com"
echo "   Username: frank_davis"
echo ""
echo "🎾 Database seeding complete!"


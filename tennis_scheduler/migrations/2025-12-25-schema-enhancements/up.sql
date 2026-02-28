-- Add new fields to matches table for scoring
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set1_player1_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set1_player2_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set2_player1_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set2_player2_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set3_player1_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS set3_player2_games INT DEFAULT 0;
ALTER TABLE matches ADD COLUMN IF NOT EXISTS completed_at TIMESTAMP;

-- Add ranking fields to player_leagues
ALTER TABLE player_leagues ADD COLUMN IF NOT EXISTS singles_rating DOUBLE PRECISION DEFAULT 1500.0;
ALTER TABLE player_leagues ADD COLUMN IF NOT EXISTS doubles_rating DOUBLE PRECISION DEFAULT 1500.0;
ALTER TABLE player_leagues ADD COLUMN IF NOT EXISTS games_played INT DEFAULT 0;
ALTER TABLE player_leagues ADD COLUMN IF NOT EXISTS wins INT DEFAULT 0;
ALTER TABLE player_leagues ADD COLUMN IF NOT EXISTS losses INT DEFAULT 0;

-- Create match_history table for tracking rating changes
CREATE TABLE IF NOT EXISTS match_history (
    history_id SERIAL PRIMARY KEY,
    match_id INT REFERENCES matches(id),
    player_id VARCHAR(50),
    rating_before DOUBLE PRECISION,
    rating_after DOUBLE PRECISION,
    rating_change DOUBLE PRECISION,
    match_result VARCHAR(10), -- 'win' or 'loss'
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create notifications table
CREATE TABLE IF NOT EXISTS notifications (
    notification_id SERIAL PRIMARY KEY,
    player_id VARCHAR(50) NOT NULL,
    type VARCHAR(50) NOT NULL,
    title VARCHAR(255) NOT NULL,
    message TEXT,
    related_entity_type VARCHAR(50),
    related_entity_id VARCHAR(50),
    is_read BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_notifications_player ON notifications(player_id);
CREATE INDEX IF NOT EXISTS idx_notifications_created ON notifications(created_at);
CREATE INDEX IF NOT EXISTS idx_matches_datetime ON matches(datetime);
CREATE INDEX IF NOT EXISTS idx_player_leagues_rating ON player_leagues(singles_rating DESC, doubles_rating DESC);


-- Rollback migrations
ALTER TABLE matches DROP COLUMN IF EXISTS set1_player1_games;
ALTER TABLE matches DROP COLUMN IF EXISTS set1_player2_games;
ALTER TABLE matches DROP COLUMN IF EXISTS set2_player1_games;
ALTER TABLE matches DROP COLUMN IF EXISTS set2_player2_games;
ALTER TABLE matches DROP COLUMN IF EXISTS set3_player1_games;
ALTER TABLE matches DROP COLUMN IF EXISTS set3_player2_games;
ALTER TABLE matches DROP COLUMN IF EXISTS completed_at;

ALTER TABLE player_leagues DROP COLUMN IF EXISTS singles_rating;
ALTER TABLE player_leagues DROP COLUMN IF EXISTS doubles_rating;
ALTER TABLE player_leagues DROP COLUMN IF EXISTS games_played;
ALTER TABLE player_leagues DROP COLUMN IF EXISTS wins;
ALTER TABLE player_leagues DROP COLUMN IF EXISTS losses;

DROP TABLE IF EXISTS match_history;
DROP TABLE IF EXISTS notifications;

DROP INDEX IF EXISTS idx_notifications_player;
DROP INDEX IF EXISTS idx_notifications_created;
DROP INDEX IF EXISTS idx_matches_datetime;
DROP INDEX IF EXISTS idx_player_leagues_rating;


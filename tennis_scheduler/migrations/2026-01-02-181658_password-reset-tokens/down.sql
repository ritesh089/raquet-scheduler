-- Drop indexes
DROP INDEX IF EXISTS idx_players_verification_token;
DROP INDEX IF EXISTS idx_password_reset_tokens_player_id;
DROP INDEX IF EXISTS idx_password_reset_tokens_token;

-- Drop password reset tokens table
DROP TABLE IF EXISTS password_reset_tokens;

-- Remove email verification columns from players table
ALTER TABLE players 
DROP COLUMN IF EXISTS verification_token_expires_at,
DROP COLUMN IF EXISTS verification_token,
DROP COLUMN IF EXISTS email_verified;

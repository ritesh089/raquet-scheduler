CREATE TABLE league_join_requests (
    request_id SERIAL PRIMARY KEY,
    league_id VARCHAR(50) NOT NULL,
    player_id VARCHAR(50) NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'pending',
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    notes TEXT
);

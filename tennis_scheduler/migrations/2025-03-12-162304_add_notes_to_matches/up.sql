-- Your SQL goes here

-- Add notes column to matches table
ALTER TABLE matches ADD COLUMN IF NOT EXISTS notes TEXT;

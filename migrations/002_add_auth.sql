-- Create users table
CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY,
    email TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at DATETIME NOT NULL,
    updated_at DATETIME NOT NULL
);

-- Add user_id to forms table
ALTER TABLE forms ADD COLUMN user_id TEXT;

-- Create index for user_id
CREATE INDEX IF NOT EXISTS idx_forms_user_id ON forms(user_id);

-- Update existing forms to have a default user (for migration purposes)
-- This will be handled in the application code
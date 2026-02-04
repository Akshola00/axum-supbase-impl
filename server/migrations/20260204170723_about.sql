-- Add migration script here
-- tbale that a user can say something about another user, and that information is stored in the database
CREATE TABLE about_info (
    id SERIAL PRIMARY KEY,
    creator_id UUID NOT NULL,
    user_id UUID NOT NULL,
    about TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
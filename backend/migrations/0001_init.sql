-- Initial Workflow Builder schema.
-- Users, workflows, integrations, plans and subscriptions live in PostgreSQL;
-- workflow definitions, executions, integration credentials and metadata live
-- in MongoDB.

CREATE TYPE integration_type AS ENUM (
    'openai',
    'claude',
    'google',
    'zapier',
    'n8n',
    'email',
    'whatsapp',
    'custom'
);

CREATE TYPE billing_interval AS ENUM ('monthly', 'yearly');

CREATE TYPE subscription_status AS ENUM (
    'active',
    'pastdue',
    'canceled',
    'unpaid',
    'trialing'
);

CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    first_name TEXT,
    last_name TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    is_admin BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS workflows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS workflows_user_id_idx ON workflows (user_id);

CREATE TABLE IF NOT EXISTS plans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL,
    price INTEGER NOT NULL CHECK (price >= 0),
    billing_interval billing_interval NOT NULL,
    features TEXT[] NOT NULL DEFAULT '{}',
    workflow_limit INTEGER NOT NULL CHECK (workflow_limit >= 0),
    execution_limit INTEGER NOT NULL CHECK (execution_limit >= 0),
    storage_limit INTEGER NOT NULL CHECK (storage_limit >= 0),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    plan_id UUID NOT NULL REFERENCES plans(id),
    status subscription_status NOT NULL DEFAULT 'active',
    current_period_start TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    current_period_end TIMESTAMPTZ NOT NULL,
    cancel_at_period_end BOOLEAN NOT NULL DEFAULT FALSE,
    payment_provider TEXT,
    payment_provider_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS subscriptions_user_id_idx ON subscriptions (user_id);

CREATE TABLE IF NOT EXISTS integrations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    integration_type integration_type NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS integrations_user_id_idx ON integrations (user_id);

-- Default subscription plans (safe to re-run).
INSERT INTO plans (name, description, price, billing_interval, features, workflow_limit, execution_limit, storage_limit)
SELECT 'Free', 'Get started with basic workflow automation', 0, 'monthly',
       ARRAY['3 active workflows', '100 executions / month', '50 MB storage'], 3, 100, 50
WHERE NOT EXISTS (SELECT 1 FROM plans WHERE name = 'Free');

INSERT INTO plans (name, description, price, billing_interval, features, workflow_limit, execution_limit, storage_limit)
SELECT 'Pro', 'For teams running production automations', 2900, 'monthly',
       ARRAY['50 active workflows', '10000 executions / month', '10 GB storage', 'Priority support'], 50, 10000, 10240
WHERE NOT EXISTS (SELECT 1 FROM plans WHERE name = 'Pro');

INSERT INTO plans (name, description, price, billing_interval, features, workflow_limit, execution_limit, storage_limit)
SELECT 'Enterprise', 'Unlimited scale with dedicated support', 9900, 'monthly',
       ARRAY['Unlimited workflows', 'Unlimited executions', '100 GB storage', 'Dedicated support'], 1000000, 100000000, 102400
WHERE NOT EXISTS (SELECT 1 FROM plans WHERE name = 'Enterprise');

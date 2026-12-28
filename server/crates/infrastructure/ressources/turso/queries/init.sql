CREATE TABLE agent (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    id_str VARCHAR(100) NOT NULL UNIQUE,

    reverse_api_key VARCHAR(36) NOT NULL UNIQUE,
    disabled BOOLEAN NOT NULL DEFAULT FALSE
) STRICT;

CREATE TABLE service (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    id_str VARCHAR(100) NOT NULL UNIQUE,

    sync_agent_id INTEGER REFERENCES agent(id),
    agent_id INTEGER REFERENCES agent(id),

    sync_storage_id_str VARCHAR(100),
    last_sync TIMESTAMP,
    sync_time INTEGER,
    dirty BOOLEAN NOT NULL DEFAULT FALSE,
    disabled BOOLEAN NOT NULL DEFAULT FALSE
) STRICT;

CREATE TABLE backup_config (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    id_str VARCHAR(100) NOT NULL,

    service_id INTEGER NOT NULL REFERENCES service(id) ON DELETE CASCADE,

    last BIGINT
) STRICT;

CREATE TABLE ip_needs_update (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,

    service_trigger_id INTEGER NOT NULL REFERENCES service(id) ON DELETE CASCADE,
    service_updated_id INTEGER NOT NULL REFERENCES service(id) ON DELETE CASCADE
) STRICT;

CREATE TABLE user_variable (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    id_str VARCHAR(100) NOT NULL UNIQUE,

    value TEXT
) STRICT;

CREATE TABLE user_var_needs_update (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,

    service_id INTEGER NOT NULL REFERENCES service(id) ON DELETE CASCADE,
    user_variable_id INTEGER NOT NULL REFERENCES user_variable(id) ON DELETE CASCADE
) STRICT;

-- Supposed to have only one row, with the value being the last configuration
CREATE TABLE config (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,

    compare_value TEXT,
    last_raw TEXT
) STRICT;

INSERT INTO config (compare_value, last_raw) VALUES (NULL, NULL);

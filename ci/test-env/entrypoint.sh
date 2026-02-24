#!/usr/bin/env bash
set -euo pipefail

# ── PostgreSQL ───────────────────────────────────────────────
# Initialize the data directory and start the server as the postgres user.
PG_DATA="/var/lib/postgresql/data"

su - postgres -c "pg_ctlcluster $(pg_lsclusters -h | awk '{print $1}') main start" || {
    # Fallback: manual init if cluster doesn't exist yet
    su - postgres -c "initdb -D ${PG_DATA}"
    su - postgres -c "pg_ctl -D ${PG_DATA} -l /var/log/postgresql/logfile start"
}

# Wait for PostgreSQL to accept connections
until su - postgres -c "pg_isready -q"; do
    echo "Waiting for PostgreSQL..."
    sleep 1
done

# Create role and databases
su - postgres -c "psql -v ON_ERROR_STOP=1" <<-SQL
    CREATE ROLE warecached WITH LOGIN PASSWORD 'NPyCF5bWbwv5gYMbvnU96J6xykJqLteSQ8LaWeZWY2365c3u';
    CREATE DATABASE wc_userdb OWNER warecached;
    CREATE DATABASE wc_itemdb OWNER warecached;
SQL

echo "PostgreSQL ready."

# ── Mosquitto ────────────────────────────────────────────────
mosquitto -c /mosquitto/config/mosquitto.conf -d
sleep 1
if ! pgrep -x mosquitto > /dev/null; then
    echo "ERROR: Mosquitto failed to start. Check config/certs."
    exit 1
fi
echo "Mosquitto started."

# ── warecached ───────────────────────────────────────────────
# The config file is at /app/wcd_config.toml (WORKDIR is /app).
echo "Starting warecached..."
exec /app/warecached

#!/bin/sh
set -e

EMULATOR_HOST="${SPANNER_EMULATOR_REST:-spanner-emulator:9020}"

MAX_RETRIES=15
RETRY_INTERVAL=2
ATTEMPT=0

echo "Waiting for Spanner emulator to be ready..."
until curl -sf "http://${EMULATOR_HOST}/v1/projects/local-project/instances" > /dev/null 2>&1; do
  ATTEMPT=$((ATTEMPT + 1))
  if [ "$ATTEMPT" -ge "$MAX_RETRIES" ]; then
    echo "ERROR: Spanner emulator not ready after $((MAX_RETRIES * RETRY_INTERVAL))s. Giving up."
    exit 1
  fi
  echo "  emulator not ready, retrying in ${RETRY_INTERVAL}s... (attempt ${ATTEMPT}/${MAX_RETRIES})"
  sleep "$RETRY_INTERVAL"
done
echo "Emulator is ready."

echo "Creating Spanner instance..."
curl -s -X POST "http://${EMULATOR_HOST}/v1/projects/local-project/instances" \
  -H "Content-Type: application/json" \
  -d '{
    "instanceId": "test-instance",
    "instance": {
      "config": "emulator-config",
      "displayName": "Test Instance",
      "nodeCount": 1
    }
  }'

echo ""
echo "Creating Spanner database with Users table..."
curl -s -X POST "http://${EMULATOR_HOST}/v1/projects/local-project/instances/test-instance/databases" \
  -H "Content-Type: application/json" \
  -d '{
    "createStatement": "CREATE DATABASE `local-database`",
    "extraStatements": [
      "CREATE TABLE Users (UserId STRING(36) NOT NULL, FirstName STRING(100), LastName STRING(100)) PRIMARY KEY (UserId)"
    ]
  }'

echo ""
echo "Emulator initialization complete."

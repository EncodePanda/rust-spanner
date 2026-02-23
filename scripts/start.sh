#!/bin/sh
set -e

echo "Building and starting containers..."
docker compose up --build -d

echo "Tailing logs (Ctrl+C to stop watching, containers keep running)..."
docker compose logs -f &
LOGS_PID=$!

echo "Waiting for app to become ready..."
TIMEOUT=120
ELAPSED=0
until curl -s -o /dev/null -w '' http://localhost:3000/user 2>/dev/null; do
  if [ "$ELAPSED" -ge "$TIMEOUT" ]; then
    echo "Timeout: app not ready after ${TIMEOUT}s"
    kill $LOGS_PID 2>/dev/null || true
    exit 1
  fi
  sleep 2
  ELAPSED=$((ELAPSED + 2))
done

echo ""
echo "App is ready at http://localhost:3000"
kill $LOGS_PID 2>/dev/null || true

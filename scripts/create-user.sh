#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "Usage: $0 <first_name> <last_name>" >&2
  exit 1
fi

curl -s -X POST http://localhost:3000/user \
  -H "Content-Type: application/json" \
  -d "{\"first_name\": \"$1\", \"last_name\": \"$2\"}" | jq .

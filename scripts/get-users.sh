#!/usr/bin/env bash
set -euo pipefail

curl -s http://localhost:3000/user | jq .

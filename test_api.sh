#!/bin/bash

# Tennis Scheduler - Quick Test Script
# This script tests the basic functionality of the API

set -e

BACKEND_URL="${BACKEND_URL:-http://localhost:8080}"
API_URL="$BACKEND_URL/api"

echo "🎾 Tennis Scheduler - API Test Script"
echo "====================================="
echo ""
echo "Testing API at: $API_URL"
echo ""

# Color codes
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Test counter
TESTS_PASSED=0
TESTS_FAILED=0

test_endpoint() {
    local name=$1
    local method=$2
    local endpoint=$3
    local data=$4
    local expected_status=$5
    
    echo -n "Testing $name... "
    
    if [ -z "$data" ]; then
        response=$(curl -s -w "\n%{http_code}" -X "$method" "$API_URL$endpoint")
    else
        response=$(curl -s -w "\n%{http_code}" -X "$method" "$API_URL$endpoint" \
            -H "Content-Type: application/json" \
            -d "$data")
    fi
    
    status_code=$(echo "$response" | tail -n 1)
    body=$(echo "$response" | head -n -1)
    
    if [ "$status_code" -eq "$expected_status" ]; then
        echo -e "${GREEN}✓ PASSED${NC} (Status: $status_code)"
        TESTS_PASSED=$((TESTS_PASSED + 1))
        return 0
    else
        echo -e "${RED}✗ FAILED${NC} (Expected: $expected_status, Got: $status_code)"
        echo "Response: $body"
        TESTS_FAILED=$((TESTS_FAILED + 1))
        return 1
    fi
}

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "Authentication Tests"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Test login with existing user
test_endpoint "Login (alice)" "POST" "/login" \
    '{"email":"alice@example.com","password":"tennis123"}' 200

# Extract token from login response
TOKEN=$(curl -s -X POST "$API_URL/login" \
    -H "Content-Type: application/json" \
    -d '{"email":"alice@example.com","password":"tennis123"}' \
    | grep -o '"token":"[^"]*"' | sed 's/"token":"\(.*\)"/\1/' || echo "")

if [ -n "$TOKEN" ]; then
    echo -e "${GREEN}✓${NC} Token obtained: ${TOKEN:0:20}..."
else
    echo -e "${YELLOW}⚠${NC} Could not extract token, skipping authenticated tests"
fi

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "League Tests"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

test_endpoint "Get all leagues" "GET" "/leagues" "" 200

test_endpoint "Get specific league" "GET" "/leagues/Downtown%20Tennis%20League" "" 200

test_endpoint "Get league players" "GET" "/leagues/Downtown%20Tennis%20League/players" "" 200

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "Match Tests"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

test_endpoint "Get player matches" "GET" "/matches/player/alice_smith" "" 200

test_endpoint "Get pending matches" "GET" "/matches/pending/bob_jones" "" 200

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "Leaderboard Tests"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

test_endpoint "Get singles leaderboard" "GET" "/leaderboard/Downtown%20Tennis%20League?type=singles" "" 200

test_endpoint "Get doubles leaderboard" "GET" "/leaderboard/Downtown%20Tennis%20League?type=doubles" "" 200

echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "Test Summary"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

TOTAL_TESTS=$((TESTS_PASSED + TESTS_FAILED))

echo "Total Tests: $TOTAL_TESTS"
echo -e "Passed: ${GREEN}$TESTS_PASSED${NC}"
echo -e "Failed: ${RED}$TESTS_FAILED${NC}"
echo ""

if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "${GREEN}✓ All tests passed!${NC} 🎾"
    exit 0
else
    echo -e "${RED}✗ Some tests failed${NC}"
    exit 1
fi


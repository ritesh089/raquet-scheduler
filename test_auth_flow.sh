#!/bin/bash

# Test Authentication Flow
# This script tests the complete registration and password reset flow

BACKEND_URL="http://localhost:8080/api"
TEST_EMAIL="test_$(date +%s)@example.com"
TEST_NAME="Test User"
TEST_PASSWORD="test123456"

echo "🧪 Testing Authentication Flow"
echo "================================"
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test 1: Register a new user
echo "📝 Test 1: User Registration"
echo "Testing email: $TEST_EMAIL"
REGISTER_RESPONSE=$(curl -s -X POST "$BACKEND_URL/register" \
  -H "Content-Type: application/json" \
  -d "{\"name\":\"$TEST_NAME\",\"email\":\"$TEST_EMAIL\",\"password\":\"$TEST_PASSWORD\"}")

echo "Response: $REGISTER_RESPONSE"

if echo "$REGISTER_RESPONSE" | grep -q "success.*true"; then
  echo -e "${GREEN}✓ Registration successful${NC}"
  echo ""
else
  echo -e "${RED}✗ Registration failed${NC}"
  echo "Response: $REGISTER_RESPONSE"
  exit 1
fi

# Test 2: Try to login before email verification (should work with new password)
echo "🔐 Test 2: Login Before Email Verification"
echo "Note: With the current implementation, user needs to set password via email first"
echo -e "${YELLOW}⚠ Manual step required: Check console/logs for verification token${NC}"
echo ""

# Test 3: Request password reset
echo "📧 Test 3: Password Reset Request"
FORGOT_RESPONSE=$(curl -s -X POST "$BACKEND_URL/auth/forgot-password" \
  -H "Content-Type: application/json" \
  -d "{\"email\":\"$TEST_EMAIL\"}")

echo "Response: $FORGOT_RESPONSE"

if echo "$FORGOT_RESPONSE" | grep -q "success.*true"; then
  echo -e "${GREEN}✓ Password reset email request successful${NC}"
  echo -e "${YELLOW}⚠ Manual step required: Check console/logs for reset token${NC}"
  echo ""
else
  echo -e "${RED}✗ Password reset request failed${NC}"
  exit 1
fi

# Test 4: Try to use invalid token
echo "🔒 Test 4: Invalid Token Test"
INVALID_TOKEN_RESPONSE=$(curl -s -X POST "$BACKEND_URL/auth/set-password" \
  -H "Content-Type: application/json" \
  -d "{\"token\":\"invalid_token_123\",\"password\":\"newpassword123\"}")

echo "Response: $INVALID_TOKEN_RESPONSE"

if echo "$INVALID_TOKEN_RESPONSE" | grep -q "success.*false"; then
  echo -e "${GREEN}✓ Invalid token correctly rejected${NC}"
  echo ""
else
  echo -e "${RED}✗ Invalid token was not properly rejected${NC}"
fi

# Test 5: Check existing user email conflict
echo "👥 Test 5: Duplicate Email Test"
DUPLICATE_RESPONSE=$(curl -s -X POST "$BACKEND_URL/register" \
  -H "Content-Type: application/json" \
  -d "{\"name\":\"Another User\",\"email\":\"$TEST_EMAIL\",\"password\":\"password123\"}")

echo "Response: $DUPLICATE_RESPONSE"

if echo "$DUPLICATE_RESPONSE" | grep -q "already registered\|success.*false"; then
  echo -e "${GREEN}✓ Duplicate email correctly rejected${NC}"
  echo ""
else
  echo -e "${YELLOW}⚠ Duplicate email handling may need review${NC}"
  echo ""
fi

echo "================================"
echo "✅ Automated tests completed!"
echo ""
echo -e "${YELLOW}📝 Manual Testing Steps:${NC}"
echo "1. Register a user via the frontend"
echo "2. Check backend logs for verification email (token will be printed)"
echo "3. Use the token to visit: http://localhost:3000/auth/set-password?token=YOUR_TOKEN"
echo "4. Set a password and try to login"
echo "5. Test forgot password flow from login page"
echo "6. Check logs for reset token and visit: http://localhost:3000/auth/reset-password?token=YOUR_TOKEN"
echo ""
echo "To view backend logs:"
echo "  cd tennis_scheduler && docker-compose logs -f tennis_scheduler"
echo ""


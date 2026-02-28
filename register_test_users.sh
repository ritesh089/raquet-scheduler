#!/bin/bash

# Quick script to register all test users via API

echo "🎾 Registering test users..."
echo ""

API_URL="${API_URL:-http://localhost:8080/api}"

# Register Alice
echo "Registering alice@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"alice_smith","email":"alice@example.com","password":"tennis123","skill_level":"advanced"}'
echo ""

# Register Bob
echo "Registering bob@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"bob_jones","email":"bob@example.com","password":"tennis123","skill_level":"intermediate"}'
echo ""

# Register Carol
echo "Registering carol@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"carol_white","email":"carol@example.com","password":"tennis123","skill_level":"advanced"}'
echo ""

# Register David
echo "Registering david@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"david_brown","email":"david@example.com","password":"tennis123","skill_level":"beginner"}'
echo ""

# Register Emma
echo "Registering emma@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"emma_wilson","email":"emma@example.com","password":"tennis123","skill_level":"intermediate"}'
echo ""

# Register Frank
echo "Registering frank@example.com..."
curl -s -X POST "$API_URL/register" \
  -H "Content-Type: application/json" \
  -d '{"name":"frank_davis","email":"frank@example.com","password":"tennis123","skill_level":"advanced","role":"admin"}'
echo ""

echo ""
echo "✅ Test users registered!"
echo ""
echo "You can now login with:"
echo "  alice@example.com / tennis123"
echo "  bob@example.com / tennis123"
echo "  carol@example.com / tennis123"
echo "  david@example.com / tennis123"
echo "  emma@example.com / tennis123"
echo "  frank@example.com / tennis123"


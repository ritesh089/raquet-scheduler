#!/bin/bash

# Tennis Scheduler - Comprehensive Startup Script
# This script handles building, running migrations, seeding data, and starting the app

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "🎾 Tennis Scheduler - Startup Script"
echo "====================================="
echo ""

# Color codes for pretty output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored messages
print_status() {
    echo -e "${GREEN}✓${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

print_info() {
    echo -e "${YELLOW}ℹ${NC} $1"
}

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    print_error "Docker is not installed. Please install Docker and try again."
    exit 1
fi

if ! command -v docker-compose &> /dev/null; then
    print_error "Docker Compose is not installed. Please install Docker Compose and try again."
    exit 1
fi

print_status "Docker and Docker Compose are installed"

# Parse command line arguments
SEED_DATA=false
REBUILD=false
BACKEND_ONLY=false
FRONTEND_ONLY=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --seed)
            SEED_DATA=true
            shift
            ;;
        --rebuild)
            REBUILD=true
            shift
            ;;
        --backend)
            BACKEND_ONLY=true
            shift
            ;;
        --frontend)
            FRONTEND_ONLY=true
            shift
            ;;
        --help)
            echo "Usage: ./start.sh [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --seed       Seed the database with test users and data"
            echo "  --rebuild    Rebuild Docker containers from scratch"
            echo "  --backend    Start only the backend service"
            echo "  --frontend   Start only the frontend service"
            echo "  --help       Show this help message"
            echo ""
            echo "Examples:"
            echo "  ./start.sh                    # Start both frontend and backend"
            echo "  ./start.sh --seed             # Start and seed with test data"
            echo "  ./start.sh --rebuild --seed   # Rebuild, start, and seed"
            echo "  ./start.sh --backend          # Start only backend"
            exit 0
            ;;
        *)
            print_error "Unknown option: $1"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
done

# Navigate to backend directory
cd tennis_scheduler

echo ""
print_info "Starting Tennis Scheduler services..."
echo ""

# Stop any running containers
print_info "Stopping existing containers..."
docker-compose down 2>/dev/null || true

if [ "$REBUILD" = true ]; then
    print_info "Rebuilding Docker images..."
    docker-compose build --no-cache
fi

# Start services based on flags
if [ "$BACKEND_ONLY" = true ]; then
    print_info "Starting backend services only..."
    docker-compose up -d db tennis_scheduler
elif [ "$FRONTEND_ONLY" = true ]; then
    print_info "Starting frontend service only..."
    cd ../tennis-scheduler-web
    npm install
    npm run dev
    exit 0
else
    print_info "Starting all services (backend + database)..."
    docker-compose up -d
fi

# Wait for services to be healthy
print_info "Waiting for services to be ready..."
sleep 5

# Check if backend is running
if [ "$FRONTEND_ONLY" != true ]; then
    MAX_RETRIES=30
    RETRY_COUNT=0
    while [ $RETRY_COUNT -lt $MAX_RETRIES ]; do
        if docker-compose ps | grep -q "tennis_scheduler.*Up"; then
            print_status "Backend service is running"
            break
        fi
        RETRY_COUNT=$((RETRY_COUNT + 1))
        sleep 1
    done

    if [ $RETRY_COUNT -eq $MAX_RETRIES ]; then
        print_error "Backend service failed to start"
        docker-compose logs tennis_scheduler
        exit 1
    fi

    # Check if database is ready
    if docker-compose exec -T db pg_isready -U postgres &> /dev/null; then
        print_status "Database is ready"
    else
        print_error "Database is not ready"
        exit 1
    fi
fi

# Seed data if requested
if [ "$SEED_DATA" = true ]; then
    echo ""
    print_info "Seeding database with test data..."
    chmod +x seed_database.sh
    ./seed_database.sh
fi

echo ""
print_status "Tennis Scheduler is ready!"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "📡 Backend API:    http://localhost:8080"
echo "🌐 Frontend:       http://localhost:3000 (run separately)"
echo "🗄️  Database:       localhost:5432"
echo ""
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if [ "$SEED_DATA" = true ]; then
    echo "🔑 Test User Credentials (password for all: tennis123)"
    echo ""
    echo "  • alice@example.com   (alice_smith)   - Advanced Player, Admin"
    echo "  • bob@example.com     (bob_jones)     - Intermediate Player"
    echo "  • carol@example.com   (carol_white)   - Advanced Player, Admin"
    echo "  • david@example.com   (david_brown)   - Beginner Player"
    echo "  • emma@example.com    (emma_wilson)   - Intermediate Player"
    echo "  • frank@example.com   (frank_davis)   - System Admin"
    echo ""
    echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo ""
fi

if [ "$BACKEND_ONLY" != true ]; then
    print_info "To start the frontend, run:"
    echo ""
    echo "  cd tennis-scheduler-web"
    echo "  npm install"
    echo "  npm run dev"
    echo ""
    print_info "Or run: ./start.sh --frontend"
    echo ""
fi

print_info "To view logs, run:"
echo "  docker-compose logs -f tennis_scheduler"
echo ""

print_info "To stop the application, run:"
echo "  docker-compose down"
echo ""

print_status "Have fun playing tennis! 🎾"


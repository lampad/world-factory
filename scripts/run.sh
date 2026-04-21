#!/bin/bash
# World Factory - Quick Start Script
# Usage: ./scripts/run.sh [options]
#   -b, --build    Build before running
#   -d, --demo     Create a demo world after starting
#   -p, --port     Specify port (default: 3000)
#   -h, --help     Show this help

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
PORT="${PORT:-3000}"
BUILD=false
DEMO=false

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

show_help() {
    head -20 "$0" | grep -E "^#|#" | sed 's/^#\s\?//'
    exit 0
}

log_info() { echo -e "${BLUE}[info]${NC} $1"; }
log_success() { echo -e "${GREEN}[success]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[warn]${NC} $1"; }
log_error() { echo -e "${RED}[error]${NC} $1"; }

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -b|--build)
            BUILD=true
            shift
            ;;
        -d|--demo)
            DEMO=true
            shift
            ;;
        -p|--port)
            PORT="$2"
            shift 2
            ;;
        -h|--help)
            show_help
            ;;
        *)
            log_error "Unknown option: $1"
            show_help
            ;;
    esac
done

cd "$PROJECT_DIR"

echo ""
echo "╔═══════════════════════════════════════════════════════════╗"
echo "║                   🌍 World Factory                         ║"
echo "╚═══════════════════════════════════════════════════════════╝"
echo ""

# Check for Rust
if ! command -v cargo &> /dev/null; then
    log_error "Rust/Cargo not found!"
    echo ""
    echo "Install Rust:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo ""
    echo "Or via mise:"
    echo "  mise install rust"
    echo ""
    exit 1
fi

# Check for network tools (for demo)
check_curl() {
    if ! command -v curl &> /dev/null; then
        log_warn "curl not found - demo world creation skipped"
        DEMO=false
    fi
}

# Build if requested or if binary doesn't exist
if [ "$BUILD" = true ] || [ ! -f "$PROJECT_DIR/target/release/world-factory" ]; then
    log_info "Building World Factory..."
    cargo build --release
    log_success "Build complete"
else
    log_info "Using existing binary"
fi

# Wait for port to be available
wait_for_port() {
    local max_attempts=30
    local attempt=1
    while [ $attempt -le $max_attempts ]; do
        if lsof -Pi :$PORT -sTCP:LISTEN -t &>/dev/null; then
            return 0
        fi
        attempt=$((attempt + 1))
        sleep 0.1
    done
    return 1
}

# Kill existing server on port
kill_port() {
    if lsof -Pi :$PORT -sTCP:LISTEN -t &>/dev/null; then
        log_warn "Port $PORT is in use, killing existing process..."
        lsof -Pi :$PORT -sTCP:LISTEN -t 2>/dev/null | xargs kill 2>/dev/null || true
        sleep 1
    fi
}

kill_port

# Start server
log_info "Starting server on http://localhost:$PORT"
export RUST_LOG=info
"$PROJECT_DIR/target/release/world-factory" &
SERVER_PID=$!

# Wait for server to start
log_info "Waiting for server..."
sleep 2

# Check if server started
if ! kill -0 $SERVER_PID 2>/dev/null; then
    log_error "Server failed to start"
    exit 1
fi

log_success "Server running (PID: $SERVER_PID)"
echo ""
echo "  🌐 Web UI:    http://localhost:$PORT"
echo "  📡 API Base:  http://localhost:$PORT/api/v1"
echo ""

# Create demo world if requested
if [ "$DEMO" = true ]; then
    check_curl
    
    if command -v curl &> /dev/null; then
        echo ""
        log_info "Creating demo world..."
        
        # Generate world
        RESPONSE=$(curl -s -X POST "http://localhost:$PORT/api/v1/worlds" \
            -H "Content-Type: application/json" \
            -d '{"name": "Demo World", "config": {"dimensions": {"width": 32, "height": 32}, "time": {"pre_history_years": 50}}}')
        
        if echo "$RESPONSE" | grep -q "id"; then
            WORLD_ID=$(echo "$RESPONSE" | grep -o '"id":"[^"]*"' | head -1 | cut -d'"' -f4)
            log_success "Demo world created: $WORLD_ID"
            echo ""
            echo "  🗺️  Map:       http://localhost:$PORT/#$WORLD_ID"
            echo "  📜 History:   http://localhost:$PORT/#history-$WORLD_ID"
            
            # Fetch some stats
            EVENTS=$(curl -s "http://localhost:$PORT/api/v1/worlds/$WORLD_ID/history/events?page_size=1" | grep -o '"total":[0-9]*' | cut -d: -f2)
            FIGURES=$(curl -s "http://localhost:$PORT/api/v1/worlds/$WORLD_ID/figures?limit=1" | grep -o '"total":[0-9]*' | cut -d: -f2)
            
            echo ""
            echo "  📊 World Stats:"
            echo "     - Events: $EVENTS"
            echo "     - Figures: $FIGURES"
        else
            log_error "Failed to create demo world"
            echo "Response: $RESPONSE"
        fi
    fi
fi

echo ""
echo "Press Ctrl+C to stop the server"
echo ""

# Wait for interrupt
trap "log_info 'Shutting down...'; kill $SERVER_PID 2>/dev/null; exit 0" INT TERM

while kill -0 $SERVER_PID 2>/dev/null; do
    sleep 1
done

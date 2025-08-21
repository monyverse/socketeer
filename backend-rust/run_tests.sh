#!/bin/bash

# Orbitex Backend Test Runner
# This script runs comprehensive tests for the backend system

set -e

echo "🚀 Orbitex Backend Test Runner"
echo "================================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    print_error "Cargo.toml not found. Please run this script from the backend-rust directory."
    exit 1
fi

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    print_error "Cargo not found. Please install Rust first."
    exit 1
fi

# Function to run tests
run_test_suite() {
    local test_name="$1"
    local test_command="$2"
    
    print_status "Running $test_name..."
    
    if eval "$test_command"; then
        print_success "$test_name completed successfully"
        return 0
    else
        print_error "$test_name failed"
        return 1
    fi
}

# Function to check if services are running
check_services() {
    print_status "Checking required services..."
    
    # Check if database is accessible
    if ! cargo run --bin test-db-connection &> /dev/null; then
        print_warning "Database connection test failed. Make sure your database is running."
    else
        print_success "Database connection verified"
    fi
    
    # Check if Redis is accessible
    if ! cargo run --bin test-redis-connection &> /dev/null; then
        print_warning "Redis connection test failed. Make sure Redis is running."
    else
        print_success "Redis connection verified"
    fi
}

# Function to run unit tests
run_unit_tests() {
    print_status "Running unit tests..."
    
    if cargo test --lib --tests; then
        print_success "Unit tests passed"
        return 0
    else
        print_error "Unit tests failed"
        return 1
    fi
}

# Function to run integration tests
run_integration_tests() {
    print_status "Running integration tests..."
    
    if cargo test --test integration_tests; then
        print_success "Integration tests passed"
        return 0
    else
        print_error "Integration tests failed"
        return 1
    fi
}

# Function to run API endpoint tests
run_api_tests() {
    print_status "Running API endpoint tests..."
    
    if cargo test --test api_endpoint_tests; then
        print_success "API endpoint tests passed"
        return 0
    else
        print_error "API endpoint tests failed"
        return 1
    fi
}

# Function to run performance tests
run_performance_tests() {
    print_status "Running performance tests..."
    
    if cargo test --test performance_tests; then
        print_success "Performance tests passed"
        return 0
    else
        print_error "Performance tests failed"
        return 1
    fi
}

# Function to run security tests
run_security_tests() {
    print_status "Running security tests..."
    
    if cargo test --test security_tests; then
        print_success "Security tests passed"
        return 0
    else
        print_error "Security tests failed"
        return 1
    fi
}

# Function to run compliance tests
run_compliance_tests() {
    print_status "Running compliance tests..."
    
    if cargo test --test compliance_tests; then
        print_success "Compliance tests passed"
        return 0
    else
        print_error "Compliance tests failed"
        return 1
    fi
}

# Function to run end-to-end tests
run_e2e_tests() {
    print_status "Running end-to-end tests..."
    
    if cargo test --test e2e_tests; then
        print_success "End-to-end tests passed"
        return 0
    else
        print_error "End-to-end tests failed"
        return 1
    fi
}

# Function to run all tests
run_all_tests() {
    print_status "Running comprehensive test suite..."
    
    # Create test results directory
    mkdir -p test_results
    
    # Run all test suites
    local failed_tests=0
    
    run_unit_tests || ((failed_tests++))
    run_integration_tests || ((failed_tests++))
    run_api_tests || ((failed_tests++))
    run_performance_tests || ((failed_tests++))
    run_security_tests || ((failed_tests++))
    run_compliance_tests || ((failed_tests++))
    run_e2e_tests || ((failed_tests++))
    
    # Print final summary
    echo ""
    echo "========================================"
    echo "🎯 TEST SUMMARY"
    echo "========================================"
    
    if [ $failed_tests -eq 0 ]; then
        print_success "All test suites passed! 🎉"
        echo "✅ Unit Tests"
        echo "✅ Integration Tests"
        echo "✅ API Endpoint Tests"
        echo "✅ Performance Tests"
        echo "✅ Security Tests"
        echo "✅ Compliance Tests"
        echo "✅ End-to-End Tests"
    else
        print_error "$failed_tests test suite(s) failed"
        exit 1
    fi
}

# Function to run specific test suite
run_specific_test() {
    case "$1" in
        "unit")
            run_unit_tests
            ;;
        "integration")
            run_integration_tests
            ;;
        "api")
            run_api_tests
            ;;
        "performance")
            run_performance_tests
            ;;
        "security")
            run_security_tests
            ;;
        "compliance")
            run_compliance_tests
            ;;
        "e2e")
            run_e2e_tests
            ;;
        *)
            print_error "Unknown test suite: $1"
            print_status "Available test suites: unit, integration, api, performance, security, compliance, e2e"
            exit 1
            ;;
    esac
}

# Function to show help
show_help() {
    echo "Usage: $0 [OPTION]"
    echo ""
    echo "Options:"
    echo "  all                    Run all test suites (default)"
    echo "  unit                   Run unit tests only"
    echo "  integration            Run integration tests only"
    echo "  api                    Run API endpoint tests only"
    echo "  performance            Run performance tests only"
    echo "  security               Run security tests only"
    echo "  compliance             Run compliance tests only"
    echo "  e2e                    Run end-to-end tests only"
    echo "  check-services         Check if required services are running"
    echo "  help                   Show this help message"
    echo ""
    echo "Examples:"
    echo "  $0                     # Run all tests"
    echo "  $0 api                 # Run only API endpoint tests"
    echo "  $0 check-services      # Check service connectivity"
}

# Main script logic
main() {
    case "${1:-all}" in
        "all")
            check_services
            run_all_tests
            ;;
        "check-services")
            check_services
            ;;
        "help"|"-h"|"--help")
            show_help
            ;;
        *)
            run_specific_test "$1"
            ;;
    esac
}

# Run main function with all arguments
main "$@"

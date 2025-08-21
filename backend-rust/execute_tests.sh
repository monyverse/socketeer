#!/bin/bash

# Comprehensive Test Execution Script for Orbitex Backend
# This script runs all test suites and provides detailed reporting

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
PURPLE='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Function to print colored output
print_header() {
    echo -e "${PURPLE}$1${NC}"
}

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

print_step() {
    echo -e "${CYAN}➤${NC} $1"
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

# Create test results directory
mkdir -p test_results
mkdir -p test_results/logs

# Function to run a test suite and capture results
run_test_suite() {
    local test_name="$1"
    local test_command="$2"
    local log_file="test_results/logs/${test_name}.log"
    
    print_step "Running $test_name..."
    
    # Run the test and capture output
    if eval "$test_command" > "$log_file" 2>&1; then
        print_success "$test_name completed successfully"
        echo "✅ $test_name" >> test_results/summary.txt
        return 0
    else
        print_error "$test_name failed"
        echo "❌ $test_name" >> test_results/summary.txt
        return 1
    fi
}

# Function to check service connectivity
check_services() {
    print_header "🔍 Checking Service Connectivity"
    
    # Check database connection
    print_step "Checking database connection..."
    if cargo run --bin test-db-connection &> /dev/null; then
        print_success "Database connection verified"
    else
        print_warning "Database connection failed - some tests may fail"
    fi
    
    # Check Redis connection
    print_step "Checking Redis connection..."
    if cargo run --bin test-redis-connection &> /dev/null; then
        print_success "Redis connection verified"
    else
        print_warning "Redis connection failed - some tests may fail"
    fi
    
    echo ""
}

# Function to run unit tests
run_unit_tests() {
    print_header "🧪 Unit Tests"
    run_test_suite "unit_tests" "cargo test --lib --tests --quiet"
}

# Function to run integration tests
run_integration_tests() {
    print_header "🔗 Integration Tests"
    run_test_suite "integration_tests" "cargo run --bin test_runner integration"
}

# Function to run API endpoint tests
run_api_tests() {
    print_header "🌐 API Endpoint Tests"
    run_test_suite "api_tests" "cargo run --bin test_runner api"
}

# Function to run performance tests
run_performance_tests() {
    print_header "⚡ Performance Tests"
    run_test_suite "performance_tests" "cargo test --test performance_tests --quiet"
}

# Function to run security tests
run_security_tests() {
    print_header "🔒 Security Tests"
    run_test_suite "security_tests" "cargo test --test security_tests --quiet"
}

# Function to run compliance tests
run_compliance_tests() {
    print_header "📋 Compliance Tests"
    run_test_suite "compliance_tests" "cargo test --test compliance_tests --quiet"
}

# Function to run end-to-end tests
run_e2e_tests() {
    print_header "🔄 End-to-End Tests"
    run_test_suite "e2e_tests" "cargo test --test e2e_tests --quiet"
}

# Function to run load tests
run_load_tests() {
    print_header "📊 Load Tests"
    run_test_suite "load_tests" "cargo bench --quiet"
}

# Function to generate test report
generate_report() {
    print_header "📊 Generating Test Report"
    
    local timestamp=$(date '+%Y-%m-%d %H:%M:%S')
    local total_tests=$(grep -c "✅\|❌" test_results/summary.txt 2>/dev/null || echo "0")
    local passed_tests=$(grep -c "✅" test_results/summary.txt 2>/dev/null || echo "0")
    local failed_tests=$(grep -c "❌" test_results/summary.txt 2>/dev/null || echo "0")
    
    # Create HTML report
    cat > test_results/report.html << EOF
<!DOCTYPE html>
<html>
<head>
    <title>Orbitex Backend Test Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .header { background: #f0f0f0; padding: 20px; border-radius: 5px; }
        .summary { margin: 20px 0; }
        .success { color: green; }
        .failure { color: red; }
        .warning { color: orange; }
        .test-result { margin: 10px 0; padding: 10px; border-left: 4px solid #ccc; }
        .test-result.success { border-left-color: green; background: #f0fff0; }
        .test-result.failure { border-left-color: red; background: #fff0f0; }
        pre { background: #f5f5f5; padding: 10px; border-radius: 3px; overflow-x: auto; }
    </style>
</head>
<body>
    <div class="header">
        <h1>🚀 Orbitex Backend Test Report</h1>
        <p><strong>Generated:</strong> $timestamp</p>
        <p><strong>Total Tests:</strong> $total_tests</p>
        <p><strong>Passed:</strong> <span class="success">$passed_tests</span></p>
        <p><strong>Failed:</strong> <span class="failure">$failed_tests</span></p>
    </div>
    
    <div class="summary">
        <h2>Test Summary</h2>
EOF
    
    # Add test results to HTML
    if [ -f test_results/summary.txt ]; then
        while IFS= read -r line; do
            if [[ $line == ✅* ]]; then
                echo "        <div class='test-result success'>$line</div>" >> test_results/report.html
            elif [[ $line == ❌* ]]; then
                echo "        <div class='test-result failure'>$line</div>" >> test_results/report.html
            fi
        done < test_results/summary.txt
    fi
    
    cat >> test_results/report.html << EOF
    </div>
    
    <div class="logs">
        <h2>Test Logs</h2>
EOF
    
    # Add log files to HTML
    for log_file in test_results/logs/*.log; do
        if [ -f "$log_file" ]; then
            local test_name=$(basename "$log_file" .log)
            echo "        <h3>$test_name</h3>" >> test_results/report.html
            echo "        <pre>" >> test_results/report.html
            cat "$log_file" >> test_results/report.html
            echo "        </pre>" >> test_results/report.html
        fi
    done
    
    cat >> test_results/report.html << EOF
    </div>
</body>
</html>
EOF
    
    print_success "Test report generated: test_results/report.html"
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
    echo "  load                   Run load tests only"
    echo "  check-services         Check service connectivity only"
    echo "  report                 Generate test report only"
    echo "  help                   Show this help message"
    echo ""
    echo "Examples:"
    echo "  $0                     # Run all tests"
    echo "  $0 api                 # Run only API endpoint tests"
    echo "  $0 check-services      # Check service connectivity"
    echo "  $0 report              # Generate test report"
}

# Function to run all tests
run_all_tests() {
    print_header "🚀 Starting Comprehensive Test Suite"
    
    # Initialize summary file
    echo "# Orbitex Backend Test Results" > test_results/summary.txt
    echo "Generated: $(date)" >> test_results/summary.txt
    echo "" >> test_results/summary.txt
    
    local failed_tests=0
    
    # Check services first
    check_services
    
    # Run all test suites
    run_unit_tests || ((failed_tests++))
    run_integration_tests || ((failed_tests++))
    run_api_tests || ((failed_tests++))
    run_performance_tests || ((failed_tests++))
    run_security_tests || ((failed_tests++))
    run_compliance_tests || ((failed_tests++))
    run_e2e_tests || ((failed_tests++))
    run_load_tests || ((failed_tests++))
    
    # Generate report
    generate_report
    
    # Print final summary
    echo ""
    print_header "🎯 FINAL TEST SUMMARY"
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
        echo "✅ Load Tests"
    else
        print_error "$failed_tests test suite(s) failed"
        echo ""
        print_status "Check the test logs in test_results/logs/ for details"
        print_status "View the full report at test_results/report.html"
        exit 1
    fi
    
    echo ""
    print_success "Test execution completed successfully!"
    print_status "View detailed results at: test_results/report.html"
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
        "load")
            run_load_tests
            ;;
        *)
            print_error "Unknown test suite: $1"
            print_status "Available test suites: unit, integration, api, performance, security, compliance, e2e, load"
            exit 1
            ;;
    esac
}

# Main script logic
main() {
    case "${1:-all}" in
        "all")
            run_all_tests
            ;;
        "check-services")
            check_services
            ;;
        "report")
            generate_report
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

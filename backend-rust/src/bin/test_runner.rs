use orbitex_backend::testing::{TestRunner, IntegrationTests, ApiEndpointTests};
use std::process;

#[tokio::main]
async fn main() {
    println!("🚀 Orbitex Backend Test Runner");
    println!("================================");

    // Parse command line arguments
    let args: Vec<String> = std::env::args().collect();
    let test_type = args.get(1).map(|s| s.as_str()).unwrap_or("all");

    match test_type {
        "all" => {
            println!("Running all test suites...");
            run_all_tests().await;
        }
        "integration" => {
            println!("Running integration tests...");
            run_integration_tests().await;
        }
        "api" => {
            println!("Running API endpoint tests...");
            run_api_tests().await;
        }
        "help" | "-h" | "--help" => {
            show_help();
        }
        _ => {
            eprintln!("Unknown test type: {}", test_type);
            show_help();
            process::exit(1);
        }
    }
}

async fn run_all_tests() {
    let test_runner = TestRunner::new();
    
    match test_runner.run_all_tests().await {
        Ok(_) => {
            println!("✅ All tests completed successfully!");
        }
        Err(e) => {
            eprintln!("❌ Test execution failed: {}", e);
            process::exit(1);
        }
    }
}

async fn run_integration_tests() {
    match IntegrationTests::new().await {
        Ok(tests) => {
            match tests.run_all_tests().await {
                Ok(results) => {
                    results.print_summary();
                    if results.all_passed() {
                        println!("✅ Integration tests passed!");
                    } else {
                        println!("❌ Some integration tests failed!");
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("❌ Integration test execution failed: {}", e);
                    process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to initialize integration tests: {}", e);
            process::exit(1);
        }
    }
}

async fn run_api_tests() {
    match ApiEndpointTests::new().await {
        Ok(tests) => {
            match tests.run_all_endpoint_tests().await {
                Ok(results) => {
                    results.print_summary();
                    if results.all_passed() {
                        println!("✅ API endpoint tests passed!");
                    } else {
                        println!("❌ Some API endpoint tests failed!");
                        process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("❌ API endpoint test execution failed: {}", e);
                    process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("❌ Failed to initialize API endpoint tests: {}", e);
            process::exit(1);
        }
    }
}

fn show_help() {
    println!("Usage: cargo run --bin test_runner [TEST_TYPE]");
    println!();
    println!("Available test types:");
    println!("  all         Run all test suites (default)");
    println!("  integration Run integration tests only");
    println!("  api         Run API endpoint tests only");
    println!("  help        Show this help message");
    println!();
    println!("Examples:");
    println!("  cargo run --bin test_runner");
    println!("  cargo run --bin test_runner integration");
    println!("  cargo run --bin test_runner api");
}

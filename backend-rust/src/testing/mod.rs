pub mod compliance;
pub mod e2e;
pub mod integration;
pub mod performance;
pub mod security;
pub mod api_endpoints;

// TestRunner struct
pub struct TestRunner {
    test_suites: Vec<TestSuite>,
}

impl TestRunner {
    pub fn new() -> Self {
        Self {
            test_suites: Vec::new(),
        }
    }

    pub async fn run_all_tests(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("🚀 Starting comprehensive test suite...");

        // Run integration tests
        println!("\n📋 Running Integration Tests...");
        let integration_tests = integration::IntegrationTests::new().await?;
        let integration_results = integration_tests.run_all_tests().await?;
        integration_results.print_summary();

        // Run API endpoint tests
        println!("\n🔗 Running API Endpoint Tests...");
        let api_tests = api_endpoints::ApiEndpointTests::new().await?;
        let api_results = api_tests.run_all_endpoint_tests().await?;
        api_results.print_summary();

        // Run performance tests
        println!("\n⚡ Running Performance Tests...");
        let performance_tests = performance::PerformanceTests::new().await?;
        let performance_results = performance_tests.run_all_tests().await?;
        performance_results.print_summary();

        // Run security tests
        println!("\n🔒 Running Security Tests...");
        let security_tests = security::SecurityTests::new().await?;
        let security_results = security_tests.run_all_tests().await?;
        security_results.print_summary();

        // Run compliance tests
        println!("\n📋 Running Compliance Tests...");
        let compliance_tests = compliance::ComplianceTests::new().await?;
        let compliance_results = compliance_tests.run_all_tests().await?;
        compliance_results.print_summary();

        // Run end-to-end tests
        println!("\n🔄 Running End-to-End Tests...");
        let e2e_tests = e2e::EndToEndTests::new().await?;
        let e2e_results = e2e_tests.run_all_tests().await?;
        e2e_results.print_summary();

        // Print final summary
        self.print_final_summary(&integration_results, &api_results, &performance_results, &security_results, &compliance_results, &e2e_results);

        Ok(())
    }

    fn print_final_summary(
        &self,
        integration_results: &integration::TestResults,
        api_results: &api_endpoints::EndpointTestResults,
        performance_results: &performance::PerformanceTestResults,
        security_results: &security::SecurityTestResults,
        compliance_results: &compliance::ComplianceTestResults,
        e2e_results: &e2e::EndToEndTestResults,
    ) {
        println!("\n" + "=".repeat(60));
        println!("🎯 FINAL TEST SUMMARY");
        println!("=".repeat(60));

        let all_passed = integration_results.all_passed() 
            && api_results.all_passed()
            && performance_results.all_passed()
            && security_results.all_passed()
            && compliance_results.all_passed()
            && e2e_results.all_passed();

        if all_passed {
            println!("✅ ALL TESTS PASSED! 🎉");
        } else {
            println!("❌ SOME TESTS FAILED");
        }

        println!("\nTest Suite Results:");
        println!("  Integration Tests: {}", if integration_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });
        println!("  API Endpoint Tests: {}", if api_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });
        println!("  Performance Tests: {}", if performance_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });
        println!("  Security Tests: {}", if security_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });
        println!("  Compliance Tests: {}", if compliance_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });
        println!("  End-to-End Tests: {}", if e2e_results.all_passed() { "✅ PASSED" } else { "❌ FAILED" });

        println!("\n" + "=".repeat(60));
    }
}

// TestSuite struct
pub struct TestSuite {
    name: String,
    tests: Vec<String>,
}

impl TestSuite {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            tests: Vec::new(),
        }
    }
}

pub use integration::IntegrationTests;
pub use api_endpoints::ApiEndpointTests;
pub use performance::PerformanceTests;
pub use security::SecurityTests;
pub use compliance::ComplianceTests;
pub use e2e::EndToEndTests;

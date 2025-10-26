//! Load balancing module for Phase 2 infrastructure upgrades
//! 
//! This module provides intelligent order routing and geographic load distribution:
//! - Intelligent order routing based on latency and capacity
//! - Geographic load distribution
//! - Dynamic capacity scaling
//! - Failover mechanisms

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadBalancerConfig {
    pub intelligent_routing: bool,
    pub geographic_routing: bool,
    pub latency_weight: f64,
    pub throughput_weight: f64,
    pub error_weight: f64,
    pub capacity_weight: f64,
    pub failover_enabled: bool,
    pub health_check_interval_ms: u64,
}

impl Default for LoadBalancerConfig {
    fn default() -> Self {
        Self {
            intelligent_routing: true,
            geographic_routing: true,
            latency_weight: 0.4,
            throughput_weight: 0.3,
            error_weight: 0.2,
            capacity_weight: 0.1,
            failover_enabled: true,
            health_check_interval_ms: 100,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchingEngineEndpoint {
    pub id: String,
    pub url: String,
    pub location: Option<GeographicLocation>,
    pub metrics: RouteMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeographicLocation {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteMetrics {
    pub latency_ms: f64,
    pub throughput_orders_per_sec: f64,
    pub error_rate: f64,
    pub capacity_utilization: f64,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct OrderResult {
    pub order_id: uuid::Uuid,
    pub success: bool,
    pub latency_ms: f64,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LoadBalancer {
    config: LoadBalancerConfig,
    endpoints: Arc<RwLock<Vec<MatchingEngineEndpoint>>>,
    routes: Arc<RwLock<HashMap<String, RouteMetrics>>>,
}

impl LoadBalancer {
    pub fn new(config: LoadBalancerConfig) -> Self {
        Self {
            config,
            endpoints: Arc::new(RwLock::new(Vec::new())),
            routes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn add_endpoint(&self, endpoint: MatchingEngineEndpoint) -> Result<(), Box<dyn std::error::Error>> {
        let mut endpoints = self.endpoints.write().await;
        endpoints.push(endpoint.clone());
        
        let mut routes = self.routes.write().await;
        routes.insert(endpoint.id.clone(), endpoint.metrics.clone());
        
        tracing::info!("Added endpoint: {}", endpoint.id);
        Ok(())
    }

    pub async fn remove_endpoint(&self, endpoint_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut endpoints = self.endpoints.write().await;
        endpoints.retain(|e| e.id != endpoint_id);
        
        let mut routes = self.routes.write().await;
        routes.remove(endpoint_id);
        
        tracing::info!("Removed endpoint: {}", endpoint_id);
        Ok(())
    }

    pub async fn route_order(&self, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
        if self.config.intelligent_routing {
            self.route_intelligently(order).await
        } else {
            self.route_round_robin(order).await
        }
    }

    async fn route_intelligently(&self, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
        let routes = self.routes.read().await;
        
        // Select best route based on metrics
        let best_route = self.select_optimal_route(&routes, &order).await?;
        
        // Route order to selected endpoint
        let result = self.send_to_matching_engine(&best_route, order.clone()).await?;
        
        // Update metrics
        self.update_route_metrics(&best_route, &result).await;
        
        tracing::info!("Intelligently routed order {} to endpoint {}", order.base.id, best_route);
        Ok(result)
    }

    async fn route_round_robin(&self, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
        let endpoints = self.endpoints.read().await;
        
        if endpoints.is_empty() {
            return Err("No endpoints available".into());
        }
        
        // Simple round-robin selection
        let endpoint = &endpoints[0]; // TODO: Implement proper round-robin
        
        let result = OrderResult {
            order_id: order.base.id,
            success: true,
            latency_ms: 1.0, // Placeholder
            error_message: None,
        };
        
        tracing::info!("Round-robin routed order {} to endpoint {}", order.base.id, endpoint.id);
        Ok(result)
    }

    async fn select_optimal_route(&self, routes: &HashMap<String, RouteMetrics>, _order: &crate::models::Order) -> Result<String, Box<dyn std::error::Error>> {
        // Calculate weighted score for each route
        let mut best_route = None;
        let mut best_score = f64::NEG_INFINITY;
        
        for (route_id, metrics) in routes {
            let score = self.calculate_route_score(metrics, _order);
            if score > best_score {
                best_score = score;
                best_route = Some(route_id.clone());
            }
        }
        
        best_route.ok_or_else(|| "No routes available".into())
    }

    fn calculate_route_score(&self, metrics: &RouteMetrics, _order: &crate::models::Order) -> f64 {
        let latency_score = 1.0 / (1.0 + metrics.latency_ms);
        let throughput_score = metrics.throughput_orders_per_sec / 1000.0; // Normalize to 1000 orders/sec
        let error_score = 1.0 - metrics.error_rate;
        let capacity_score = 1.0 - metrics.capacity_utilization;
        
        self.config.latency_weight * latency_score +
        self.config.throughput_weight * throughput_score +
        self.config.error_weight * error_score +
        self.config.capacity_weight * capacity_score
    }

    async fn send_to_matching_engine(&self, route_id: &str, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
        // TODO: Implement actual HTTP request to matching engine
        let result = OrderResult {
            order_id: order.base.id,
            success: true,
            latency_ms: 1.0,
            error_message: None,
        };
        
        tracing::debug!("Sent order {} to route {}", order.base.id, route_id);
        Ok(result)
    }

    async fn update_route_metrics(&self, route_id: &str, _result: &OrderResult) {
        // TODO: Update route metrics based on result
        tracing::debug!("Updated metrics for route {}", route_id);
    }
}

// Placeholder modules for future implementation
pub mod router {
    use super::*;

    pub struct IntelligentRouter {
        routes: Arc<RwLock<HashMap<String, RouteMetrics>>>,
    }

    impl IntelligentRouter {
        pub fn new() -> Self {
            Self {
                routes: Arc::new(RwLock::new(HashMap::new())),
            }
        }

        pub async fn route_order(&self, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
            let routes = self.routes.read().await;
            
            // Select best route based on metrics
            let best_route = self.select_optimal_route(&routes, &order).await?;
            
            // Route order to selected endpoint
            let result = self.send_to_matching_engine(&best_route, order).await?;
            
            Ok(result)
        }

        async fn select_optimal_route(&self, routes: &HashMap<String, RouteMetrics>, _order: &crate::models::Order) -> Result<String, Box<dyn std::error::Error>> {
            // Simple selection for now
            routes.keys().next().cloned().ok_or_else(|| "No routes available".into())
        }

        async fn send_to_matching_engine(&self, _route_id: &str, order: crate::models::Order) -> Result<OrderResult, Box<dyn std::error::Error>> {
            Ok(OrderResult {
                order_id: order.base.id,
                success: true,
                latency_ms: 1.0,
                error_message: None,
            })
        }
    }
}

pub mod geographic {
    use super::*;

    #[derive(Debug, Clone)]
    pub struct GeographicRouter {
        regions: Vec<GeographicRegion>,
    }

    #[derive(Debug, Clone)]
    pub struct GeographicRegion {
        pub id: String,
        pub location: GeographicLocation,
        pub radius_km: f64,
        pub endpoints: Vec<String>,
    }

    impl GeographicRouter {
        pub fn new() -> Self {
            Self {
                regions: Vec::new(),
            }
        }

        pub fn add_region(&mut self, region: GeographicRegion) {
            self.regions.push(region);
        }

        pub fn find_nearest_region(&self, location: &GeographicLocation) -> Option<&GeographicRegion> {
            let mut nearest = None;
            let mut min_distance = f64::INFINITY;

            for region in &self.regions {
                let distance = self.calculate_distance(location, &region.location);
                if distance < min_distance && distance <= region.radius_km {
                    min_distance = distance;
                    nearest = Some(region);
                }
            }

            nearest
        }

        fn calculate_distance(&self, loc1: &GeographicLocation, loc2: &GeographicLocation) -> f64 {
            // Haversine formula for geographic distance
            let lat1 = loc1.latitude.to_radians();
            let lat2 = loc2.latitude.to_radians();
            let delta_lat = (loc2.latitude - loc1.latitude).to_radians();
            let delta_lon = (loc2.longitude - loc1.longitude).to_radians();

            let a = (delta_lat / 2.0).sin() * (delta_lat / 2.0).sin() +
                    lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin() * (delta_lon / 2.0).sin();
            let c = 2.0 * a.sqrt().asin();

            6371.0 * c // Earth radius in km
        }

        pub async fn route_order(&self, order: crate::models::Order, user_location: Option<GeographicLocation>) -> Result<OrderResult, Box<dyn std::error::Error>> {
            if let Some(location) = user_location {
                if let Some(region) = self.find_nearest_region(&location) {
                    // Route to nearest region
                    return Ok(OrderResult {
                        order_id: order.base.id,
                        success: true,
                        latency_ms: 1.0,
                        error_message: None,
                    });
                }
            }

            // Fallback to default routing
            Ok(OrderResult {
                order_id: order.base.id,
                success: true,
                latency_ms: 1.0,
                error_message: None,
            })
        }
    }
}

pub mod metrics {
    use super::*;
    use std::time::Instant;

    #[derive(Debug, Clone)]
    pub struct MetricsCollector {
        metrics: Arc<RwLock<HashMap<String, RouteMetrics>>>,
    }

    impl MetricsCollector {
        pub fn new() -> Self {
            Self {
                metrics: Arc::new(RwLock::new(HashMap::new())),
            }
        }

        pub async fn record_latency(&self, route_id: &str, latency_ms: f64) {
            let mut metrics = self.metrics.write().await;
            if let Some(route_metrics) = metrics.get_mut(route_id) {
                route_metrics.latency_ms = latency_ms;
                route_metrics.last_updated = chrono::Utc::now();
            }
        }

        pub async fn record_throughput(&self, route_id: &str, orders_per_sec: f64) {
            let mut metrics = self.metrics.write().await;
            if let Some(route_metrics) = metrics.get_mut(route_id) {
                route_metrics.throughput_orders_per_sec = orders_per_sec;
                route_metrics.last_updated = chrono::Utc::now();
            }
        }

        pub async fn record_error(&self, route_id: &str, error_rate: f64) {
            let mut metrics = self.metrics.write().await;
            if let Some(route_metrics) = metrics.get_mut(route_id) {
                route_metrics.error_rate = error_rate;
                route_metrics.last_updated = chrono::Utc::now();
            }
        }

        pub async fn get_metrics(&self, route_id: &str) -> Option<RouteMetrics> {
            let metrics = self.metrics.read().await;
            metrics.get(route_id).cloned()
        }
    }
}



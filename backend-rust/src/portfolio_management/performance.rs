use super::*;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use std::collections::HashMap;

/// Performance Tracker
#[derive(Debug)]
pub struct PerformanceTracker {
    pub performance_data: Arc<RwLock<HashMap<Uuid, Vec<PerformanceDataPoint>>>>,
}

impl PerformanceTracker {
    pub fn new() -> Self {
        Self {
            performance_data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Record performance data point
    pub async fn record_performance(&self, portfolio_id: Uuid, total_value: Decimal, timestamp: DateTime<Utc>) -> Result<(), Box<dyn std::error::Error>> {
        let data_point = PerformanceDataPoint {
            timestamp,
            total_value,
            return_rate: 0.0, // Will be calculated
        };

        let mut data = self.performance_data.write().await;
        let portfolio_data = data.entry(portfolio_id).or_insert_with(Vec::new);
        
        // Calculate return rate if we have previous data
        if let Some(previous_point) = portfolio_data.last() {
            let return_rate = if previous_point.total_value > Decimal::ZERO {
                ((total_value - previous_point.total_value) / previous_point.total_value * Decimal::from(100)).to_f64().unwrap_or(0.0)
            } else {
                0.0
            };
            
            let mut updated_data_point = data_point;
            updated_data_point.return_rate = return_rate;
            portfolio_data.push(updated_data_point);
        } else {
            portfolio_data.push(data_point);
        }

        Ok(())
    }

    /// Get portfolio performance for a period
    pub async fn get_performance(&self, portfolio_id: Uuid, period: PerformancePeriod) -> Result<PortfolioPerformance, Box<dyn std::error::Error>> {
        let data = self.performance_data.read().await;
        let portfolio_data = data.get(&portfolio_id).cloned().unwrap_or_default();

        if portfolio_data.is_empty() {
            return Ok(PortfolioPerformance::default());
        }

        let filtered_data = self.filter_data_by_period(portfolio_data, period).await?;
        
        if filtered_data.is_empty() {
            return Ok(PortfolioPerformance::default());
        }

        let performance = self.calculate_performance_metrics(&filtered_data).await?;
        Ok(performance)
    }

    /// Filter data by performance period
    async fn filter_data_by_period(&self, data: Vec<PerformanceDataPoint>, period: PerformancePeriod) -> Result<Vec<PerformanceDataPoint>, Box<dyn std::error::Error>> {
        let now = Utc::now();
        let cutoff_time = match period {
            PerformancePeriod::Day => now - chrono::Duration::days(1),
            PerformancePeriod::Week => now - chrono::Duration::weeks(1),
            PerformancePeriod::Month => now - chrono::Duration::days(30),
            PerformancePeriod::Quarter => now - chrono::Duration::days(90),
            PerformancePeriod::Year => now - chrono::Duration::days(365),
            PerformancePeriod::AllTime => DateTime::<Utc>::MIN_UTC,
        };

        let filtered_data: Vec<PerformanceDataPoint> = data.into_iter()
            .filter(|point| point.timestamp >= cutoff_time)
            .collect();

        Ok(filtered_data)
    }

    /// Calculate performance metrics
    async fn calculate_performance_metrics(&self, data: &[PerformanceDataPoint]) -> Result<PortfolioPerformance, Box<dyn std::error::Error>> {
        if data.is_empty() {
            return Ok(PortfolioPerformance::default());
        }

        let first_value = data.first().unwrap().total_value.to_f64().unwrap_or(0.0);
        let last_value = data.last().unwrap().total_value.to_f64().unwrap_or(0.0);
        
        let total_return = if first_value > 0.0 {
            ((last_value - first_value) / first_value) * 100.0
        } else {
            0.0
        };

        let returns: Vec<f64> = data.iter()
            .map(|point| point.return_rate)
            .collect();

        let sharpe_ratio = self.calculate_sharpe_ratio(&returns).await?;
        let max_drawdown = self.calculate_max_drawdown(data).await?;
        let volatility = self.calculate_volatility(&returns).await?;
        let var_95 = self.calculate_var_95(&returns).await?;

        let performance = PortfolioPerformance {
            total_return,
            sharpe_ratio,
            max_drawdown,
            volatility,
            var_95,
            data_points: data.to_vec(),
            start_value: first_value,
            end_value: last_value,
            period_start: data.first().unwrap().timestamp,
            period_end: data.last().unwrap().timestamp,
        };

        Ok(performance)
    }

    /// Calculate Sharpe ratio
    async fn calculate_sharpe_ratio(&self, returns: &[f64]) -> Result<f64, Box<dyn std::error::Error>> {
        if returns.is_empty() {
            return Ok(0.0);
        }

        let avg_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance: f64 = returns.iter()
            .map(|r| (r - avg_return).powi(2))
            .sum::<f64>() / returns.len() as f64;
        let std_dev = variance.sqrt();

        if std_dev == 0.0 {
            return Ok(0.0);
        }

        // Assuming risk-free rate of 2% annually
        let risk_free_rate = 2.0 / 365.0; // Daily risk-free rate
        let sharpe_ratio = (avg_return - risk_free_rate) / std_dev;
        
        Ok(sharpe_ratio)
    }

    /// Calculate maximum drawdown
    async fn calculate_max_drawdown(&self, data: &[PerformanceDataPoint]) -> Result<f64, Box<dyn std::error::Error>> {
        if data.is_empty() {
            return Ok(0.0);
        }

        let mut peak = data[0].total_value.to_f64().unwrap_or(0.0);
        let mut max_drawdown = 0.0;

        for point in data {
            let value = point.total_value.to_f64().unwrap_or(0.0);
            
            if value > peak {
                peak = value;
            } else {
                let drawdown = (peak - value) / peak * 100.0;
                if drawdown > max_drawdown {
                    max_drawdown = drawdown;
                }
            }
        }

        Ok(max_drawdown)
    }

    /// Calculate volatility
    async fn calculate_volatility(&self, returns: &[f64]) -> Result<f64, Box<dyn std::error::Error>> {
        if returns.is_empty() {
            return Ok(0.0);
        }

        let avg_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance: f64 = returns.iter()
            .map(|r| (r - avg_return).powi(2))
            .sum::<f64>() / returns.len() as f64;
        let volatility = variance.sqrt();

        Ok(volatility)
    }

    /// Calculate Value at Risk (95%)
    async fn calculate_var_95(&self, returns: &[f64]) -> Result<f64, Box<dyn std::error::Error>> {
        if returns.is_empty() {
            return Ok(0.0);
        }

        let mut sorted_returns = returns.to_vec();
        sorted_returns.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let var_index = (returns.len() as f64 * 0.05) as usize;
        let var = sorted_returns.get(var_index).unwrap_or(&0.0);
        
        Ok(var.abs())
    }

    /// Get performance comparison
    pub async fn get_performance_comparison(&self, portfolio_ids: Vec<Uuid>, period: PerformancePeriod) -> Result<Vec<PortfolioPerformance>, Box<dyn std::error::Error>> {
        let mut performances = Vec::new();

        for portfolio_id in portfolio_ids {
            let performance = self.get_performance(portfolio_id, period.clone()).await?;
            performances.push(performance);
        }

        Ok(performances)
    }

    /// Get performance benchmark comparison
    pub async fn get_benchmark_comparison(&self, portfolio_id: Uuid, benchmark_data: Vec<PerformanceDataPoint>, period: PerformancePeriod) -> Result<BenchmarkComparison, Box<dyn std::error::Error>> {
        let portfolio_performance = self.get_performance(portfolio_id, period.clone()).await?;
        let benchmark_performance = self.calculate_performance_metrics(&benchmark_data).await?;

        let comparison = BenchmarkComparison {
            portfolio_performance: portfolio_performance.clone(),
            benchmark_performance: benchmark_performance.clone(),
            excess_return: portfolio_performance.total_return - benchmark_performance.total_return,
            tracking_error: self.calculate_tracking_error(&portfolio_performance, &benchmark_performance).await?,
            information_ratio: self.calculate_information_ratio(&portfolio_performance, &benchmark_performance).await?,
        };

        Ok(comparison)
    }

    /// Calculate tracking error
    async fn calculate_tracking_error(&self, _portfolio: &PortfolioPerformance, _benchmark: &PortfolioPerformance) -> Result<f64, Box<dyn std::error::Error>> {
        // TODO: Implement tracking error calculation
        Ok(0.0)
    }

    /// Calculate information ratio
    async fn calculate_information_ratio(&self, _portfolio: &PortfolioPerformance, _benchmark: &PortfolioPerformance) -> Result<f64, Box<dyn std::error::Error>> {
        // TODO: Implement information ratio calculation
        Ok(0.0)
    }
}

/// Performance Data Point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceDataPoint {
    pub timestamp: DateTime<Utc>,
    pub total_value: Decimal,
    pub return_rate: f64,
}

/// Portfolio Performance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioPerformance {
    pub total_return: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub volatility: f64,
    pub var_95: f64,
    pub data_points: Vec<PerformanceDataPoint>,
    pub start_value: f64,
    pub end_value: f64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

impl Default for PortfolioPerformance {
    fn default() -> Self {
        Self {
            total_return: 0.0,
            sharpe_ratio: 0.0,
            max_drawdown: 0.0,
            volatility: 0.0,
            var_95: 0.0,
            data_points: Vec::new(),
            start_value: 0.0,
            end_value: 0.0,
            period_start: Utc::now(),
            period_end: Utc::now(),
        }
    }
}

/// Benchmark Comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub portfolio_performance: PortfolioPerformance,
    pub benchmark_performance: PortfolioPerformance,
    pub excess_return: f64,
    pub tracking_error: f64,
    pub information_ratio: f64,
}

/// Performance Attribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAttribution {
    pub portfolio_id: Uuid,
    pub period: PerformancePeriod,
    pub total_return: f64,
    pub asset_allocation_effect: f64,
    pub stock_selection_effect: f64,
    pub interaction_effect: f64,
    pub residual: f64,
}

/// Performance Report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceReport {
    pub portfolio_id: Uuid,
    pub report_date: DateTime<Utc>,
    pub period: PerformancePeriod,
    pub summary: PortfolioPerformance,
    pub attribution: Option<PerformanceAttribution>,
    pub benchmark_comparison: Option<BenchmarkComparison>,
    pub risk_metrics: RiskMetrics,
    pub recommendations: Vec<String>,
}

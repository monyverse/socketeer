pub mod portfolio;
pub mod rebalancing;
pub mod performance;
pub mod allocation;

pub use portfolio::*;
pub use rebalancing::*;
pub use performance::*;
pub use allocation::*;

use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};

/// Portfolio Management System
pub struct PortfolioManagementSystem {
    pub portfolios: Arc<RwLock<std::collections::HashMap<Uuid, Portfolio>>>,
    pub rebalancing_jobs: Arc<RwLock<std::collections::HashMap<Uuid, RebalancingJob>>>,
    pub performance_tracker: Arc<PerformanceTracker>,
    pub allocation_manager: Arc<AllocationManager>,
}

impl PortfolioManagementSystem {
    pub fn new() -> Self {
        Self {
            portfolios: Arc::new(RwLock::new(std::collections::HashMap::new())),
            rebalancing_jobs: Arc::new(RwLock::new(std::collections::HashMap::new())),
            performance_tracker: Arc::new(PerformanceTracker::new()),
            allocation_manager: Arc::new(AllocationManager::new()),
        }
    }

    /// Create a new portfolio
    pub async fn create_portfolio(&self, user_id: Uuid, name: String, initial_capital: Decimal) -> Result<Uuid, Box<dyn std::error::Error>> {
        let portfolio_id = Uuid::new_v4();
        
        let portfolio = Portfolio {
            id: portfolio_id,
            user_id,
            name,
            total_value: initial_capital,
            cash_balance: initial_capital,
            positions: std::collections::HashMap::new(),
            target_allocation: std::collections::HashMap::new(),
            rebalancing_frequency: RebalancingFrequency::Monthly,
            last_rebalanced: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut portfolios = self.portfolios.write().await;
        portfolios.insert(portfolio_id, portfolio);

        Ok(portfolio_id)
    }

    /// Get portfolio by ID
    pub async fn get_portfolio(&self, portfolio_id: Uuid) -> Result<Option<Portfolio>, Box<dyn std::error::Error>> {
        let portfolios = self.portfolios.read().await;
        Ok(portfolios.get(&portfolio_id).cloned())
    }

    /// Get user portfolios
    pub async fn get_user_portfolios(&self, user_id: Uuid) -> Result<Vec<Portfolio>, Box<dyn std::error::Error>> {
        let portfolios = self.portfolios.read().await;
        Ok(portfolios.values()
            .filter(|p| p.user_id == user_id)
            .cloned()
            .collect())
    }

    /// Update portfolio positions
    pub async fn update_positions(&self, portfolio_id: Uuid, positions: std::collections::HashMap<String, PortfolioPosition>) -> Result<(), Box<dyn std::error::Error>> {
        let mut portfolios = self.portfolios.write().await;
        if let Some(portfolio) = portfolios.get_mut(&portfolio_id) {
            portfolio.positions = positions;
            portfolio.updated_at = Utc::now();
            
            // Recalculate total value
            self.recalculate_portfolio_value(portfolio).await?;
        }
        Ok(())
    }

    /// Set target allocation
    pub async fn set_target_allocation(&self, portfolio_id: Uuid, allocation: std::collections::HashMap<String, f64>) -> Result<(), Box<dyn std::error::Error>> {
        let mut portfolios = self.portfolios.write().await;
        if let Some(portfolio) = portfolios.get_mut(&portfolio_id) {
            portfolio.target_allocation = allocation;
            portfolio.updated_at = Utc::now();
        }
        Ok(())
    }

    /// Trigger portfolio rebalancing
    pub async fn trigger_rebalancing(&self, portfolio_id: Uuid) -> Result<Uuid, Box<dyn std::error::Error>> {
        let portfolio = self.get_portfolio(portfolio_id).await?
            .ok_or("Portfolio not found")?;

        let job_id = Uuid::new_v4();
        let rebalancing_job = RebalancingJob {
            id: job_id,
            portfolio_id,
            status: RebalancingStatus::Pending,
            current_allocation: portfolio.positions.clone(),
            target_allocation: portfolio.target_allocation.clone(),
            required_trades: Vec::new(),
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
        };

        let mut jobs = self.rebalancing_jobs.write().await;
        jobs.insert(job_id, rebalancing_job);

        // Start rebalancing process
        self.start_rebalancing(job_id).await?;

        Ok(job_id)
    }

    /// Get rebalancing job status
    pub async fn get_rebalancing_status(&self, job_id: Uuid) -> Result<Option<RebalancingJob>, Box<dyn std::error::Error>> {
        let jobs = self.rebalancing_jobs.read().await;
        Ok(jobs.get(&job_id).cloned())
    }

    /// Get portfolio performance
    pub async fn get_portfolio_performance(&self, portfolio_id: Uuid, period: PerformancePeriod) -> Result<PortfolioPerformance, Box<dyn std::error::Error>> {
        self.performance_tracker.get_performance(portfolio_id, period).await
    }

    /// Get portfolio analytics
    pub async fn get_portfolio_analytics(&self, portfolio_id: Uuid) -> Result<PortfolioAnalytics, Box<dyn std::error::Error>> {
        let portfolio = self.get_portfolio(portfolio_id).await?
            .ok_or("Portfolio not found")?;

        let analytics = PortfolioAnalytics {
            portfolio_id,
            total_value: portfolio.total_value,
            cash_balance: portfolio.cash_balance,
            total_positions: portfolio.positions.len(),
            diversification_score: self.calculate_diversification_score(&portfolio).await?,
            risk_metrics: self.calculate_risk_metrics(&portfolio).await?,
            allocation_analysis: self.analyze_allocation(&portfolio).await?,
            last_updated: portfolio.updated_at,
        };

        Ok(analytics)
    }

    // Internal methods
    async fn recalculate_portfolio_value(&self, portfolio: &mut Portfolio) -> Result<(), Box<dyn std::error::Error>> {
        let positions_value: Decimal = portfolio.positions.values()
            .map(|pos| pos.current_value)
            .sum();
        
        portfolio.total_value = portfolio.cash_balance + positions_value;
        Ok(())
    }

    async fn start_rebalancing(&self, job_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let mut jobs = self.rebalancing_jobs.write().await;
        if let Some(job) = jobs.get_mut(&job_id) {
            job.status = RebalancingStatus::InProgress;
            job.started_at = Some(Utc::now());
        }

        // TODO: Implement actual rebalancing logic
        // This would involve:
        // 1. Calculating required trades
        // 2. Executing trades
        // 3. Updating portfolio positions
        // 4. Marking job as completed

        Ok(())
    }

    async fn calculate_diversification_score(&self, portfolio: &Portfolio) -> Result<f64, Box<dyn std::error::Error>> {
        if portfolio.positions.is_empty() {
            return Ok(0.0);
        }

        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        if total_value == 0.0 {
            return Ok(0.0);
        }

        // Calculate Herfindahl-Hirschman Index (HHI)
        let hhi: f64 = portfolio.positions.values()
            .map(|pos| {
                let weight = pos.current_value.to_f64().unwrap_or(0.0) / total_value;
                weight * weight
            })
            .sum();

        // Convert HHI to diversification score (0-1, higher is more diversified)
        let diversification_score = 1.0 - hhi;
        Ok(diversification_score)
    }

    async fn calculate_risk_metrics(&self, _portfolio: &Portfolio) -> Result<RiskMetrics, Box<dyn std::error::Error>> {
        // TODO: Implement actual risk calculation
        Ok(RiskMetrics {
            var_95: Decimal::new(-5000, 0),
            cvar_95: Decimal::new(-7500, 0),
            sharpe_ratio: 1.2,
            beta: 0.8,
            volatility: 0.15,
            max_drawdown: Decimal::new(-1000, 0),
        })
    }

    async fn analyze_allocation(&self, portfolio: &Portfolio) -> Result<AllocationAnalysis, Box<dyn std::error::Error>> {
        let mut analysis = AllocationAnalysis {
            current_allocation: std::collections::HashMap::new(),
            target_allocation: portfolio.target_allocation.clone(),
            deviations: std::collections::HashMap::new(),
            rebalancing_needed: false,
        };

        let total_value = portfolio.total_value.to_f64().unwrap_or(0.0);
        if total_value == 0.0 {
            return Ok(analysis);
        }

        // Calculate current allocation percentages
        for (asset, position) in &portfolio.positions {
            let percentage = (position.current_value.to_f64().unwrap_or(0.0) / total_value) * 100.0;
            analysis.current_allocation.insert(asset.clone(), percentage);
        }

        // Calculate deviations from target
        let mut total_deviation = 0.0;
        for (asset, target_pct) in &portfolio.target_allocation {
            let current_pct = analysis.current_allocation.get(asset).unwrap_or(&0.0);
            let deviation = (current_pct - target_pct).abs();
            analysis.deviations.insert(asset.clone(), deviation);
            total_deviation += deviation;
        }

        // Determine if rebalancing is needed (if total deviation > 5%)
        analysis.rebalancing_needed = total_deviation > 5.0;

        Ok(analysis)
    }
}

/// Portfolio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Portfolio {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub total_value: Decimal,
    pub cash_balance: Decimal,
    pub positions: std::collections::HashMap<String, PortfolioPosition>,
    pub target_allocation: std::collections::HashMap<String, f64>, // Asset -> Target Percentage
    pub rebalancing_frequency: RebalancingFrequency,
    pub last_rebalanced: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Portfolio Position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioPosition {
    pub asset: String,
    pub quantity: Decimal,
    pub average_price: Decimal,
    pub current_price: Decimal,
    pub current_value: Decimal,
    pub unrealized_pnl: Decimal,
    pub unrealized_pnl_percentage: f64,
    pub last_updated: DateTime<Utc>,
}

/// Rebalancing Frequency
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RebalancingFrequency {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Annually,
    Manual,
}

/// Rebalancing Status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RebalancingStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

/// Performance Period
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PerformancePeriod {
    Day,
    Week,
    Month,
    Quarter,
    Year,
    AllTime,
}

/// Risk Metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskMetrics {
    pub var_95: Decimal,
    pub cvar_95: Decimal,
    pub sharpe_ratio: f64,
    pub beta: f64,
    pub volatility: f64,
    pub max_drawdown: Decimal,
}

/// Allocation Analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationAnalysis {
    pub current_allocation: std::collections::HashMap<String, f64>,
    pub target_allocation: std::collections::HashMap<String, f64>,
    pub deviations: std::collections::HashMap<String, f64>,
    pub rebalancing_needed: bool,
}

/// Portfolio Analytics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioAnalytics {
    pub portfolio_id: Uuid,
    pub total_value: Decimal,
    pub cash_balance: Decimal,
    pub total_positions: usize,
    pub diversification_score: f64,
    pub risk_metrics: RiskMetrics,
    pub allocation_analysis: AllocationAnalysis,
    pub last_updated: DateTime<Utc>,
}

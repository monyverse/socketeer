use super::*;
use crate::models::{Order, OrderSide, OrderType, OrderState};
use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};

/// Backtest Configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestConfig {
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: Decimal,
    pub commission_rate: f64,
    pub slippage: f64,
    pub data_source: String,
    pub markets: Vec<String>,
}

/// Backtest Result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub id: Uuid,
    pub strategy_id: Uuid,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub total_return: Decimal,
    pub sharpe_ratio: f64,
    pub max_drawdown: Decimal,
    pub total_trades: u32,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub trades: Vec<BacktestTrade>,
    pub equity_curve: Vec<EquityPoint>,
}

/// Backtest Trade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub market: String,
    pub side: OrderSide,
    pub quantity: Decimal,
    pub price: Decimal,
    pub commission: Decimal,
    pub pnl: Decimal,
    pub signal_strength: f64,
}

/// Equity Curve Point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityPoint {
    pub timestamp: DateTime<Utc>,
    pub equity: Decimal,
    pub drawdown: Decimal,
}

/// Backtesting Engine
#[derive(Debug)]
pub struct BacktestingEngine {
    pub config: BacktestConfig,
    pub portfolio: Portfolio,
    pub trades: Vec<BacktestTrade>,
    pub equity_curve: Vec<EquityPoint>,
}

impl BacktestingEngine {
    pub fn new(config: BacktestConfig) -> Self {
        let portfolio = Portfolio {
            cash: config.initial_capital,
            positions: std::collections::HashMap::new(),
            total_pnl: Decimal::ZERO,
        };

        Self {
            config,
            portfolio,
            trades: Vec::new(),
            equity_curve: Vec::new(),
        }
    }

    /// Run backtest for a strategy
    pub async fn run_backtest(&mut self, strategy: &TradingStrategy, historical_data: &[MarketData]) -> Result<BacktestResult, Box<dyn std::error::Error>> {
        let mut current_equity = self.config.initial_capital;
        let mut peak_equity = current_equity;
        let mut max_drawdown = Decimal::ZERO;

        // Initialize equity curve
        self.equity_curve.push(EquityPoint {
            timestamp: self.config.start_date,
            equity: current_equity,
            drawdown: Decimal::ZERO,
        });

        // Process historical data
        for data_point in historical_data {
            // Generate signals for current data point
            let signals = self.generate_signals_for_data_point(strategy, data_point).await?;
            
            // Execute signals
            for signal in signals {
                let trade = self.execute_signal(signal, data_point).await?;
                if let Some(trade) = trade {
                    self.trades.push(trade.clone());
                    
                    // Update portfolio
                    self.update_portfolio(&trade);
                    
                    // Update equity curve
                    current_equity = self.calculate_total_equity(data_point.close);
                    if current_equity > peak_equity {
                        peak_equity = current_equity;
                    }
                    
                    let drawdown = (current_equity - peak_equity) / peak_equity * Decimal::from(100);
                    if drawdown < max_drawdown {
                        max_drawdown = drawdown;
                    }
                    
                    self.equity_curve.push(EquityPoint {
                        timestamp: data_point.timestamp,
                        equity: current_equity,
                        drawdown,
                    });
                }
            }
        }

        // Calculate performance metrics
        let total_return = (current_equity - self.config.initial_capital) / self.config.initial_capital * Decimal::from(100);
        let sharpe_ratio = self.calculate_sharpe_ratio();
        let win_rate = self.calculate_win_rate();
        let profit_factor = self.calculate_profit_factor();

        Ok(BacktestResult {
            id: Uuid::new_v4(),
            strategy_id: strategy.id,
            start_date: self.config.start_date,
            end_date: self.config.end_date,
            total_return,
            sharpe_ratio,
            max_drawdown,
            total_trades: self.trades.len() as u32,
            win_rate,
            profit_factor,
            trades: self.trades.clone(),
            equity_curve: self.equity_curve.clone(),
        })
    }

    /// Generate signals for a data point
    async fn generate_signals_for_data_point(&self, strategy: &TradingStrategy, data_point: &MarketData) -> Result<Vec<TradingSignal>, Box<dyn std::error::Error>> {
        // Create strategy implementation based on strategy type
        let strategy_impl = StrategyFactory::create_strategy(
            strategy.strategy_type.clone(),
            strategy.parameters.clone(),
            data_point.market.clone(),
        )?;

        // Generate signals
        strategy_impl.calculate_signals(data_point)
    }

    /// Execute a trading signal
    async fn execute_signal(&mut self, signal: TradingSignal, data_point: &MarketData) -> Result<Option<BacktestTrade>, Box<dyn std::error::Error>> {
        // Calculate position size based on signal strength and available capital
        let position_size = self.calculate_position_size(&signal, data_point.close)?;
        
        if position_size == Decimal::ZERO {
            return Ok(None);
        }

        // Apply slippage
        let execution_price = self.apply_slippage(data_point.close, signal.signal_type);
        
        // Calculate commission
        let trade_value = position_size * execution_price;
        let commission = trade_value * Decimal::from_f64(self.config.commission_rate).unwrap_or(Decimal::ZERO);

        // Create trade
        let trade = BacktestTrade {
            id: Uuid::new_v4(),
            timestamp: signal.timestamp,
            market: signal.market,
            side: match signal.signal_type {
                SignalType::Buy => OrderSide::Buy,
                SignalType::Sell => OrderSide::Sell,
                SignalType::Hold => return Ok(None), // Skip hold signals
            },
            quantity: position_size,
            price: execution_price,
            commission,
            pnl: Decimal::ZERO, // Will be calculated when position is closed
            signal_strength: signal.strength,
        };

        Ok(Some(trade))
    }

    /// Update portfolio with trade
    fn update_portfolio(&mut self, trade: &BacktestTrade) {
        match trade.side {
            OrderSide::Buy => {
                // Deduct cash for purchase
                let cost = trade.quantity * trade.price + trade.commission;
                self.portfolio.cash -= cost;
                
                // Add to position
                let current_position = self.portfolio.positions.entry(trade.market.clone()).or_insert(Decimal::ZERO);
                *current_position += trade.quantity;
            }
            OrderSide::Sell => {
                // Add cash from sale
                let proceeds = trade.quantity * trade.price - trade.commission;
                self.portfolio.cash += proceeds;
                
                // Reduce position
                let current_position = self.portfolio.positions.entry(trade.market.clone()).or_insert(Decimal::ZERO);
                *current_position -= trade.quantity;
                
                // Calculate PnL if position is closed
                if *current_position == Decimal::ZERO {
                    // TODO: Calculate actual PnL based on average entry price
                    self.portfolio.total_pnl += proceeds; // Simplified
                }
            }
        }
    }

    /// Calculate total equity
    fn calculate_total_equity(&self, current_price: Decimal) -> Decimal {
        let positions_value: Decimal = self.portfolio.positions.iter()
            .map(|(_, quantity)| quantity * current_price)
            .sum();
        
        self.portfolio.cash + positions_value
    }

    /// Calculate position size based on signal strength and risk management
    fn calculate_position_size(&self, signal: &TradingSignal, current_price: Decimal) -> Result<Decimal, Box<dyn std::error::Error>> {
        // Simple position sizing based on signal strength and available capital
        let risk_per_trade = self.config.initial_capital * Decimal::from_f64(0.02).unwrap_or(Decimal::ZERO); // 2% risk per trade
        let position_value = risk_per_trade * Decimal::from_f64(signal.strength).unwrap_or(Decimal::ZERO);
        
        if position_value <= Decimal::ZERO {
            return Ok(Decimal::ZERO);
        }
        
        let position_size = position_value / current_price;
        Ok(position_size)
    }

    /// Apply slippage to execution price
    fn apply_slippage(&self, price: Decimal, signal_type: SignalType) -> Decimal {
        let slippage_multiplier = match signal_type {
            SignalType::Buy => 1.0 + self.config.slippage / 100.0,
            SignalType::Sell => 1.0 - self.config.slippage / 100.0,
            SignalType::Hold => 1.0, // No slippage for hold signals
        };
        
        price * Decimal::from_f64(slippage_multiplier).unwrap_or(price)
    }

    /// Calculate Sharpe ratio
    fn calculate_sharpe_ratio(&self) -> f64 {
        if self.equity_curve.len() < 2 {
            return 0.0;
        }

        // Calculate daily returns
        let mut returns = Vec::new();
        for i in 1..self.equity_curve.len() {
            let prev_equity = self.equity_curve[i - 1].equity.to_f64().unwrap_or(0.0);
            let curr_equity = self.equity_curve[i].equity.to_f64().unwrap_or(0.0);
            
            if prev_equity > 0.0 {
                let daily_return = (curr_equity - prev_equity) / prev_equity;
                returns.push(daily_return);
            }
        }

        if returns.is_empty() {
            return 0.0;
        }

        // Calculate average return and standard deviation
        let avg_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance: f64 = returns.iter()
            .map(|r| (r - avg_return).powi(2))
            .sum::<f64>() / returns.len() as f64;
        let std_dev = variance.sqrt();

        if std_dev == 0.0 {
            return 0.0;
        }

        // Annualized Sharpe ratio (assuming daily data)
        (avg_return / std_dev) * (252.0_f64).sqrt()
    }

    /// Calculate win rate
    fn calculate_win_rate(&self) -> f64 {
        if self.trades.is_empty() {
            return 0.0;
        }

        let winning_trades = self.trades.iter()
            .filter(|trade| trade.pnl > Decimal::ZERO)
            .count();

        winning_trades as f64 / self.trades.len() as f64
    }

    /// Calculate profit factor
    fn calculate_profit_factor(&self) -> f64 {
        let total_profit: f64 = self.trades.iter()
            .filter(|trade| trade.pnl > Decimal::ZERO)
            .map(|trade| trade.pnl.to_f64().unwrap_or(0.0))
            .sum();

        let total_loss: f64 = self.trades.iter()
            .filter(|trade| trade.pnl < Decimal::ZERO)
            .map(|trade| trade.pnl.to_f64().unwrap_or(0.0).abs())
            .sum();

        if total_loss == 0.0 {
            return 0.0;
        }

        total_profit / total_loss
    }
}

/// Portfolio for backtesting
#[derive(Debug, Clone)]
pub struct Portfolio {
    pub cash: Decimal,
    pub positions: std::collections::HashMap<String, Decimal>,
    pub total_pnl: Decimal,
}

/// Backtest Report Generator
pub struct BacktestReportGenerator;

impl BacktestReportGenerator {
    /// Generate comprehensive backtest report
    pub fn generate_report(result: &BacktestResult) -> serde_json::Value {
        serde_json::json!({
            "summary": {
                "strategy_id": result.strategy_id,
                "period": {
                    "start": result.start_date,
                    "end": result.end_date
                },
                "total_return": result.total_return,
                "sharpe_ratio": result.sharpe_ratio,
                "max_drawdown": result.max_drawdown,
                "total_trades": result.total_trades,
                "win_rate": result.win_rate,
                "profit_factor": result.profit_factor
            },
            "trades": result.trades,
            "equity_curve": result.equity_curve,
            "risk_metrics": {
                "var_95": Self::calculate_var_95(&result.equity_curve),
                "cvar_95": Self::calculate_cvar_95(&result.equity_curve),
                "calmar_ratio": Self::calculate_calmar_ratio(result),
                "sortino_ratio": Self::calculate_sortino_ratio(&result.equity_curve),
            }
        })
    }

    /// Calculate Value at Risk (95%)
    fn calculate_var_95(equity_curve: &[EquityPoint]) -> f64 {
        if equity_curve.len() < 2 {
            return 0.0;
        }

        let mut returns = Vec::new();
        for i in 1..equity_curve.len() {
            let prev_equity = equity_curve[i - 1].equity.to_f64().unwrap_or(0.0);
            let curr_equity = equity_curve[i].equity.to_f64().unwrap_or(0.0);
            
            if prev_equity > 0.0 {
                let daily_return = (curr_equity - prev_equity) / prev_equity;
                returns.push(daily_return);
            }
        }

        if returns.is_empty() {
            return 0.0;
        }

        returns.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let var_index = (returns.len() as f64 * 0.05) as usize;
        returns.get(var_index).unwrap_or(&0.0).abs()
    }

    /// Calculate Conditional Value at Risk (95%)
    fn calculate_cvar_95(equity_curve: &[EquityPoint]) -> f64 {
        if equity_curve.len() < 2 {
            return 0.0;
        }

        let mut returns = Vec::new();
        for i in 1..equity_curve.len() {
            let prev_equity = equity_curve[i - 1].equity.to_f64().unwrap_or(0.0);
            let curr_equity = equity_curve[i].equity.to_f64().unwrap_or(0.0);
            
            if prev_equity > 0.0 {
                let daily_return = (curr_equity - prev_equity) / prev_equity;
                returns.push(daily_return);
            }
        }

        if returns.is_empty() {
            return 0.0;
        }

        returns.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let var_index = (returns.len() as f64 * 0.05) as usize;
        let tail_returns: f64 = returns.iter().take(var_index).sum();
        tail_returns / var_index as f64
    }

    /// Calculate Calmar ratio
    fn calculate_calmar_ratio(result: &BacktestResult) -> f64 {
        if result.max_drawdown == Decimal::ZERO {
            return 0.0;
        }

        let annual_return = result.total_return.to_f64().unwrap_or(0.0) / 252.0 * 365.0;
        let max_dd = result.max_drawdown.to_f64().unwrap_or(0.0).abs();
        
        annual_return / max_dd
    }

    /// Calculate Sortino ratio
    fn calculate_sortino_ratio(equity_curve: &[EquityPoint]) -> f64 {
        if equity_curve.len() < 2 {
            return 0.0;
        }

        let mut returns = Vec::new();
        for i in 1..equity_curve.len() {
            let prev_equity = equity_curve[i - 1].equity.to_f64().unwrap_or(0.0);
            let curr_equity = equity_curve[i].equity.to_f64().unwrap_or(0.0);
            
            if prev_equity > 0.0 {
                let daily_return = (curr_equity - prev_equity) / prev_equity;
                returns.push(daily_return);
            }
        }

        if returns.is_empty() {
            return 0.0;
        }

        let avg_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
        let downside_variance: f64 = returns.iter()
            .filter(|r| **r < 0.0)
            .map(|r| r.powi(2))
            .sum::<f64>() / returns.len() as f64;
        let downside_deviation = downside_variance.sqrt();

        if downside_deviation == 0.0 {
            return 0.0;
        }

        (avg_return / downside_deviation) * (252.0_f64).sqrt()
    }
}

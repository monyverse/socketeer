use tokio::sync::mpsc;
use tokio::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error};
use sqlx::PgPool;
use redis::Client as RedisClient;

use crate::database::Database;
use crate::monitoring::Metrics;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderUpdate {
    pub order_id: String,
    pub user_id: String,
    pub market: String,
    pub side: String,
    pub order_type: String,
    pub quantity: rust_decimal::Decimal,
    pub price: Option<rust_decimal::Decimal>,
    pub filled_quantity: rust_decimal::Decimal,
    pub remaining_quantity: rust_decimal::Decimal,
    pub average_price: Option<rust_decimal::Decimal>,
    pub status: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeNotification {
    pub trade_id: String,
    pub user_id: String,
    pub market: String,
    pub side: String,
    pub quantity: rust_decimal::Decimal,
    pub price: rust_decimal::Decimal,
    pub fee: rust_decimal::Decimal,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepositNotification {
    pub deposit_id: String,
    pub user_id: String,
    pub currency: String,
    pub amount: rust_decimal::Decimal,
    pub tx_hash: String,
    pub confirmations: u32,
    pub status: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawalNotification {
    pub withdrawal_id: String,
    pub user_id: String,
    pub currency: String,
    pub amount: rust_decimal::Decimal,
    pub fee: rust_decimal::Decimal,
    pub address: String,
    pub tx_hash: Option<String>,
    pub status: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAlert {
    pub alert_id: String,
    pub user_id: String,
    pub alert_type: String, // "login", "withdrawal", "api_key", "suspicious_activity"
    pub message: String,
    pub severity: String, // "low", "medium", "high", "critical"
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMaintenance {
    pub maintenance_id: String,
    pub title: String,
    pub message: String,
    pub start_time: i64,
    pub end_time: i64,
    pub affected_services: Vec<String>,
    pub severity: String, // "scheduled", "emergency"
    pub timestamp: i64,
}

#[derive(Debug)]
pub enum NotificationMessage {
    OrderUpdate(OrderUpdate),
    Trade(TradeNotification),
    Deposit(DepositNotification),
    Withdrawal(WithdrawalNotification),
    SecurityAlert(SecurityAlert),
    SystemMaintenance(SystemMaintenance),
    Shutdown,
}

#[derive(Clone)]
pub struct NotificationService {
    sender: mpsc::UnboundedSender<NotificationMessage>,
    config: crate::config::Config,
    metrics: Arc<Metrics>,
}

impl NotificationService {
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Notification service started");
        // TODO: Implement notification service main loop
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        Ok(())
    }

    pub fn new(config: crate::config::Config, metrics: Arc<Metrics>) -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        
        let processor = NotificationProcessor::new(config.clone(), metrics.clone());
        tokio::spawn(processor.run(receiver));
        
        Self {
            sender,
            config,
            metrics,
        }
    }
    
    pub fn send_order_update(&self, update: OrderUpdate) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::OrderUpdate(update))?;
        self.metrics.increment_order_notifications();
        Ok(())
    }
    
    pub fn send_trade_notification(&self, trade: TradeNotification) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::Trade(trade))?;
        self.metrics.increment_trade_notifications();
        Ok(())
    }
    
    pub fn send_deposit_notification(&self, deposit: DepositNotification) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::Deposit(deposit))?;
        self.metrics.increment_deposit_notifications();
        Ok(())
    }
    
    pub fn send_withdrawal_notification(&self, withdrawal: WithdrawalNotification) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::Withdrawal(withdrawal))?;
        self.metrics.increment_withdrawal_notifications();
        Ok(())
    }
    
    pub fn send_security_alert(&self, alert: SecurityAlert) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::SecurityAlert(alert))?;
        self.metrics.increment_security_alerts();
        Ok(())
    }
    
    pub fn send_system_maintenance(&self, maintenance: SystemMaintenance) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::SystemMaintenance(maintenance))?;
        self.metrics.increment_system_notifications();
        Ok(())
    }
    
    pub fn shutdown(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.sender.send(NotificationMessage::Shutdown)?;
        Ok(())
    }
}

struct NotificationProcessor {
    config: crate::config::Config,
    metrics: Arc<Metrics>,
    database: Option<Database>,
    email_client: Option<EmailClient>,
    sms_client: Option<SmsClient>,
    push_client: Option<PushClient>,
    websocket_connections: Arc<RwLock<HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>>>,
}

impl NotificationProcessor {
    fn new(config: crate::config::Config, metrics: Arc<Metrics>) -> Self {
        // Initialize database connection - will be done in run method
        let database = None;
        
        // Initialize email client
        let email_client = if let Some(email_config) = &config.notifications.email {
            EmailClient::new(email_config.clone()).ok()
        } else {
            None
        };
        
        // Initialize SMS client
        let sms_client = if let Some(sms_config) = &config.notifications.sms {
            SmsClient::new(sms_config.clone()).ok()
        } else {
            None
        };
        
        // Initialize push notification client
        let push_client = if let Some(push_config) = &config.notifications.push {
            PushClient::new(push_config.clone()).ok()
        } else {
            None
        };
        
        Self {
            config,
            metrics,
            database,
            email_client,
            sms_client,
            push_client,
            websocket_connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    async fn run(mut self, mut receiver: mpsc::UnboundedReceiver<NotificationMessage>) {
        info!("Notification processor started");
        
        while let Some(message) = receiver.recv().await {
            let start = Instant::now();
            
            match message {
                NotificationMessage::OrderUpdate(update) => {
                    if let Err(e) = self.process_order_update(update).await {
                        error!("Failed to process order update: {}", e);
                    }
                }
                NotificationMessage::Trade(trade) => {
                    if let Err(e) = self.process_trade_notification(trade).await {
                        error!("Failed to process trade notification: {}", e);
                    }
                }
                NotificationMessage::Deposit(deposit) => {
                    if let Err(e) = self.process_deposit_notification(deposit).await {
                        error!("Failed to process deposit notification: {}", e);
                    }
                }
                NotificationMessage::Withdrawal(withdrawal) => {
                    if let Err(e) = self.process_withdrawal_notification(withdrawal).await {
                        error!("Failed to process withdrawal notification: {}", e);
                    }
                }
                NotificationMessage::SecurityAlert(alert) => {
                    if let Err(e) = self.process_security_alert(alert).await {
                        error!("Failed to process security alert: {}", e);
                    }
                }
                NotificationMessage::SystemMaintenance(maintenance) => {
                    if let Err(e) = self.process_system_maintenance(maintenance).await {
                        error!("Failed to process system maintenance: {}", e);
                    }
                }
                NotificationMessage::Shutdown => {
                    info!("Notification processor shutting down");
                    break;
                }
            }
            
            let duration = start.elapsed();
            self.metrics.record_notification_processing_time(duration);
        }
        
        info!("Notification processor stopped");
    }
    
    async fn process_order_update(&self, update: OrderUpdate) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing order update: {} {} {} @ {:?}", 
              update.order_id, update.side, update.quantity, update.price);
        
        // Get user notification preferences
        let user_prefs = self.get_user_notification_preferences(&update.user_id).await?;
        
        // Create notification content
        let subject = format!("Order Update - {}", update.order_id);
        let message = format!(
            "Your {} order for {} {} at {} has been updated. Status: {}, Filled: {}, Remaining: {}",
            update.side,
            update.quantity,
            update.market,
            update.price.map(|p| p.to_string()).unwrap_or_else(|| "Market".to_string()),
            update.status,
            update.filled_quantity,
            update.remaining_quantity
        );
        
        // Send notifications based on user preferences
        if user_prefs.email_enabled {
            self.send_email_notification(&update.user_id, &subject, &message).await?;
        }
        
        if user_prefs.sms_enabled {
            self.send_sms_notification(&update.user_id, &message).await?;
        }
        
        if user_prefs.push_enabled {
            self.send_push_notification(&update.user_id, &subject, &message).await?;
        }
        
        // Send WebSocket notification
        self.send_websocket_notification(&update.user_id, "order_update", &update).await?;
        
        // Save notification to database
        self.save_notification(&update.user_id, "order_update", &subject, &message).await?;
        
        Ok(())
    }
    
    async fn process_trade_notification(&self, trade: TradeNotification) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing trade notification: {} {} {} @ {}", 
              trade.trade_id, trade.side, trade.quantity, trade.price);
        
        // Get user notification preferences
        let user_prefs = self.get_user_notification_preferences(&trade.user_id).await?;
        
        // Create notification content
        let subject = format!("Trade Executed - {}", trade.trade_id);
        let message = format!(
            "Your {} order has been executed. {} {} {} at {} (Fee: {})",
            trade.side,
            trade.quantity,
            trade.market,
            trade.side,
            trade.price,
            trade.fee
        );
        
        // Send notifications based on user preferences
        if user_prefs.email_enabled {
            self.send_email_notification(&trade.user_id, &subject, &message).await?;
        }
        
        if user_prefs.sms_enabled {
            self.send_sms_notification(&trade.user_id, &message).await?;
        }
        
        if user_prefs.push_enabled {
            self.send_push_notification(&trade.user_id, &subject, &message).await?;
        }
        
        // Send WebSocket notification
        self.send_websocket_notification(&trade.user_id, "trade", &trade).await?;
        
        // Save notification to database
        self.save_notification(&trade.user_id, "trade", &subject, &message).await?;
        
        Ok(())
    }
    
    async fn process_deposit_notification(&self, deposit: DepositNotification) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing deposit notification: {} {} {}", 
              deposit.deposit_id, deposit.currency, deposit.amount);
        
        // Get user notification preferences
        let user_prefs = self.get_user_notification_preferences(&deposit.user_id).await?;
        
        // Create notification content
        let subject = format!("Deposit {} - {}", deposit.status.to_uppercase(), deposit.deposit_id);
        let message = format!(
            "Your deposit of {} {} has been {}. TX Hash: {}, Confirmations: {}",
            deposit.amount,
            deposit.currency,
            deposit.status,
            deposit.tx_hash,
            deposit.confirmations
        );
        
        // Send notifications based on user preferences
        if user_prefs.email_enabled {
            self.send_email_notification(&deposit.user_id, &subject, &message).await?;
        }
        
        if user_prefs.sms_enabled {
            self.send_sms_notification(&deposit.user_id, &message).await?;
        }
        
        if user_prefs.push_enabled {
            self.send_push_notification(&deposit.user_id, &subject, &message).await?;
        }
        
        // Send WebSocket notification
        self.send_websocket_notification(&deposit.user_id, "deposit", &deposit).await?;
        
        // Save notification to database
        self.save_notification(&deposit.user_id, "deposit", &subject, &message).await?;
        
        Ok(())
    }
    
    async fn process_withdrawal_notification(&self, withdrawal: WithdrawalNotification) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing withdrawal notification: {} {} {}", 
              withdrawal.withdrawal_id, withdrawal.currency, withdrawal.amount);
        
        // Get user notification preferences
        let user_prefs = self.get_user_notification_preferences(&withdrawal.user_id).await?;
        
        // Create notification content
        let subject = format!("Withdrawal {} - {}", withdrawal.status.to_uppercase(), withdrawal.withdrawal_id);
        let message = format!(
            "Your withdrawal of {} {} has been {}. Address: {}, Fee: {}",
            withdrawal.amount,
            withdrawal.currency,
            withdrawal.status,
            withdrawal.address,
            withdrawal.fee
        );
        
        // Send notifications based on user preferences
        if user_prefs.email_enabled {
            self.send_email_notification(&withdrawal.user_id, &subject, &message).await?;
        }
        
        if user_prefs.sms_enabled {
            self.send_sms_notification(&withdrawal.user_id, &message).await?;
        }
        
        if user_prefs.push_enabled {
            self.send_push_notification(&withdrawal.user_id, &subject, &message).await?;
        }
        
        // Send WebSocket notification
        self.send_websocket_notification(&withdrawal.user_id, "withdrawal", &withdrawal).await?;
        
        // Save notification to database
        self.save_notification(&withdrawal.user_id, "withdrawal", &subject, &message).await?;
        
        Ok(())
    }
    
    async fn process_security_alert(&self, alert: SecurityAlert) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing security alert: {} {} {}", 
              alert.alert_id, alert.alert_type, alert.severity);
        
        // Get user notification preferences
        let user_prefs = self.get_user_notification_preferences(&alert.user_id).await?;
        
        // Create notification content
        let subject = format!("Security Alert - {}", alert.alert_type.to_uppercase());
        let message = format!(
            "Security Alert: {} (Severity: {})",
            alert.message,
            alert.severity
        );
        
        // Security alerts are always sent regardless of preferences
        self.send_email_notification(&alert.user_id, &subject, &message).await?;
        self.send_sms_notification(&alert.user_id, &message).await?;
        self.send_push_notification(&alert.user_id, &subject, &message).await?;
        
        // Send WebSocket notification
        self.send_websocket_notification(&alert.user_id, "security_alert", &alert).await?;
        
        // Save notification to database
        self.save_notification(&alert.user_id, "security_alert", &subject, &message).await?;
        
        Ok(())
    }
    
    async fn process_system_maintenance(&self, maintenance: SystemMaintenance) -> Result<(), Box<dyn std::error::Error>> {
        info!("Processing system maintenance: {} {}", 
              maintenance.maintenance_id, maintenance.severity);
        
        // Create notification content
        let subject = format!("System Maintenance - {}", maintenance.title);
        let message = format!(
            "System Maintenance: {} ({} - {})",
            maintenance.message,
            chrono::DateTime::from_timestamp(maintenance.start_time, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "Unknown".to_string()),
            chrono::DateTime::from_timestamp(maintenance.end_time, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "Unknown".to_string())
        );
        
        // System maintenance notifications are sent to all users
        self.broadcast_system_notification(&subject, &message).await?;
        
        // Save notification to database
        self.save_system_notification(&maintenance.maintenance_id, &subject, &message).await?;
        
        Ok(())
    }
    
    // Helper methods for sending notifications
    async fn send_email_notification(&self, user_id: &str, subject: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref email_client) = self.email_client {
            let user_email = self.get_user_email(user_id).await?;
            email_client.send_email(&user_email, subject, message).await?;
        }
        Ok(())
    }
    
    async fn send_sms_notification(&self, user_id: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref sms_client) = self.sms_client {
            let user_phone = self.get_user_phone(user_id).await?;
            sms_client.send_sms(&user_phone, message).await?;
        }
        Ok(())
    }
    
    async fn send_push_notification(&self, user_id: &str, title: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref push_client) = self.push_client {
            let device_token = self.get_user_device_token(user_id).await?;
            push_client.send_push(&device_token, title, message).await?;
        }
        Ok(())
    }
    
    async fn send_websocket_notification(&self, user_id: &str, notification_type: &str, data: &impl Serialize) -> Result<(), Box<dyn std::error::Error>> {
        let notification = serde_json::json!({
            "type": notification_type,
            "data": data,
            "timestamp": chrono::Utc::now().timestamp()
        });
        
        let connections = self.websocket_connections.read().await;
        if let Some(sender) = connections.get(user_id) {
            let _ = sender.send(notification.to_string());
        }
        
        Ok(())
    }
    
    async fn broadcast_system_notification(&self, subject: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Send to all connected WebSocket clients
        let notification = serde_json::json!({
            "type": "system_maintenance",
            "subject": subject,
            "message": message,
            "timestamp": chrono::Utc::now().timestamp()
        });
        
        let connections = self.websocket_connections.read().await;
        for (_, sender) in connections.iter() {
            let _ = sender.send(notification.to_string());
        }
        
        Ok(())
    }
    
    // Database helper methods
    async fn get_user_notification_preferences(&self, user_id: &str) -> Result<UserNotificationPreferences, Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = "SELECT email_enabled, sms_enabled, push_enabled FROM user_notification_preferences WHERE user_id = $1";
            
            let row = sqlx::query_as::<_, UserNotificationPreferences>(query)
                .bind(user_id)
                .fetch_one(&db.postgres)
                .await?;
            
            Ok(row)
        } else {
            // Default preferences if database is not available
            Ok(UserNotificationPreferences {
                user_id: user_id.to_string(),
                email_enabled: true,
                sms_enabled: false,
                push_enabled: false,
            })
        }
    }
    
    async fn get_user_email(&self, user_id: &str) -> Result<String, Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = "SELECT email FROM users WHERE id = $1";
            
            let row: (String,) = sqlx::query_as(query)
                .bind(user_id)
                .fetch_one(&db.postgres)
                .await?;
            
            Ok(row.0)
        } else {
            Ok("user@example.com".to_string()) // Fallback
        }
    }
    
    async fn get_user_phone(&self, user_id: &str) -> Result<String, Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = "SELECT phone FROM users WHERE id = $1";
            
            let row: (String,) = sqlx::query_as(query)
                .bind(user_id)
                .fetch_one(&db.postgres)
                .await?;
            
            Ok(row.0)
        } else {
            Ok("+1234567890".to_string()) // Fallback
        }
    }
    
    async fn get_user_device_token(&self, user_id: &str) -> Result<String, Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = "SELECT device_token FROM user_devices WHERE user_id = $1 AND active = true LIMIT 1";
            
            let row: (String,) = sqlx::query_as(query)
                .bind(user_id)
                .fetch_one(&db.postgres)
                .await?;
            
            Ok(row.0)
        } else {
            Ok("mock_device_token".to_string()) // Fallback
        }
    }
    
    async fn save_notification(&self, user_id: &str, notification_type: &str, subject: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = r#"
                INSERT INTO notifications (id, user_id, type, subject, message, read, created_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#;
            
            sqlx::query(query)
                .bind(uuid::Uuid::new_v4().to_string())
                .bind(user_id)
                .bind(notification_type)
                .bind(subject)
                .bind(message)
                .bind(false)
                .bind(chrono::Utc::now().timestamp())
                .execute(&db.postgres)
                .await?;
        }
        
        Ok(())
    }
    
    async fn save_system_notification(&self, maintenance_id: &str, subject: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(ref db) = self.database {
            let query = r#"
                INSERT INTO system_notifications (id, maintenance_id, subject, message, created_at)
                VALUES ($1, $2, $3, $4, $5)
            "#;
            
            sqlx::query(query)
                .bind(uuid::Uuid::new_v4().to_string())
                .bind(maintenance_id)
                .bind(subject)
                .bind(message)
                .bind(chrono::Utc::now().timestamp())
                .execute(&db.postgres)
                .await?;
        }
        
        Ok(())
    }
    
    pub async fn add_websocket_connection(&self, user_id: String, sender: tokio::sync::mpsc::UnboundedSender<String>) {
        let mut connections = self.websocket_connections.write().await;
        connections.insert(user_id, sender);
    }
    
    pub async fn remove_websocket_connection(&self, user_id: &str) {
        let mut connections = self.websocket_connections.write().await;
        connections.remove(user_id);
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
struct UserNotificationPreferences {
    pub user_id: String,
    pub email_enabled: bool,
    pub sms_enabled: bool,
    pub push_enabled: bool,
}

// Email client
struct EmailClient {
    smtp_server: String,
    smtp_port: u16,
    username: String,
    password: String,
    from_email: String,
}

impl EmailClient {
    fn new(config: crate::config::EmailConfig) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            smtp_server: config.smtp_host.clone(),
            smtp_port: config.smtp_port,
            username: config.username,
            password: config.password,
            from_email: config.from_address.clone(),
        })
    }
    
    async fn send_email(&self, to_email: &str, subject: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement actual email sending using a library like lettre
        info!("Email sent to {}: {} - {}", to_email, subject, message);
        Ok(())
    }
}

// SMS client
struct SmsClient {
    api_key: String,
    api_secret: String,
    from_number: String,
}

impl SmsClient {
    fn new(config: crate::config::SmsConfig) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            api_key: config.api_key,
            api_secret: config.api_secret,
            from_number: config.from_number,
        })
    }
    
    async fn send_sms(&self, to_number: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement actual SMS sending using a service like Twilio
        info!("SMS sent to {}: {}", to_number, message);
        Ok(())
    }
}

// Push notification client
struct PushClient {
    api_key: String,
    app_id: String,
}

impl PushClient {
    fn new(config: crate::config::PushConfig) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            api_key: config.api_key,
            app_id: config.provider.clone(),
        })
    }
    
    async fn send_push(&self, device_token: &str, title: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement actual push notification sending using Firebase or similar
        info!("Push notification sent to {}: {} - {}", device_token, title, message);
        Ok(())
    }
}

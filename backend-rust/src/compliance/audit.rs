use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tracing::{info, warn, error};

use crate::database::Database;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: String,
    pub details: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: Uuid,
    pub events: Vec<AuditEvent>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditQuery {
    pub user_id: Option<Uuid>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditSummary {
    pub total_events: u64,
    pub unique_users: u64,
    pub actions: std::collections::HashMap<String, u64>,
    pub resource_types: std::collections::HashMap<String, u64>,
    pub time_period: (DateTime<Utc>, DateTime<Utc>),
}

pub struct AuditTrail {
    database: Database,
    events: Arc<RwLock<std::collections::HashMap<Uuid, AuditEvent>>>,
    logs: Arc<RwLock<std::collections::HashMap<Uuid, AuditLog>>>,
}

impl AuditTrail {
    pub fn new(database: Database) -> Self {
        Self {
            database,
            events: Arc::new(RwLock::new(std::collections::HashMap::new())),
            logs: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Log an audit event
    pub async fn log_event(&self, event: AuditEvent) -> Result<(), Box<dyn std::error::Error>> {
        let mut events = self.events.write().await;
        events.insert(event.id, event.clone());

        // Save to database
        self.save_event_to_database(&event).await?;

        info!("Audit event logged: {} - {} - {}", 
              event.action, event.resource_type, event.resource_id);

        Ok(())
    }

    /// Log multiple events
    pub async fn log_events(&self, events: Vec<AuditEvent>) -> Result<(), Box<dyn std::error::Error>> {
        let mut events_map = self.events.write().await;
        
        let events_count = events.len();
        for event in events {
            events_map.insert(event.id, event.clone());
            self.save_event_to_database(&event).await?;
        }

        info!("Logged {} audit events", events_count);

        Ok(())
    }

    /// Get audit events by query
    pub async fn get_events(&self, query: AuditQuery) -> Result<Vec<AuditEvent>, Box<dyn std::error::Error>> {
        let events = self.events.read().await;
        let mut filtered_events: Vec<AuditEvent> = events
            .values()
            .filter(|event| {
                // Filter by user_id
                if let Some(user_id) = query.user_id {
                    if event.user_id != Some(user_id) {
                        return false;
                    }
                }

                // Filter by action
                if let Some(action) = &query.action {
                    if event.action != *action {
                        return false;
                    }
                }

                // Filter by resource_type
                if let Some(resource_type) = &query.resource_type {
                    if event.resource_type != *resource_type {
                        return false;
                    }
                }

                // Filter by resource_id
                if let Some(resource_id) = &query.resource_id {
                    if event.resource_id != *resource_id {
                        return false;
                    }
                }

                // Filter by time range
                if let Some(start_time) = query.start_time {
                    if event.timestamp < start_time {
                        return false;
                    }
                }

                if let Some(end_time) = query.end_time {
                    if event.timestamp > end_time {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        // Sort by timestamp (newest first)
        filtered_events.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // Apply limit and offset
        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(100);
        
        let start = offset.min(filtered_events.len());
        let end = (offset + limit).min(filtered_events.len());
        
        Ok(filtered_events[start..end].to_vec())
    }

    /// Get audit event by ID
    pub async fn get_event(&self, event_id: Uuid) -> Result<Option<AuditEvent>, Box<dyn std::error::Error>> {
        let events = self.events.read().await;
        Ok(events.get(&event_id).cloned())
    }

    /// Get audit summary
    pub async fn get_summary(&self, start_time: DateTime<Utc>, end_time: DateTime<Utc>) -> Result<AuditSummary, Box<dyn std::error::Error>> {
        let events = self.events.read().await;
        let filtered_events: Vec<&AuditEvent> = events
            .values()
            .filter(|event| event.timestamp >= start_time && event.timestamp <= end_time)
            .collect();

        let mut actions = std::collections::HashMap::new();
        let mut resource_types = std::collections::HashMap::new();
        let mut unique_users = std::collections::HashSet::new();

        for event in &filtered_events {
            *actions.entry(event.action.clone()).or_insert(0) += 1;
            *resource_types.entry(event.resource_type.clone()).or_insert(0) += 1;
            
            if let Some(user_id) = event.user_id {
                unique_users.insert(user_id);
            }
        }

        Ok(AuditSummary {
            total_events: filtered_events.len() as u64,
            unique_users: unique_users.len() as u64,
            actions,
            resource_types,
            time_period: (start_time, end_time),
        })
    }

    /// Create audit log
    pub async fn create_log(&self, events: Vec<AuditEvent>) -> Result<AuditLog, Box<dyn std::error::Error>> {
        let log = AuditLog {
            id: Uuid::new_v4(),
            events,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let mut logs = self.logs.write().await;
        logs.insert(log.id, log.clone());

        info!("Created audit log with {} events", log.events.len());

        Ok(log)
    }

    /// Get audit log by ID
    pub async fn get_log(&self, log_id: Uuid) -> Result<Option<AuditLog>, Box<dyn std::error::Error>> {
        let logs = self.logs.read().await;
        Ok(logs.get(&log_id).cloned())
    }

    /// Export audit events to CSV
    pub async fn export_to_csv(&self, query: AuditQuery) -> Result<String, Box<dyn std::error::Error>> {
        let events = self.get_events(query).await?;
        
        let mut csv = String::new();
        csv.push_str("ID,User ID,Action,Resource Type,Resource ID,Timestamp,IP Address,User Agent,Details\n");
        
        for event in events {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
                event.id,
                event.user_id.map(|id| id.to_string()).unwrap_or_default(),
                event.action,
                event.resource_type,
                event.resource_id,
                event.timestamp,
                event.ip_address.unwrap_or_default(),
                event.user_agent.unwrap_or_default(),
                event.details.to_string().replace("\"", "\"\""),
            ));
        }

        Ok(csv)
    }

    /// Export audit events to JSON
    pub async fn export_to_json(&self, query: AuditQuery) -> Result<String, Box<dyn std::error::Error>> {
        let events = self.get_events(query).await?;
        let json = serde_json::to_string_pretty(&events)?;
        Ok(json)
    }

    /// Clean up old audit events
    pub async fn cleanup_old_events(&self, cutoff_date: DateTime<Utc>) -> Result<usize, Box<dyn std::error::Error>> {
        let mut events = self.events.write().await;
        let initial_count = events.len();
        
        events.retain(|_, event| event.timestamp >= cutoff_date);
        
        let removed_count = initial_count - events.len();
        info!("Cleaned up {} old audit events", removed_count);
        
        Ok(removed_count)
    }

    /// Save event to database
    async fn save_event_to_database(&self, _event: &AuditEvent) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement database persistence
        // This would typically save to a dedicated audit table
        Ok(())
    }

    /// Get events by user
    pub async fn get_user_events(&self, user_id: Uuid, limit: Option<usize>) -> Result<Vec<AuditEvent>, Box<dyn std::error::Error>> {
        let query = AuditQuery {
            user_id: Some(user_id),
            action: None,
            resource_type: None,
            resource_id: None,
            start_time: None,
            end_time: None,
            limit,
            offset: None,
        };

        self.get_events(query).await
    }

    /// Get events by resource
    pub async fn get_resource_events(&self, resource_type: &str, resource_id: &str, limit: Option<usize>) -> Result<Vec<AuditEvent>, Box<dyn std::error::Error>> {
        let query = AuditQuery {
            user_id: None,
            action: None,
            resource_type: Some(resource_type.to_string()),
            resource_id: Some(resource_id.to_string()),
            start_time: None,
            end_time: None,
            limit,
            offset: None,
        };

        self.get_events(query).await
    }

    /// Get events by action
    pub async fn get_action_events(&self, action: &str, limit: Option<usize>) -> Result<Vec<AuditEvent>, Box<dyn std::error::Error>> {
        let query = AuditQuery {
            user_id: None,
            action: Some(action.to_string()),
            resource_type: None,
            resource_id: None,
            start_time: None,
            end_time: None,
            limit,
            offset: None,
        };

        self.get_events(query).await
    }
}

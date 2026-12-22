use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command")]
pub enum IpcCommand {
    GetTagValue { tag_id: String },
    SetTagValue { tag_id: String, value: crate::core::value::Value },
    GetAllTags,
    GetActiveAlarms,
    AcknowledgeAlarm { alarm_id: String, user: String },
    GetSystemStatus,
    LoadProject { path: String },
    SaveProject { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "response")]
pub enum IpcResponse {
    TagValue { tag_id: String, value: crate::core::value::Value, quality: crate::core::quality::Quality },
    TagList { tags: Vec<crate::core::tag::Tag> },
    AlarmList { alarms: Vec<crate::core::tag::AlarmEvent> },
    AckResult { success: bool, message: String },
    SystemStatus { status: crate::core::engine::SystemStatus },
    ProjectLoaded { success: bool, message: String },
    ProjectSaved { success: bool, message: String },
    Error { message: String },
}

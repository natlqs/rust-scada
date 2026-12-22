use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiProject {
    pub id: String,
    pub name: String,
    pub description: String,
    pub pages: Vec<HmiPage>,
    pub templates: Vec<HmiTemplate>,
    pub styles: HashMap<String, WidgetStyle>,
    pub scripts: Vec<HmiScript>,
    pub version: String,
}

impl Default for HmiProject {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "New Project".to_string(),
            description: String::new(),
            pages: vec![HmiPage::default()],
            templates: Vec::new(),
            styles: HashMap::new(),
            scripts: Vec::new(),
            version: "1.0".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiPage {
    pub id: String,
    pub name: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub background_color: String,
    pub background_image: Option<String>,
    pub widgets: Vec<WidgetInstance>,
    pub grid_enabled: bool,
    pub grid_size: u32,
    pub snap_to_grid: bool,
}

impl Default for HmiPage {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Main".to_string(),
            title: "Main Page".to_string(),
            width: 1920,
            height: 1080,
            background_color: "#1a1a2e".to_string(),
            background_image: None,
            widgets: Vec::new(),
            grid_enabled: true,
            grid_size: 10,
            snap_to_grid: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub widgets: Vec<WidgetInstance>,
    pub parameters: Vec<TemplateParameter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateParameter {
    pub name: String,
    pub data_type: String,
    pub default_value: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HmiScript {
    pub id: String,
    pub name: String,
    pub trigger: ScriptTrigger,
    pub code: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ScriptTrigger {
    OnPageLoad,
    OnPageUnload,
    OnTagChange { tag_id: String },
    OnTimer { interval_ms: u32 },
    OnAlarm { alarm_id: String },
    OnButtonClick { widget_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetStyle {
    pub fill_color: Option<String>,
    pub stroke_color: Option<String>,
    pub stroke_width: Option<f32>,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub font_color: Option<String>,
    pub font_weight: Option<String>,
    pub border_radius: Option<f32>,
    pub opacity: Option<f32>,
    pub shadow: Option<ShadowConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowConfig {
    pub color: String,
    pub blur: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetInstance {
    pub id: String,
    pub widget_type: WidgetType,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub z_index: i32,
    pub visible: bool,
    pub locked: bool,
    pub properties: HashMap<String, serde_json::Value>,
    pub animations: Vec<WidgetAnimation>,
    pub bindings: Vec<TagBinding>,
    pub events: Vec<WidgetEvent>,
}

impl Default for WidgetInstance {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            widget_type: WidgetType::Rectangle,
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 50.0,
            rotation: 0.0,
            z_index: 0,
            visible: true,
            locked: false,
            properties: HashMap::new(),
            animations: Vec::new(),
            bindings: Vec::new(),
            events: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum WidgetType {
    Rectangle,
    Circle,
    Ellipse,
    Line,
    Polyline,
    Polygon,
    Text,
    Button,
    Switch,
    Slider,
    Input,
    Gauge,
    BarChart,
    LineChart,
    PieChart,
    Trend,
    Table,
    Image,
    Symbol,
    Group,
    Iframe,
    AlarmBanner,
    AlarmList,
    TagValue,
    ProgressBar,
    Tank,
    Pipe,
    Valve,
    Motor,
    Pump,
    Conveyor,
    Custom { name: String },
}

impl WidgetType {
    pub fn display_name(&self) -> String {
        match self {
            WidgetType::Rectangle => "Rectangle".to_string(),
            WidgetType::Circle => "Circle".to_string(),
            WidgetType::Ellipse => "Ellipse".to_string(),
            WidgetType::Line => "Line".to_string(),
            WidgetType::Polyline => "Polyline".to_string(),
            WidgetType::Polygon => "Polygon".to_string(),
            WidgetType::Text => "Text".to_string(),
            WidgetType::Button => "Button".to_string(),
            WidgetType::Switch => "Switch".to_string(),
            WidgetType::Slider => "Slider".to_string(),
            WidgetType::Input => "Input".to_string(),
            WidgetType::Gauge => "Gauge".to_string(),
            WidgetType::BarChart => "Bar Chart".to_string(),
            WidgetType::LineChart => "Line Chart".to_string(),
            WidgetType::PieChart => "Pie Chart".to_string(),
            WidgetType::Trend => "Trend".to_string(),
            WidgetType::Table => "Table".to_string(),
            WidgetType::Image => "Image".to_string(),
            WidgetType::Symbol => "Symbol".to_string(),
            WidgetType::Group => "Group".to_string(),
            WidgetType::Iframe => "IFrame".to_string(),
            WidgetType::AlarmBanner => "Alarm Banner".to_string(),
            WidgetType::AlarmList => "Alarm List".to_string(),
            WidgetType::TagValue => "Tag Value".to_string(),
            WidgetType::ProgressBar => "Progress Bar".to_string(),
            WidgetType::Tank => "Tank".to_string(),
            WidgetType::Pipe => "Pipe".to_string(),
            WidgetType::Valve => "Valve".to_string(),
            WidgetType::Motor => "Motor".to_string(),
            WidgetType::Pump => "Pump".to_string(),
            WidgetType::Conveyor => "Conveyor".to_string(),
            WidgetType::Custom { name } => name.clone(),
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            WidgetType::Rectangle | WidgetType::Circle | WidgetType::Ellipse |
            WidgetType::Line | WidgetType::Polyline | WidgetType::Polygon => "Shapes",
            WidgetType::Text => "Text",
            WidgetType::Button | WidgetType::Switch | WidgetType::Slider | WidgetType::Input => "Controls",
            WidgetType::Gauge | WidgetType::BarChart | WidgetType::LineChart |
            WidgetType::PieChart | WidgetType::Trend | WidgetType::Table => "Charts",
            WidgetType::Image | WidgetType::Symbol => "Media",
            WidgetType::Group => "Layout",
            WidgetType::Iframe => "Web",
            WidgetType::AlarmBanner | WidgetType::AlarmList => "Alarms",
            WidgetType::TagValue | WidgetType::ProgressBar => "Data",
            WidgetType::Tank | WidgetType::Pipe | WidgetType::Valve |
            WidgetType::Motor | WidgetType::Pump | WidgetType::Conveyor => "Process",
            WidgetType::Custom { .. } => "Custom",
        }
    }

    pub fn default_size(&self) -> (f32, f32) {
        match self {
            WidgetType::Rectangle | WidgetType::Button => (120.0, 40.0),
            WidgetType::Circle => (60.0, 60.0),
            WidgetType::Ellipse => (100.0, 60.0),
            WidgetType::Line | WidgetType::Polyline => (100.0, 2.0),
            WidgetType::Polygon => (80.0, 80.0),
            WidgetType::Text => (150.0, 24.0),
            WidgetType::Switch => (60.0, 30.0),
            WidgetType::Slider => (200.0, 30.0),
            WidgetType::Input => (150.0, 32.0),
            WidgetType::Gauge => (150.0, 150.0),
            WidgetType::BarChart | WidgetType::LineChart => (300.0, 200.0),
            WidgetType::PieChart => (200.0, 200.0),
            WidgetType::Trend => (400.0, 250.0),
            WidgetType::Table => (400.0, 300.0),
            WidgetType::Image | WidgetType::Symbol => (100.0, 100.0),
            WidgetType::Group => (200.0, 150.0),
            WidgetType::Iframe => (400.0, 300.0),
            WidgetType::AlarmBanner => (800.0, 40.0),
            WidgetType::AlarmList => (400.0, 300.0),
            WidgetType::TagValue => (120.0, 30.0),
            WidgetType::ProgressBar => (200.0, 20.0),
            WidgetType::Tank => (80.0, 150.0),
            WidgetType::Pipe => (200.0, 20.0),
            WidgetType::Valve => (60.0, 60.0),
            WidgetType::Motor => (80.0, 80.0),
            WidgetType::Pump => (80.0, 100.0),
            WidgetType::Conveyor => (300.0, 60.0),
            WidgetType::Custom { .. } => (100.0, 100.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagBinding {
    pub property: String,
    pub tag_id: String,
    pub binding_type: BindingType,
    pub transform: Option<String>,
    pub write_back: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingType {
    Direct,
    Expression,
    Script,
    Scale { min_in: f64, max_in: f64, min_out: f64, max_out: f64 },
    Format { format_string: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetEvent {
    pub event_type: String,
    pub action: EventAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum EventAction {
    Navigate { page_id: String },
    WriteTag { tag_id: String, value: serde_json::Value },
    ToggleTag { tag_id: String },
    ShowPopup { page_id: String },
    ClosePopup,
    RunScript { script_id: String },
    AcknowledgeAlarm { alarm_id: String },
    OpenUrl { url: String, new_window: bool },
    SetProperty { widget_id: String, property: String, value: serde_json::Value },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetAnimation {
    pub property: String,
    pub animation_type: AnimationType,
    pub duration_ms: u32,
    pub easing: String,
    pub loop_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AnimationType {
    Fade { from: f32, to: f32 },
    Slide { from_x: f32, from_y: f32, to_x: f32, to_y: f32 },
    Scale { from: f32, to: f32 },
    Rotate { from: f32, to: f32 },
    Color { from: String, to: String },
    Blink { on_duration_ms: u32, off_duration_ms: u32 },
}

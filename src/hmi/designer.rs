use super::types::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignerState {
    pub selected_widget_ids: Vec<String>,
    pub clipboard: Vec<WidgetInstance>,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub grid_size: f32,
    pub current_tool: DesignerTool,
    pub current_page_id: String,
    pub undo_stack: Vec<DesignerAction>,
    pub redo_stack: Vec<DesignerAction>,
    pub max_undo_steps: usize,
}

impl Default for DesignerState {
    fn default() -> Self {
        Self {
            selected_widget_ids: Vec::new(),
            clipboard: Vec::new(),
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            show_grid: true,
            snap_to_grid: true,
            grid_size: 10.0,
            current_tool: DesignerTool::Select,
            current_page_id: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_undo_steps: 100,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DesignerTool {
    Select,
    Pan,
    Rectangle,
    Circle,
    Line,
    Text,
    Button,
    Image,
    Gauge,
    Trend,
    Tank,
    Valve,
    Motor,
    Pump,
    Pipe,
}

impl DesignerTool {
    pub fn cursor(&self) -> &'static str {
        match self {
            DesignerTool::Select => "default",
            DesignerTool::Pan => "grab",
            DesignerTool::Rectangle | DesignerTool::Circle | DesignerTool::Line => "crosshair",
            DesignerTool::Text => "text",
            _ => "pointer",
        }
    }

    pub fn is_drawing_tool(&self) -> bool {
        matches!(
            self,
            DesignerTool::Rectangle
            | DesignerTool::Circle
            | DesignerTool::Line
            | DesignerTool::Text
            | DesignerTool::Button
            | DesignerTool::Image
            | DesignerTool::Gauge
            | DesignerTool::Trend
            | DesignerTool::Tank
            | DesignerTool::Valve
            | DesignerTool::Motor
            | DesignerTool::Pump
            | DesignerTool::Pipe
        )
    }

    pub fn to_widget_type(&self) -> Option<WidgetType> {
        match self {
            DesignerTool::Rectangle => Some(WidgetType::Rectangle),
            DesignerTool::Circle => Some(WidgetType::Circle),
            DesignerTool::Text => Some(WidgetType::Text),
            DesignerTool::Button => Some(WidgetType::Button),
            DesignerTool::Image => Some(WidgetType::Image),
            DesignerTool::Gauge => Some(WidgetType::Gauge),
            DesignerTool::Trend => Some(WidgetType::Trend),
            DesignerTool::Tank => Some(WidgetType::Tank),
            DesignerTool::Valve => Some(WidgetType::Valve),
            DesignerTool::Motor => Some(WidgetType::Motor),
            DesignerTool::Pump => Some(WidgetType::Pump),
            DesignerTool::Pipe => Some(WidgetType::Pipe),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DesignerAction {
    AddWidget { page_id: String, widget: WidgetInstance },
    RemoveWidget { page_id: String, widget: WidgetInstance },
    MoveWidget { page_id: String, widget_id: String, old_x: f32, old_y: f32, new_x: f32, new_y: f32 },
    ResizeWidget { page_id: String, widget_id: String, old_w: f32, old_h: f32, new_w: f32, new_h: f32 },
    ModifyProperty { page_id: String, widget_id: String, property: String, old_value: Option<serde_json::Value>, new_value: Option<serde_json::Value> },
    GroupWidgets { page_id: String, group_id: String, widget_ids: Vec<String> },
    UngroupWidgets { page_id: String, group_id: String, widgets: Vec<WidgetInstance> },
    ReorderWidget { page_id: String, widget_id: String, old_z: i32, new_z: i32 },
    AddPage { project_id: String, page: HmiPage, index: usize },
    RemovePage { project_id: String, page: HmiPage, index: usize },
    ReorderPage { project_id: String, old_index: usize, new_index: usize },
}

impl DesignerState {
    pub fn push_undo(&mut self, action: DesignerAction) {
        self.undo_stack.push(action);
        if self.undo_stack.len() > self.max_undo_steps {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> Option<DesignerAction> {
        if let Some(action) = self.undo_stack.pop() {
            self.redo_stack.push(action.clone());
            Some(action)
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<DesignerAction> {
        if let Some(action) = self.redo_stack.pop() {
            self.undo_stack.push(action.clone());
            Some(action)
        } else {
            None
        }
    }

    pub fn snap_to_grid(&self, value: f32) -> f32 {
        if self.snap_to_grid {
            (value / self.grid_size).round() * self.grid_size
        } else {
            value
        }
    }

    pub fn world_to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        ((x + self.pan_x) * self.zoom, (y + self.pan_y) * self.zoom)
    }

    pub fn screen_to_world(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.zoom - self.pan_x, y / self.zoom - self.pan_y)
    }

    pub fn select_widget(&mut self, id: &str, additive: bool) {
        if additive {
            if !self.selected_widget_ids.contains(&id.to_string()) {
                self.selected_widget_ids.push(id.to_string());
            }
        } else {
            self.selected_widget_ids = vec![id.to_string()];
        }
    }

    pub fn deselect_all(&mut self) {
        self.selected_widget_ids.clear();
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.selected_widget_ids.contains(&id.to_string())
    }

    pub fn selection_bounds(&self, page: &HmiPage) -> Option<(f32, f32, f32, f32)> {
        let selected: Vec<&WidgetInstance> = page.widgets.iter()
            .filter(|w| self.is_selected(&w.id))
            .collect();

        if selected.is_empty() {
            return None;
        }

        let min_x = selected.iter().map(|w| w.x).fold(f32::INFINITY, |a, b| a.min(b));
        let min_y = selected.iter().map(|w| w.y).fold(f32::INFINITY, |a, b| a.min(b));
        let max_x = selected.iter().map(|w| w.x + w.width).fold(f32::NEG_INFINITY, |a, b| a.max(b));
        let max_y = selected.iter().map(|w| w.y + w.height).fold(f32::NEG_INFINITY, |a, b| a.max(b));

        Some((min_x, min_y, max_x, max_y))
    }
}

use super::types::*;

impl HmiPage {
    pub fn add_widget(&mut self, mut widget: WidgetInstance) -> String {
        let id = widget.id.clone();
        widget.z_index = self.widgets.len() as i32;
        self.widgets.push(widget);
        id
    }

    pub fn remove_widget(&mut self, id: &str) -> bool {
        let len = self.widgets.len();
        self.widgets.retain(|w| w.id != id);
        self.widgets.len() < len
    }

    pub fn get_widget(&self, id: &str) -> Option<&WidgetInstance> {
        self.widgets.iter().find(|w| w.id == id)
    }

    pub fn get_widget_mut(&mut self, id: &str) -> Option<&mut WidgetInstance> {
        self.widgets.iter_mut().find(|w| w.id == id)
    }

    pub fn widgets_by_type(&self, widget_type: &WidgetType) -> Vec<&WidgetInstance> {
        self.widgets.iter().filter(|w| std::mem::discriminant(&w.widget_type) == std::mem::discriminant(widget_type)).collect()
    }

    pub fn widgets_in_region(&self, x: f32, y: f32, width: f32, height: f32) -> Vec<&WidgetInstance> {
        self.widgets.iter().filter(|w| {
            w.x < x + width && w.x + w.width > x &&
            w.y < y + height && w.y + w.height > y
        }).collect()
    }

    pub fn bring_to_front(&mut self, id: &str) {
        if let Some(max_z) = self.widgets.iter().map(|w| w.z_index).max() {
            if let Some(widget) = self.widgets.iter_mut().find(|w| w.id == id) {
                widget.z_index = max_z + 1;
            }
        }
    }

    pub fn send_to_back(&mut self, id: &str) {
        if let Some(min_z) = self.widgets.iter().map(|w| w.z_index).min() {
            if let Some(widget) = self.widgets.iter_mut().find(|w| w.id == id) {
                widget.z_index = min_z - 1;
            }
        }
    }

    pub fn duplicate_widget(&mut self, id: &str) -> Option<String> {
        self.get_widget(id).cloned().map(|mut w| {
            w.id = uuid::Uuid::new_v4().to_string();
            w.x += 20.0;
            w.y += 20.0;
            self.add_widget(w)
        })
    }

    pub fn group_widgets(&mut self, ids: &[String]) -> Option<String> {
        if ids.len() < 2 {
            return None;
        }

        let group_id = uuid::Uuid::new_v4().to_string();
        let mut group_widget = WidgetInstance {
            id: group_id.clone(),
            widget_type: WidgetType::Group,
            x: f32::MAX,
            y: f32::MAX,
            width: 0.0,
            height: 0.0,
            rotation: 0.0,
            z_index: 0,
            visible: true,
            locked: false,
            properties: std::collections::HashMap::new(),
            animations: Vec::new(),
            bindings: Vec::new(),
            events: Vec::new(),
        };

        for id in ids {
            if let Some(widget) = self.get_widget(id) {
                group_widget.x = group_widget.x.min(widget.x);
                group_widget.y = group_widget.y.min(widget.y);
            }
        }

        let mut max_x = 0.0f32;
        let mut max_y = 0.0f32;
        for id in ids {
            if let Some(widget) = self.get_widget(id) {
                max_x = max_x.max(widget.x + widget.width);
                max_y = max_y.max(widget.y + widget.height);
            }
        }

        group_widget.width = max_x - group_widget.x;
        group_widget.height = max_y - group_widget.y;

        self.add_widget(group_widget);
        Some(group_id)
    }
}

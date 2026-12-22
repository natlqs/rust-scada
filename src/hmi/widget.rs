use super::types::*;

impl WidgetInstance {
    pub fn new(widget_type: WidgetType) -> Self {
        let (w, h) = widget_type.default_size();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            widget_type,
            x: 0.0,
            y: 0.0,
            width: w,
            height: h,
            rotation: 0.0,
            z_index: 0,
            visible: true,
            locked: false,
            properties: std::collections::HashMap::new(),
            animations: Vec::new(),
            bindings: Vec::new(),
            events: Vec::new(),
        }
    }

    pub fn with_position(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;
        self
    }

    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn with_property(mut self, key: &str, value: serde_json::Value) -> Self {
        self.properties.insert(key.to_string(), value);
        self
    }

    pub fn with_binding(mut self, binding: TagBinding) -> Self {
        self.bindings.push(binding);
        self
    }

    pub fn with_event(mut self, event: WidgetEvent) -> Self {
        self.events.push(event);
        self
    }

    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        if self.rotation == 0.0 {
            px >= self.x && px <= self.x + self.width &&
            py >= self.y && py <= self.y + self.height
        } else {
            let cx = self.x + self.width / 2.0;
            let cy = self.y + self.height / 2.0;
            let cos = (-self.rotation.to_radians()).cos();
            let sin = (-self.rotation.to_radians()).sin();
            let rx = cos * (px - cx) - sin * (py - cy) + cx;
            let ry = sin * (px - cx) + cos * (py - cy) + cy;
            rx >= self.x && rx <= self.x + self.width &&
            ry >= self.y && ry <= self.y + self.height
        }
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        (self.x, self.y, self.x + self.width, self.y + self.height)
    }

    pub fn move_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.width = width.max(1.0);
        self.height = height.max(1.0);
    }

    pub fn get_property(&self, key: &str) -> Option<&serde_json::Value> {
        self.properties.get(key)
    }

    pub fn set_property(&mut self, key: &str, value: serde_json::Value) {
        self.properties.insert(key.to_string(), value);
    }

    pub fn get_binding(&self, property: &str) -> Option<&TagBinding> {
        self.bindings.iter().find(|b| b.property == property)
    }

    pub fn is_interactive(&self) -> bool {
        matches!(
            self.widget_type,
            WidgetType::Button | WidgetType::Switch | WidgetType::Slider |
            WidgetType::Input | WidgetType::Valve | WidgetType::Motor |
            WidgetType::Pump
        )
    }

    pub fn is_container(&self) -> bool {
        matches!(
            self.widget_type,
            WidgetType::Group | WidgetType::Table | WidgetType::AlarmList
        )
    }
}

pub struct WidgetBuilder {
    widget: WidgetInstance,
}

impl WidgetBuilder {
    pub fn new(widget_type: WidgetType) -> Self {
        Self {
            widget: WidgetInstance::new(widget_type),
        }
    }

    pub fn position(mut self, x: f32, y: f32) -> Self {
        self.widget.x = x;
        self.widget.y = y;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.widget.width = width;
        self.widget.height = height;
        self
    }

    pub fn text(mut self, text: &str) -> Self {
        self.widget.properties.insert("text".to_string(), serde_json::Value::String(text.to_string()));
        self
    }

    pub fn fill_color(mut self, color: &str) -> Self {
        self.widget.properties.insert("fillColor".to_string(), serde_json::Value::String(color.to_string()));
        self
    }

    pub fn stroke_color(mut self, color: &str) -> Self {
        self.widget.properties.insert("strokeColor".to_string(), serde_json::Value::String(color.to_string()));
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.widget.properties.insert("fontSize".to_string(), serde_json::Value::from(size));
        self
    }

    pub fn bind(mut self, property: &str, tag_id: &str) -> Self {
        self.widget.bindings.push(TagBinding {
            property: property.to_string(),
            tag_id: tag_id.to_string(),
            binding_type: BindingType::Direct,
            transform: None,
            write_back: false,
        });
        self
    }

    pub fn on_click(mut self, action: EventAction) -> Self {
        self.widget.events.push(WidgetEvent {
            event_type: "click".to_string(),
            action,
        });
        self
    }

    pub fn build(self) -> WidgetInstance {
        self.widget
    }
}

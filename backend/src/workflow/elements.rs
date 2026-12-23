use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::error::AppError;
use crate::models::integration::{ElementPort, IntegrationElement, IntegrationType};
use crate::workflow::executor::{IfElseExecutor, LoopExecutor, NodeExecutor, TimerExecutor};

pub struct ElementRegistry {
    elements: HashMap<String, IntegrationElement>,
    executors: HashMap<String, Arc<dyn NodeExecutor>>,
}

fn port(id: &str, name: &str, description: &str, data_type: &str, required: bool) -> ElementPort {
    ElementPort {
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
        data_type: data_type.to_string(),
        required,
    }
}

fn flow_element(
    id: &str,
    name: &str,
    description: &str,
    icon_url: &str,
    inputs: Vec<ElementPort>,
    outputs: Vec<ElementPort>,
    config_schema: serde_json::Value,
) -> IntegrationElement {
    IntegrationElement {
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
        category: "Flow Control".to_string(),
        integration_type: IntegrationType::Custom,
        icon_url: icon_url.to_string(),
        inputs,
        outputs,
        config_schema,
    }
}

impl ElementRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            elements: HashMap::new(),
            executors: HashMap::new(),
        };
        registry.register_flow_control_elements();
        registry
    }

    fn register_flow_control_elements(&mut self) {
        let if_else = flow_element(
            "if-else",
            "If-Else",
            "Conditional branching based on input",
            "/icons/if-else.svg",
            vec![port(
                "input",
                "Input",
                "Input data to evaluate condition against",
                "any",
                true,
            )],
            vec![
                port(
                    "true",
                    "True",
                    "Executed when condition is true",
                    "any",
                    false,
                ),
                port(
                    "false",
                    "False",
                    "Executed when condition is false",
                    "any",
                    false,
                ),
            ],
            serde_json::json!({
                "type": "object",
                "required": ["condition"],
                "properties": {
                    "condition": {
                        "type": "string",
                        "title": "Condition",
                        "description": "One of: true, false, value, !value",
                        "enum": ["true", "false", "value", "!value"]
                    }
                }
            }),
        );

        let loop_element = flow_element(
            "loop",
            "Loop",
            "Iterate over a collection of items",
            "/icons/loop.svg",
            vec![port(
                "items",
                "Items",
                "Collection to iterate over",
                "array",
                true,
            )],
            vec![
                port(
                    "item",
                    "Item",
                    "Current item in the iteration",
                    "any",
                    false,
                ),
                port(
                    "completed",
                    "Completed",
                    "Executed when all items have been processed",
                    "array",
                    false,
                ),
            ],
            serde_json::json!({
                "type": "object",
                "properties": {
                    "parallel": {
                        "type": "boolean",
                        "title": "Parallel Execution",
                        "description": "Reserved for future parallel execution support",
                        "default": false
                    }
                }
            }),
        );

        let timer = flow_element(
            "timer",
            "Timer",
            "Delay execution or schedule recurring tasks",
            "/icons/timer.svg",
            vec![port(
                "trigger",
                "Trigger",
                "Input to start the timer",
                "any",
                false,
            )],
            vec![port(
                "output",
                "Output",
                "Triggered after the specified delay",
                "any",
                false,
            )],
            serde_json::json!({
                "type": "object",
                "required": ["delay_seconds"],
                "properties": {
                    "delay_seconds": {
                        "type": "integer",
                        "title": "Delay (seconds)",
                        "description": "Delay in seconds before triggering (max 3600)",
                        "minimum": 0,
                        "maximum": 3600,
                        "default": 5
                    },
                    "recurring": {
                        "type": "boolean",
                        "title": "Recurring",
                        "description": "Reserved for future recurring execution support",
                        "default": false
                    }
                }
            }),
        );

        self.elements.insert("if-else".to_string(), if_else);
        self.elements.insert("loop".to_string(), loop_element);
        self.elements.insert("timer".to_string(), timer);

        self.executors.insert(
            "if-else".to_string(),
            Arc::new(IfElseExecutor) as Arc<dyn NodeExecutor>,
        );
        self.executors.insert(
            "loop".to_string(),
            Arc::new(LoopExecutor) as Arc<dyn NodeExecutor>,
        );
        self.executors.insert(
            "timer".to_string(),
            Arc::new(TimerExecutor) as Arc<dyn NodeExecutor>,
        );
    }

    pub fn register_element(&mut self, element: IntegrationElement, executor: Arc<dyn NodeExecutor>) {
        let element_id = element.id.clone();
        self.elements.insert(element_id.clone(), element);
        self.executors.insert(element_id, executor);
    }

    pub fn get_element(&self, element_id: &str) -> Option<&IntegrationElement> {
        self.elements.get(element_id)
    }

    pub fn get_executor(&self, element_id: &str) -> Result<Arc<dyn NodeExecutor>, AppError> {
        self.executors
            .get(element_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("Executor not found for element: {element_id}")))
    }

    pub fn list_elements(&self) -> Vec<&IntegrationElement> {
        let mut elements: Vec<&IntegrationElement> = self.elements.values().collect();
        elements.sort_by(|a, b| {
            a.category
                .cmp(&b.category)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.id.cmp(&b.id))
        });
        elements
    }

    pub fn list_categories(&self) -> Vec<String> {
        let categories: HashSet<String> = self
            .elements
            .values()
            .map(|element| element.category.clone())
            .collect();
        let mut categories: Vec<String> = categories.into_iter().collect();
        categories.sort();
        categories
    }
}

impl Default for ElementRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_builtin_flow_control_elements() {
        let registry = ElementRegistry::new();
        let ids: Vec<&str> = registry
            .list_elements()
            .into_iter()
            .map(|element| element.id.as_str())
            .collect();
        assert_eq!(ids, vec!["if-else", "loop", "timer"]);
        assert_eq!(registry.list_categories(), vec!["Flow Control"]);
        assert!(registry.get_executor("if-else").is_ok());
        assert!(registry.get_executor("openai").is_err());
    }
}

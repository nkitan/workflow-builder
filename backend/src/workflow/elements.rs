use std::collections::HashMap;
use std::sync::Arc;

use crate::error::AppError;
use crate::models::integration::IntegrationElement;
use crate::workflow::executor::{IfElseExecutor, LoopExecutor, NodeExecutor, TimerExecutor};

pub struct ElementRegistry {
    elements: HashMap<String, IntegrationElement>,
    executors: HashMap<String, Arc<dyn NodeExecutor>>,
}

impl ElementRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            elements: HashMap::new(),
            executors: HashMap::new(),
        };
        
        // Register built-in flow control elements
        registry.register_flow_control_elements();
        
        registry
    }
    
    fn register_flow_control_elements(&mut self) {
        // Register if-else element
        let if_else = IntegrationElement {
            id: "if-else".to_string(),
            name: "If-Else".to_string(),
            description: "Conditional branching based on input".to_string(),
            category: "Flow Control".to_string(),
            integration_type: crate::models::integration::IntegrationType::Custom,
            icon_url: "/icons/if-else.svg".to_string(),
            inputs: vec![
                crate::models::integration::ElementPort {
                    id: "input".to_string(),
                    name: "Input".to_string(),
                    description: "Input data to evaluate condition against".to_string(),
                    data_type: "any".to_string(),
                    required: true,
                },
            ],
            outputs: vec![
                crate::models::integration::ElementPort {
                    id: "true".to_string(),
                    name: "True".to_string(),
                    description: "Executed when condition is true".to_string(),
                    data_type: "any".to_string(),
                    required: false,
                },
                crate::models::integration::ElementPort {
                    id: "false".to_string(),
                    name: "False".to_string(),
                    description: "Executed when condition is false".to_string(),
                    data_type: "any".to_string(),
                    required: false,
                },
            ],
            config_schema: serde_json::json!({
                "type": "object",
                "required": ["condition"],
                "properties": {
                    "condition": {
                        "type": "string",
                        "title": "Condition",
                        "description": "JavaScript expression to evaluate"
                    }
                }
            }),
        };
        
        // Register loop element
        let loop_element = IntegrationElement {
            id: "loop".to_string(),
            name: "Loop".to_string(),
            description: "Iterate over a collection of items".to_string(),
            category: "Flow Control".to_string(),
            integration_type: crate::models::integration::IntegrationType::Custom,
            icon_url: "/icons/loop.svg".to_string(),
            inputs: vec![
                crate::models::integration::ElementPort {
                    id: "items".to_string(),
                    name: "Items".to_string(),
                    description: "Collection to iterate over".to_string(),
                    data_type: "array".to_string(),
                    required: true,
                },
            ],
            outputs: vec![
                crate::models::integration::ElementPort {
                    id: "item".to_string(),
                    name: "Item".to_string(),
                    description: "Current item in the iteration".to_string(),
                    data_type: "any".to_string(),
                    required: false,
                },
                crate::models::integration::ElementPort {
                    id: "completed".to_string(),
                    name: "Completed".to_string(),
                    description: "Executed when all items have been processed".to_string(),
                    data_type: "array".to_string(),
                    required: false,
                },
            ],
            config_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "parallel": {
                        "type": "boolean",
                        "title": "Parallel Execution",
                        "description": "Process items in parallel",
                        "default": false
                    }
                }
            }),
        };
        
        // Register timer element
        let timer = IntegrationElement {
            id: "timer".to_string(),
            name: "Timer".to_string(),
            description: "Delay execution or schedule recurring tasks".to_string(),
            category: "Flow Control".to_string(),
            integration_type: crate::models::integration::IntegrationType::Custom,
            icon_url: "/icons/timer.svg".to_string(),
            inputs: vec![
                crate::models::integration::ElementPort {
                    id: "trigger".to_string(),
                    name: "Trigger".to_string(),
                    description: "Input to start the timer".to_string(),
                    data_type: "any".to_string(),
                    required: false,
                },
            ],
            outputs: vec![
                crate::models::integration::ElementPort {
                    id: "output".to_string(),
                    name: "Output".to_string(),
                    description: "Triggered after the specified delay".to_string(),
                    data_type: "any".to_string(),
                    required: false,
                },
            ],
            config_schema: serde_json::json!({
                "type": "object",
                "required": ["delay_seconds"],
                "properties": {
                    "delay_seconds": {
                        "type": "integer",
                        "title": "Delay (seconds)",
                        "description": "Delay in seconds before triggering",
                        "minimum": 0,
                        "default": 5
                    },
                    "recurring": {
                        "type": "boolean",
                        "title": "Recurring",
                        "description": "Whether to trigger repeatedly",
                        "default": false
                    }
                }
            }),
        };
        
        // Add elements to registry
        self.elements.insert("if-else".to_string(), if_else);
        self.elements.insert("loop".to_string(), loop_element);
        self.elements.insert("timer".to_string(), timer);
        
        // Register executors
        self.executors.insert("if-else".to_string(), Arc::new(IfElseExecutor) as Arc<dyn NodeExecutor>);
        self.executors.insert("loop".to_string(), Arc::new(LoopExecutor) as Arc<dyn NodeExecutor>);
        self.executors.insert("timer".to_string(), Arc::new(TimerExecutor) as Arc<dyn NodeExecutor>);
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
            .ok_or_else(|| AppError::NotFound(format!("Executor not found for element: {}", element_id)))
    }
    
    pub fn list_elements(&self) -> Vec<&IntegrationElement> {
        self.elements.values().collect()
    }
    
    pub fn list_categories(&self) -> Vec<String> {
        self.elements
            .values()
            .map(|e| e.category.clone())
            .collect::<std::collections::HashSet<String>>()
            .into_iter()
            .collect()
    }
}
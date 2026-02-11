use crate::models::Command;
use std::collections::{HashMap, VecDeque};

pub struct CommandQueue {
    device_id: String,
    queue: VecDeque<Command>,
    current_command: Option<Command>,
    is_processing: bool,
}

impl CommandQueue {
    pub fn new(device_id: String) -> Self {
        Self {
            device_id,
            queue: VecDeque::new(),
            current_command: None,
            is_processing: false,
        }
    }

    pub fn enqueue(&mut self, command: Command) {
        // Insert command based on priority (0 = highest, 255 = lowest)
        let priority = command.priority;
        
        // Find position to insert based on priority
        let position = self
            .queue
            .iter()
            .position(|c| c.priority > priority)
            .unwrap_or(self.queue.len());
        
        self.queue.insert(position, command);
    }

    pub fn dequeue(&mut self) -> Option<Command> {
        self.queue.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn set_processing(&mut self, processing: bool) {
        self.is_processing = processing;
    }

    pub fn is_processing(&self) -> bool {
        self.is_processing
    }

    pub fn set_current_command(&mut self, command: Option<Command>) {
        self.current_command = command;
    }

    pub fn get_current_command(&self) -> Option<&Command> {
        self.current_command.as_ref()
    }
}

pub struct QueueManager {
    queues: HashMap<String, CommandQueue>,
}

impl QueueManager {
    pub fn new() -> Self {
        Self {
            queues: HashMap::new(),
        }
    }

    pub fn get_or_create_queue(&mut self, device_id: &str) -> &mut CommandQueue {
        self.queues
            .entry(device_id.to_string())
            .or_insert_with(|| CommandQueue::new(device_id.to_string()))
    }

    pub fn get_queue(&self, device_id: &str) -> Option<&CommandQueue> {
        self.queues.get(device_id)
    }

    pub fn enqueue_command(&mut self, device_id: &str, command: Command) {
        let queue = self.get_or_create_queue(device_id);
        queue.enqueue(command);
    }

    pub fn dequeue_command(&mut self, device_id: &str) -> Option<Command> {
        self.queues.get_mut(device_id).and_then(|q| q.dequeue())
    }

    pub fn is_queue_processing(&self, device_id: &str) -> bool {
        self.queues
            .get(device_id)
            .map(|q| q.is_processing())
            .unwrap_or(false)
    }

    pub fn set_queue_processing(&mut self, device_id: &str, processing: bool) {
        if let Some(queue) = self.queues.get_mut(device_id) {
            queue.set_processing(processing);
        }
    }

    pub fn queue_len(&self, device_id: &str) -> usize {
        self.queues.get(device_id).map(|q| q.len()).unwrap_or(0)
    }

    pub fn queue_current_command_id(&self, device_id: &str) -> Option<String> {
        self.queues
            .get(device_id)
            .and_then(|q| q.get_current_command().map(|c| c.id.clone()))
    }

    pub fn set_current_command(&mut self, device_id: &str, command: Option<Command>) {
        let queue = self.get_or_create_queue(device_id);
        queue.set_current_command(command);
    }
}

impl Default for QueueManager {
    fn default() -> Self {
        Self::new()
    }
}

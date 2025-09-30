#[ink::contract]
mod todo_list {
    use ink::prelude::vec::Vec;
    use ink::storage::Mapping;

    #[ink(storage)]
    pub struct TodoList {
        tasks: Mapping<u32, Task>,
        next_id: u32,
    }

    #[derive(scale::Encode, scale::Decode, Clone, Default)]
    #[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
    pub struct Task {
        description: String,
        completed: bool,
    }

    impl TodoList {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                tasks: Mapping::default(),
                next_id: 0,
            }
        }

        #[ink(message)]
        pub fn add_task(&mut self, description: String) {
            let task = Task {
                description,
                completed: false,
            };
            self.tasks.insert(self.next_id, &task);
            self.next_id = self.next_id.saturating_add(1);
        }

        #[ink(message)]
        pub fn mark_completed(&mut self, task_id: u32) -> bool {
            if let Some(mut task) = self.tasks.get(task_id) {
                task.completed = true;
                self.tasks.insert(task_id, &task);
                true
            } else {
                false
            }
        }

        #[ink(message)]
        pub fn remove_task(&mut self, task_id: u32) -> bool {
            if self.tasks.contains(task_id) {
                self.tasks.remove(task_id);
                true
            } else {
                false
            }
        }

        #[ink(message)]
        pub fn get_task(&self, task_id: u32) -> Option<Task> {
            self.tasks.get(task_id)
        }

        #[ink(message)]
        pub fn get_all_tasks(&self) -> Vec<(u32, Task)> {
            let mut tasks = Vec::new();
            for id in 0..self.next_id {
                if let Some(task) = self.tasks.get(id) {
                    tasks.push((id, task));
                }
            }
            tasks
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[ink::test]
        fn test_add_task() {
            let mut todo = TodoList::new();
            todo.add_task("Write tests".to_string());
            assert_eq!(todo.get_task(0).unwrap().description, "Write tests");
        }

        #[ink::test]
        fn test_mark_completed() {
            let mut todo = TodoList::new();
            todo.add_task("Write tests".to_string());
            assert!(todo.mark_completed(0));
            assert!(todo.get_task(0).unwrap().completed);
        }

        #[ink::test]
        fn test_remove_task() {
            let mut todo = TodoList::new();
            todo.add_task("Write tests".to_string());
            assert!(todo.remove_task(0));
            assert!(todo.get_task(0).is_none());
        }
    }
}

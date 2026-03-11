use std::sync::{Arc, Mutex};
use chrono::Local;

use crate::core::{Module, ServiceContainer};

/// Сервис логирования — записывает сообщения с временной меткой.
/// Другие модули получают этот сервис из DI-контейнера и пишут в него.
#[derive(Clone)]
pub struct LogService {
    /// Все записи лога хранятся здесь.
    entries: Arc<Mutex<Vec<String>>>,
}

impl LogService {
    pub fn new() -> Self {
        Self {
            entries: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Записывает сообщение в журнал с текущим временем.
    pub fn log(&self, level: &str, source: &str, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let entry = format!("[{}] [{}] [{}] {}", timestamp, level, source, message);
        println!("    LOG: {}", entry);
        self.entries.lock().unwrap().push(entry);
    }

    /// Возвращает все записи лога.
    pub fn get_entries(&self) -> Vec<String> {
        self.entries.lock().unwrap().clone()
    }

    /// Возвращает количество записей.
    pub fn count(&self) -> usize {
        self.entries.lock().unwrap().len()
    }
}

/// Модуль логирования — базовый модуль, от которого зависят все остальные.
/// Не имеет собственных зависимостей.
pub struct LoggingModule;

impl Module for LoggingModule {
    fn name(&self) -> &str {
        "logging"
    }

    fn dependencies(&self) -> Vec<&str> {
        vec![] // Нет зависимостей — запускается первым
    }

    fn register_services(&self, container: &mut ServiceContainer) {
        // Регистрируем LogService как singleton — один экземпляр на всё приложение.
        container.register_singleton(LogService::new());
    }

    fn init(&self, container: &ServiceContainer) {
        // Получаем свой же сервис из контейнера и пишем первое сообщение.
        let log = container
            .get_singleton::<LogService>()
            .expect("LogService должен быть зарегистрирован");
        log.log("INFO", "logging", "Система логирования космической станции запущена");
    }
}

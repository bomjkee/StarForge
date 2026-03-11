use std::sync::{Arc, Mutex};

use crate::core::{Module, ServiceContainer};
use crate::modules::logging::LogService;

/// Показание датчика космической станции.
#[derive(Debug, Clone)]
pub struct SensorReading {
    pub sensor_name: String,
    pub value: f64,
    pub unit: String,
    pub timestamp: String,
}

/// Сервис базы данных — хранилище показаний датчиков в памяти.
#[derive(Clone)]
pub struct DatabaseService {
    readings: Arc<Mutex<Vec<SensorReading>>>,
}

impl DatabaseService {
    pub fn new() -> Self {
        Self {
            readings: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Добавляет показание датчика в базу.
    pub fn insert(&self, reading: SensorReading) {
        self.readings.lock().unwrap().push(reading);
    }

    /// Возвращает все показания.
    pub fn get_all(&self) -> Vec<SensorReading> {
        self.readings.lock().unwrap().clone()
    }

    /// Возвращает показания конкретного датчика.
    pub fn get_by_sensor(&self, sensor_name: &str) -> Vec<SensorReading> {
        self.readings
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.sensor_name == sensor_name)
            .cloned()
            .collect()
    }

    /// Возвращает количество записей.
    pub fn count(&self) -> usize {
        self.readings.lock().unwrap().len()
    }
}

/// Модуль базы данных — хранит показания датчиков станции.
/// Зависит от модуля логирования.
pub struct DatabaseModule;

impl Module for DatabaseModule {
    fn name(&self) -> &str {
        "database"
    }

    fn dependencies(&self) -> Vec<&str> {
        vec!["logging"] // Нужен логгер для записи событий
    }

    fn register_services(&self, container: &mut ServiceContainer) {
        container.register_singleton(DatabaseService::new());
    }

    fn init(&self, container: &ServiceContainer) {
        let log = container
            .get_singleton::<LogService>()
            .expect("LogService должен быть в контейнере (зависимость от logging)");
        let db = container
            .get_singleton::<DatabaseService>()
            .expect("DatabaseService должен быть зарегистрирован");

        log.log("INFO", "database", "База данных телеметрии инициализирована");

        // Загружаем демонстрационные данные — показания датчиков станции.
        let demo_data = vec![
            SensorReading {
                sensor_name: "temperature_cabin".into(),
                value: 22.5,
                unit: "C".into(),
                timestamp: "2026-03-11T10:00:00".into(),
            },
            SensorReading {
                sensor_name: "pressure_cabin".into(),
                value: 101.3,
                unit: "kPa".into(),
                timestamp: "2026-03-11T10:00:00".into(),
            },
            SensorReading {
                sensor_name: "oxygen_level".into(),
                value: 20.9,
                unit: "%".into(),
                timestamp: "2026-03-11T10:00:00".into(),
            },
            SensorReading {
                sensor_name: "radiation".into(),
                value: 0.15,
                unit: "mSv/h".into(),
                timestamp: "2026-03-11T10:01:00".into(),
            },
            SensorReading {
                sensor_name: "temperature_cabin".into(),
                value: 23.1,
                unit: "C".into(),
                timestamp: "2026-03-11T10:01:00".into(),
            },
            SensorReading {
                sensor_name: "temperature_cabin".into(),
                value: -5.0, // аномальное значение!
                unit: "C".into(),
                timestamp: "2026-03-11T10:02:00".into(),
            },
            SensorReading {
                sensor_name: "pressure_cabin".into(),
                value: 150.0, // аномальное значение!
                unit: "kPa".into(),
                timestamp: "2026-03-11T10:02:00".into(),
            },
        ];

        for reading in demo_data {
            db.insert(reading);
        }

        log.log(
            "INFO",
            "database",
            &format!("Загружено {} показаний датчиков", db.count()),
        );
    }
}

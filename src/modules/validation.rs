use std::sync::{Arc, Mutex};

use crate::core::{Module, ServiceContainer};
use crate::modules::database::DatabaseService;
use crate::modules::logging::LogService;

/// Результат проверки одного показания.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub sensor_name: String,
    pub value: f64,
    pub is_valid: bool,
    pub message: String,
}

/// Правило валидации — диапазон допустимых значений для датчика.
#[derive(Debug, Clone)]
pub struct ValidationRule {
    pub sensor_name: String,
    pub min_value: f64,
    pub max_value: f64,
    pub description: String,
}

/// Сервис валидации — проверяет показания датчиков по правилам.
///
/// которые проверяют данные по заданным ограничениям.
#[derive(Clone)]
pub struct ValidationService {
    rules: Arc<Mutex<Vec<ValidationRule>>>,
    results: Arc<Mutex<Vec<ValidationResult>>>,
}

impl ValidationService {
    pub fn new() -> Self {
        Self {
            rules: Arc::new(Mutex::new(Vec::new())),
            results: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Добавляет правило проверки для датчика.
    pub fn add_rule(&self, rule: ValidationRule) {
        self.rules.lock().unwrap().push(rule);
    }

    /// Проверяет значение датчика по всем правилам.
    pub fn validate(&self, sensor_name: &str, value: f64) -> ValidationResult {
        let rules = self.rules.lock().unwrap();
        let rule = rules.iter().find(|r| r.sensor_name == sensor_name);

        let result = match rule {
            Some(rule) => {
                if value < rule.min_value || value > rule.max_value {
                    ValidationResult {
                        sensor_name: sensor_name.to_string(),
                        value,
                        is_valid: false,
                        message: format!(
                            "АНОМАЛИЯ: {} = {:.1} выходит за пределы [{:.1}, {:.1}] ({})",
                            sensor_name, value, rule.min_value, rule.max_value, rule.description
                        ),
                    }
                } else {
                    ValidationResult {
                        sensor_name: sensor_name.to_string(),
                        value,
                        is_valid: true,
                        message: format!("{} = {:.1} — в норме", sensor_name, value),
                    }
                }
            }
            None => ValidationResult {
                sensor_name: sensor_name.to_string(),
                value,
                is_valid: true,
                message: format!(
                    "{} = {:.1} — правило не задано, пропускаем",
                    sensor_name, value
                ),
            },
        };

        self.results.lock().unwrap().push(result.clone());
        result
    }

    /// Возвращает все результаты проверок.
    pub fn get_results(&self) -> Vec<ValidationResult> {
        self.results.lock().unwrap().clone()
    }

    /// Возвращает только аномальные результаты.
    pub fn get_anomalies(&self) -> Vec<ValidationResult> {
        self.results
            .lock()
            .unwrap()
            .iter()
            .filter(|r| !r.is_valid)
            .cloned()
            .collect()
    }
}

/// Модуль валидации — добавляет правила проверки данных и проверяет показания.
/// Зависит от модулей логирования и базы данных.
pub struct ValidationModule;

impl Module for ValidationModule {
    fn name(&self) -> &str {
        "validation"
    }

    fn dependencies(&self) -> Vec<&str> {
        vec!["logging", "database"]
    }

    fn register_services(&self, container: &mut ServiceContainer) {
        container.register_singleton(ValidationService::new());
    }

    fn init(&self, container: &ServiceContainer) {
        let log = container
            .get_singleton::<LogService>()
            .expect("LogService нужен для валидации");
        let db = container
            .get_singleton::<DatabaseService>()
            .expect("DatabaseService нужен для валидации");
        let validator = container
            .get_singleton::<ValidationService>()
            .expect("ValidationService должен быть зарегистрирован");

        log.log("INFO", "validation", "Настройка правил проверки данных...");

        // Добавляем правила для каждого типа датчика.
        validator.add_rule(ValidationRule {
            sensor_name: "temperature_cabin".into(),
            min_value: 18.0,
            max_value: 28.0,
            description: "Температура каюты должна быть 18-28 C".into(),
        });
        validator.add_rule(ValidationRule {
            sensor_name: "pressure_cabin".into(),
            min_value: 95.0,
            max_value: 105.0,
            description: "Давление в каюте должно быть 95-105 кПа".into(),
        });
        validator.add_rule(ValidationRule {
            sensor_name: "oxygen_level".into(),
            min_value: 19.5,
            max_value: 23.5,
            description: "Уровень кислорода должен быть 19.5-23.5%".into(),
        });
        validator.add_rule(ValidationRule {
            sensor_name: "radiation".into(),
            min_value: 0.0,
            max_value: 0.5,
            description: "Радиация не должна превышать 0.5 мЗв/ч".into(),
        });

        log.log("INFO", "validation", "Проверка показаний датчиков...");

        // Проверяем все показания из базы данных.
        let readings = db.get_all();
        let mut anomaly_count = 0;
        for reading in &readings {
            let result = validator.validate(&reading.sensor_name, reading.value);
            if !result.is_valid {
                log.log("WARN", "validation", &result.message);
                anomaly_count += 1;
            }
        }

        log.log(
            "INFO",
            "validation",
            &format!(
                "Проверка завершена: {} показаний, {} аномалий",
                readings.len(),
                anomaly_count
            ),
        );
    }
}

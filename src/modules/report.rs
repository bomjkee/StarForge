use std::sync::{Arc, Mutex};

use crate::core::{Module, ServiceContainer};
use crate::modules::database::DatabaseService;
use crate::modules::logging::LogService;
use crate::modules::validation::ValidationService;

/// Сгенерированный отчёт о состоянии станции.
#[derive(Debug, Clone)]
pub struct StationReport {
    pub title: String,
    pub sections: Vec<ReportSection>,
}

/// Раздел отчёта.
#[derive(Debug, Clone)]
pub struct ReportSection {
    pub heading: String,
    pub content: String,
}

/// Сервис формирования отчётов о состоянии космической станции.
///
/// и формирует итоговый текстовый/HTML отчёт.
#[derive(Clone)]
pub struct ReportService {
    reports: Arc<Mutex<Vec<StationReport>>>,
}

impl ReportService {
    pub fn new() -> Self {
        Self {
            reports: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Формирует отчёт на основе данных из базы и результатов валидации.
    pub fn generate(
        &self,
        db: &DatabaseService,
        validator: &ValidationService,
    ) -> StationReport {
        let readings = db.get_all();
        let anomalies = validator.get_anomalies();

        let mut sections = Vec::new();

        // Раздел 1: Общая статистика.
        let stats_content = format!(
            "Всего показаний датчиков: {}\nКоличество аномалий: {}\nСтатус станции: {}",
            readings.len(),
            anomalies.len(),
            if anomalies.is_empty() {
                "ВСЕ СИСТЕМЫ В НОРМЕ"
            } else {
                "ОБНАРУЖЕНЫ АНОМАЛИИ"
            }
        );
        sections.push(ReportSection {
            heading: "Общая статистика".into(),
            content: stats_content,
        });

        // Раздел 2: Средние значения по датчикам.
        let mut sensor_stats: std::collections::HashMap<String, (f64, usize)> =
            std::collections::HashMap::new();
        for reading in &readings {
            let entry = sensor_stats
                .entry(reading.sensor_name.clone())
                .or_insert((0.0, 0));
            entry.0 += reading.value;
            entry.1 += 1;
        }
        let mut avg_lines: Vec<String> = sensor_stats
            .iter()
            .map(|(name, (sum, count))| {
                format!("  {} : среднее = {:.2}", name, sum / *count as f64)
            })
            .collect();
        avg_lines.sort();
        sections.push(ReportSection {
            heading: "Средние значения датчиков".into(),
            content: avg_lines.join("\n"),
        });

        // Раздел 3: Список аномалий.
        if !anomalies.is_empty() {
            let anomaly_lines: Vec<String> = anomalies
                .iter()
                .map(|a| format!("  [!] {}", a.message))
                .collect();
            sections.push(ReportSection {
                heading: "Обнаруженные аномалии".into(),
                content: anomaly_lines.join("\n"),
            });
        }

        let report = StationReport {
            title: "Отчёт о состоянии космической станции".into(),
            sections,
        };

        self.reports.lock().unwrap().push(report.clone());
        report
    }

    /// Возвращает все сгенерированные отчёты.
    pub fn get_reports(&self) -> Vec<StationReport> {
        self.reports.lock().unwrap().clone()
    }

    /// Форматирует отчёт в текстовый вид.
    pub fn format_text(report: &StationReport) -> String {
        let mut output = String::new();
        let separator = "=".repeat(50);
        output.push_str(&separator);
        output.push('\n');
        output.push_str(&format!("  {}\n", report.title));
        output.push_str(&separator);
        output.push('\n');

        for section in &report.sections {
            output.push_str(&format!("\n--- {} ---\n", section.heading));
            output.push_str(&section.content);
            output.push('\n');
        }

        output.push_str(&separator);
        output
    }
}

/// Модуль отчётов — формирует отчёт о состоянии станции.
/// Зависит от базы данных, логирования и валидации.
pub struct ReportModule;

impl Module for ReportModule {
    fn name(&self) -> &str {
        "report"
    }

    fn dependencies(&self) -> Vec<&str> {
        vec!["logging", "database", "validation"]
    }

    fn register_services(&self, container: &mut ServiceContainer) {
        container.register_singleton(ReportService::new());
    }

    fn init(&self, container: &ServiceContainer) {
        let log = container
            .get_singleton::<LogService>()
            .expect("LogService нужен для отчётов");
        let db = container
            .get_singleton::<DatabaseService>()
            .expect("DatabaseService нужен для отчётов");
        let validator = container
            .get_singleton::<ValidationService>()
            .expect("ValidationService нужен для отчётов");
        let report_svc = container
            .get_singleton::<ReportService>()
            .expect("ReportService должен быть зарегистрирован");

        log.log("INFO", "report", "Формирование отчёта о состоянии станции...");

        let report = report_svc.generate(&db, &validator);
        let text = ReportService::format_text(&report);
        println!("{}", text);

        log.log("INFO", "report", "Отчёт сформирован успешно");
    }
}

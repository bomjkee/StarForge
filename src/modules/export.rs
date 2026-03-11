use std::fs;

use crate::core::{Module, ServiceContainer};
use crate::modules::database::DatabaseService;
use crate::modules::logging::LogService;
use crate::modules::report::ReportService;

/// Модуль экспорта — выгружает данные и отчёты в файлы.
/// Зависит от базы данных, отчётов и логирования.
///
/// Это самый «тяжёлый» модуль по зависимостям — запускается последним.
pub struct ExportModule;

impl Module for ExportModule {
    fn name(&self) -> &str {
        "export"
    }

    fn dependencies(&self) -> Vec<&str> {
        vec!["logging", "database", "report"]
    }

    fn register_services(&self, container: &mut ServiceContainer) {
        // Регистрируем transient-фабрику для демонстрации двух времён жизни.
        // Каждый вызов resolve_transient создаёт НОВЫЙ ExportConfig.
        container.register_transient(|| ExportConfig {
            output_dir: "output".to_string(),
            format: "csv".to_string(),
        });
    }

    fn init(&self, container: &ServiceContainer) {
        let log = container
            .get_singleton::<LogService>()
            .expect("LogService нужен для экспорта");
        let db = container
            .get_singleton::<DatabaseService>()
            .expect("DatabaseService нужен для экспорта");
        let report_svc = container
            .get_singleton::<ReportService>()
            .expect("ReportService нужен для экспорта");

        // Демонстрация transient: каждый вызов создаёт новый объект.
        let config1 = container
            .resolve_transient::<ExportConfig>()
            .expect("ExportConfig фабрика должна быть зарегистрирована");
        let config2 = container
            .resolve_transient::<ExportConfig>()
            .expect("ExportConfig фабрика должна быть зарегистрирована");

        log.log(
            "INFO",
            "export",
            &format!(
                "Transient демо: config1 dir='{}', config2 dir='{}' (два разных экземпляра)",
                config1.output_dir, config2.output_dir
            ),
        );

        // Создаём папку для выходных файлов.
        let output_dir = &config1.output_dir;
        fs::create_dir_all(output_dir).ok();

        // Экспорт данных в CSV.
        log.log("INFO", "export", "Экспорт показаний датчиков в CSV...");
        let readings = db.get_all();
        let mut csv = String::from("sensor_name,value,unit,timestamp\n");
        for reading in &readings {
            csv.push_str(&format!(
                "{},{},{},{}\n",
                reading.sensor_name, reading.value, reading.unit, reading.timestamp
            ));
        }
        let csv_path = format!("{}/telemetry.csv", output_dir);
        fs::write(&csv_path, &csv).expect("Не удалось записать CSV файл");
        log.log(
            "INFO",
            "export",
            &format!("CSV записан: {} ({} записей)", csv_path, readings.len()),
        );

        // Экспорт отчёта в текстовый файл.
        log.log("INFO", "export", "Экспорт отчёта в текстовый файл...");
        let reports = report_svc.get_reports();
        if let Some(report) = reports.first() {
            let text = ReportService::format_text(report);
            let report_path = format!("{}/report.txt", output_dir);
            fs::write(&report_path, &text).expect("Не удалось записать отчёт");
            log.log(
                "INFO",
                "export",
                &format!("Отчёт записан: {}", report_path),
            );
        }

        log.log("INFO", "export", "Экспорт данных завершён успешно");
    }
}

/// Конфигурация экспорта — регистрируется как transient (временный).
/// Каждый запрос к контейнеру создаёт НОВЫЙ экземпляр.
pub struct ExportConfig {
    pub output_dir: String,
    pub format: String,
}

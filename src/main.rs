mod core;
mod modules;

use crate::core::Application;
use crate::modules::database::DatabaseModule;
use crate::modules::export::ExportModule;
use crate::modules::logging::LoggingModule;
use crate::modules::report::ReportModule;
use crate::modules::validation::ValidationModule;

fn main() {
    println!("========================================");
    println!("  Система мониторинга космической станции");
    println!("  Модульный фреймворк v0.1.0");
    println!("========================================\n");

    // 1. Создаём приложение.
    let mut app = Application::new();

    // 2. Регистрируем все доступные модули.
    //    Ядро не знает, что делают модули — только их имена и зависимости.
    app.register_module(Box::new(LoggingModule));
    app.register_module(Box::new(DatabaseModule));
    app.register_module(Box::new(ValidationModule));
    app.register_module(Box::new(ReportModule));
    app.register_module(Box::new(ExportModule));

    // 3. Загружаем конфигурацию — какие модули запускать.
    let config = match Application::load_config("modules.toml") {
        Ok(config) => config,
        Err(e) => {
            eprintln!("ОШИБКА КОНФИГУРАЦИИ: {}", e);
            eprintln!("Убедитесь, что файл modules.toml существует и корректен.");
            std::process::exit(1);
        }
    };

    println!("Загружена конфигурация: модули = {:?}\n", config.modules);

    // 4. Запускаем приложение — ядро само разберётся с порядком.
    if let Err(e) = app.run(&config.modules) {
        eprintln!("\nОШИБКА ЗАПУСКА: {}", e);
        std::process::exit(1);
    }

    // 5. Показываем журнал запуска.
    println!("\n=== Журнал запуска ===");
    for entry in &app.startup_log {
        println!("  {}", entry);
    }

    // 6. Показываем журнал контейнера (DI).
    println!("\n=== Журнал DI-контейнера ===");
    for entry in app.container.get_log() {
        println!("  {}", entry);
    }
}

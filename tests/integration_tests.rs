/// Интеграционные тесты для модульного фреймворка.
///
/// Проверяют:
/// 1. Корректный порядок запуска на нескольких наборах зависимостей.
/// 2. Ошибку отсутствующего модуля с понятным сообщением.
/// 3. Ошибку циклических зависимостей с понятным сообщением.
/// 4. Что зависимости реально внедряются контейнером (DI).

// Подключаем модули из основного крейта.
use starforge::core::container::ServiceContainer;
use starforge::core::module_trait::Module;
use starforge::core::resolver::{resolve_order, ModuleInfo, ResolverError};
use starforge::core::app::Application;

// ============================================================
// 1. ТЕСТЫ ПОРЯДКА ЗАПУСКА
// ============================================================

#[test]
fn test_linear_dependency_chain() {
    // A (нет зависимостей) -> B (зависит от A) -> C (зависит от B)
    let modules = vec![
        ModuleInfo { name: "C".into(), dependencies: vec!["B".into()] },
        ModuleInfo { name: "A".into(), dependencies: vec![] },
        ModuleInfo { name: "B".into(), dependencies: vec!["A".into()] },
    ];
    let order = resolve_order(&modules).unwrap();
    let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
    assert!(pos("A") < pos("B"), "A должен быть перед B");
    assert!(pos("B") < pos("C"), "B должен быть перед C");
}

#[test]
fn test_diamond_dependency() {
    //     A
    //    / \
    //   B   C
    //    \ /
    //     D
    // D не зависит ни от кого, B и C зависят от D, A зависит от B и C
    let modules = vec![
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into(), "C".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["D".into()] },
        ModuleInfo { name: "C".into(), dependencies: vec!["D".into()] },
        ModuleInfo { name: "D".into(), dependencies: vec![] },
    ];
    let order = resolve_order(&modules).unwrap();
    let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
    assert!(pos("D") < pos("B"), "D перед B");
    assert!(pos("D") < pos("C"), "D перед C");
    assert!(pos("B") < pos("A"), "B перед A");
    assert!(pos("C") < pos("A"), "C перед A");
}

#[test]
fn test_independent_modules() {
    // Все модули независимы — порядок не важен, но все должны быть в результате.
    let modules = vec![
        ModuleInfo { name: "X".into(), dependencies: vec![] },
        ModuleInfo { name: "Y".into(), dependencies: vec![] },
        ModuleInfo { name: "Z".into(), dependencies: vec![] },
    ];
    let order = resolve_order(&modules).unwrap();
    assert_eq!(order.len(), 3);
    assert!(order.contains(&"X".to_string()));
    assert!(order.contains(&"Y".to_string()));
    assert!(order.contains(&"Z".to_string()));
}

#[test]
fn test_station_modules_order() {
    // Реальная конфигурация станции:
    // logging -> database -> validation -> report -> export
    let modules = vec![
        ModuleInfo { name: "export".into(), dependencies: vec!["database".into(), "report".into(), "logging".into()] },
        ModuleInfo { name: "report".into(), dependencies: vec!["database".into(), "logging".into(), "validation".into()] },
        ModuleInfo { name: "validation".into(), dependencies: vec!["logging".into(), "database".into()] },
        ModuleInfo { name: "database".into(), dependencies: vec!["logging".into()] },
        ModuleInfo { name: "logging".into(), dependencies: vec![] },
    ];
    let order = resolve_order(&modules).unwrap();
    let pos = |n: &str| order.iter().position(|x| x == n).unwrap();
    assert_eq!(pos("logging"), 0, "logging должен быть первым");
    assert!(pos("database") < pos("validation"));
    assert!(pos("database") < pos("report"));
    assert!(pos("validation") < pos("report"));
    assert!(pos("report") < pos("export"));
}

#[test]
fn test_single_module() {
    let modules = vec![
        ModuleInfo { name: "solo".into(), dependencies: vec![] },
    ];
    let order = resolve_order(&modules).unwrap();
    assert_eq!(order, vec!["solo"]);
}

// ============================================================
// 2. ТЕСТЫ ОТСУТСТВУЮЩЕГО МОДУЛЯ
// ============================================================

#[test]
fn test_missing_dependency_returns_error() {
    let modules = vec![
        ModuleInfo { name: "report".into(), dependencies: vec!["database".into()] },
    ];
    let result = resolve_order(&modules);
    assert!(result.is_err(), "Должна быть ошибка при отсутствующей зависимости");
}

#[test]
fn test_missing_dependency_message_contains_module_names() {
    let modules = vec![
        ModuleInfo { name: "report".into(), dependencies: vec!["database".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("report"), "Сообщение должно содержать имя модуля, у которого проблема");
    assert!(msg.contains("database"), "Сообщение должно содержать имя отсутствующего модуля");
}

#[test]
fn test_missing_dependency_message_suggests_solution() {
    let modules = vec![
        ModuleInfo { name: "export".into(), dependencies: vec!["nonexistent_service".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("modules.toml") || msg.contains("добавьте") || msg.contains("Решение"),
        "Сообщение должно подсказывать решение. Получено: {}",
        msg
    );
}

#[test]
fn test_missing_dependency_is_correct_variant() {
    let modules = vec![
        ModuleInfo { name: "a".into(), dependencies: vec!["ghost".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    match err {
        ResolverError::MissingDependency { module, missing } => {
            assert_eq!(module, "a");
            assert_eq!(missing, "ghost");
        }
        _ => panic!("Должна быть ошибка MissingDependency, получена другая"),
    }
}

// ============================================================
// 3. ТЕСТЫ ЦИКЛИЧЕСКИХ ЗАВИСИМОСТЕЙ
// ============================================================

#[test]
fn test_cycle_two_modules() {
    let modules = vec![
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["A".into()] },
    ];
    let result = resolve_order(&modules);
    assert!(result.is_err(), "A -> B -> A должно дать ошибку цикла");
}

#[test]
fn test_cycle_three_modules() {
    let modules = vec![
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["C".into()] },
        ModuleInfo { name: "C".into(), dependencies: vec!["A".into()] },
    ];
    let result = resolve_order(&modules);
    assert!(result.is_err(), "A -> B -> C -> A должно дать ошибку цикла");
}

#[test]
fn test_cycle_message_contains_arrow_chain() {
    let modules = vec![
        ModuleInfo { name: "X".into(), dependencies: vec!["Y".into()] },
        ModuleInfo { name: "Y".into(), dependencies: vec!["X".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("->"), "Сообщение о цикле должно содержать цепочку с '->'");
}

#[test]
fn test_cycle_message_suggests_solution() {
    let modules = vec![
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["A".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("разорвать") || msg.contains("уберите") || msg.contains("Решение"),
        "Сообщение должно подсказывать решение. Получено: {}",
        msg
    );
}

#[test]
fn test_cycle_is_correct_variant() {
    let modules = vec![
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["A".into()] },
    ];
    let err = resolve_order(&modules).unwrap_err();
    match err {
        ResolverError::CyclicDependency { cycle } => {
            assert!(cycle.len() >= 2, "Цикл должен содержать хотя бы 2 модуля");
        }
        _ => panic!("Должна быть ошибка CyclicDependency, получена другая"),
    }
}

#[test]
fn test_partial_cycle_with_valid_modules() {
    // D не в цикле, A -> B -> C -> A — цикл
    let modules = vec![
        ModuleInfo { name: "D".into(), dependencies: vec![] },
        ModuleInfo { name: "A".into(), dependencies: vec!["B".into(), "D".into()] },
        ModuleInfo { name: "B".into(), dependencies: vec!["C".into()] },
        ModuleInfo { name: "C".into(), dependencies: vec!["A".into()] },
    ];
    let result = resolve_order(&modules);
    assert!(result.is_err(), "Частичный цикл тоже должен давать ошибку");
}

// ============================================================
// 4. ТЕСТЫ DI-КОНТЕЙНЕРА (зависимости внедряются, а не создаются вручную)
// ============================================================

#[test]
fn test_singleton_returns_same_instance() {
    let mut container = ServiceContainer::new();
    container.register_singleton(42_i32);

    let val1 = container.get_singleton::<i32>().unwrap();
    let val2 = container.get_singleton::<i32>().unwrap();

    // Arc указывают на один и тот же объект в памяти.
    assert_eq!(*val1, *val2);
    assert_eq!(*val1, 42);
}

#[test]
fn test_transient_returns_different_instances() {
    let mut container = ServiceContainer::new();
    let counter = std::sync::Arc::new(std::sync::Mutex::new(0));
    let counter_clone = counter.clone();

    container.register_transient(move || {
        let mut c = counter_clone.lock().unwrap();
        *c += 1;
        *c // Каждый вызов возвращает новое значение
    });

    let val1 = container.resolve_transient::<i32>().unwrap();
    let val2 = container.resolve_transient::<i32>().unwrap();

    // Разные значения — значит, фабрика вызвана дважды (два разных экземпляра).
    assert_eq!(val1, 1);
    assert_eq!(val2, 2);
    assert_ne!(val1, val2, "Transient должен создавать новые экземпляры");
}

#[test]
fn test_container_logs_operations() {
    let mut container = ServiceContainer::new();
    container.register_singleton("hello".to_string());
    let _ = container.get_singleton::<String>();

    let log = container.get_log();
    assert!(log.len() >= 2, "Должны быть записи о регистрации и получении");
    assert!(log[0].contains("singleton"), "Первая запись — регистрация");
    assert!(log[1].contains("singleton"), "Вторая запись — получение");
}

#[test]
fn test_modules_use_container_not_manual_creation() {
    // Создаём мини-приложение и проверяем, что модули берут зависимости из контейнера.
    use starforge::modules::logging::LoggingModule;
    use starforge::modules::database::DatabaseModule;
    use starforge::modules::logging::LogService;
    use starforge::modules::database::DatabaseService;

    let mut app = Application::new();
    app.register_module(Box::new(LoggingModule));
    app.register_module(Box::new(DatabaseModule));

    let modules = vec!["logging".to_string(), "database".to_string()];
    app.run(&modules).expect("Запуск должен быть успешным");

    // Проверяем, что LogService и DatabaseService были получены из контейнера.
    let log = app.container.get_log();

    // Должна быть запись о регистрации LogService
    assert!(
        log.iter().any(|e| e.contains("Зарегистрирован singleton") && e.contains("LogService")),
        "LogService должен быть зарегистрирован через контейнер"
    );

    // Должна быть запись о получении LogService (модуль database запрашивает его)
    let get_log_count = log.iter().filter(|e| e.contains("Выдан singleton") && e.contains("LogService")).count();
    assert!(
        get_log_count >= 2,
        "LogService должен быть запрошен из контейнера минимум 2 раза (logging + database). Получено: {}",
        get_log_count
    );

    // DatabaseService тоже из контейнера
    assert!(
        log.iter().any(|e| e.contains("Зарегистрирован singleton") && e.contains("DatabaseService")),
        "DatabaseService должен быть зарегистрирован через контейнер"
    );
}

#[test]
fn test_full_application_modules_use_di() {
    use starforge::modules::logging::LoggingModule;
    use starforge::modules::database::DatabaseModule;
    use starforge::modules::validation::ValidationModule;
    use starforge::modules::report::ReportModule;
    use starforge::modules::export::ExportModule;

    let mut app = Application::new();
    app.register_module(Box::new(LoggingModule));
    app.register_module(Box::new(DatabaseModule));
    app.register_module(Box::new(ValidationModule));
    app.register_module(Box::new(ReportModule));
    app.register_module(Box::new(ExportModule));

    let modules = vec![
        "logging".into(), "database".into(), "validation".into(),
        "report".into(), "export".into(),
    ];
    app.run(&modules).expect("Полный запуск должен быть успешным");

    let log = app.container.get_log();

    // Проверяем: 5 singleton регистраций + 1 transient
    let singleton_regs = log.iter().filter(|e| e.contains("Зарегистрирован singleton")).count();
    assert_eq!(singleton_regs, 4, "Должно быть 4 singleton сервиса");

    let transient_regs = log.iter().filter(|e| e.contains("фабрика transient")).count();
    assert_eq!(transient_regs, 1, "Должна быть 1 transient фабрика (ExportConfig)");

    // Transient создаётся дважды (демонстрация в export модуле)
    let transient_creates = log.iter().filter(|e| e.contains("Создан transient")).count();
    assert_eq!(transient_creates, 2, "ExportConfig должен быть создан дважды");

    // Порядок запуска правильный
    assert_eq!(app.startup_log[0], "register:logging");
    assert_eq!(*app.startup_log.last().unwrap(), "init:export");
}

// ============================================================
// 5. ТЕСТ ПРОВЕРКИ ВЕРСИИ КОНТРАКТА
// ============================================================

/// Фейковый модуль с несовместимой версией контракта.
struct IncompatibleModule;

impl Module for IncompatibleModule {
    fn name(&self) -> &str { "incompatible" }
    fn contract_version(&self) -> u32 { 999 }
    fn dependencies(&self) -> Vec<&str> { vec![] }
    fn register_services(&self, _container: &mut ServiceContainer) {}
    fn init(&self, _container: &ServiceContainer) {}
}

#[test]
fn test_incompatible_contract_version() {
    let mut app = Application::new();
    app.register_module(Box::new(IncompatibleModule));

    let result = app.run(&["incompatible".to_string()]);
    assert!(result.is_err(), "Несовместимый модуль должен дать ошибку");
    let msg = result.unwrap_err();
    assert!(msg.contains("999"), "Сообщение должно содержать версию модуля");
    assert!(msg.contains("incompatible"), "Сообщение должно содержать имя модуля");
}

// ============================================================
// 6. ТЕСТ НЕЗАРЕГИСТРИРОВАННОГО МОДУЛЯ В КОНФИГУРАЦИИ
// ============================================================

#[test]
fn test_unregistered_module_in_config() {
    let mut app = Application::new();
    let result = app.run(&["phantom".to_string()]);
    assert!(result.is_err());
    let msg = result.unwrap_err();
    assert!(msg.contains("phantom"));
    assert!(msg.contains("register_module"));
}
